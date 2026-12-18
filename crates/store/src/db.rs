// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The one module that reaches SQLite. Its connection is a private field, so that no other
//! module of the store can run SQL of its own.

use std::path::Path;
use std::time::Duration;

use icu_collator::options::CollatorOptions;
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use rusqlite::config::DbConfig;
use rusqlite::limits::Limit;
use rusqlite::{Connection, OpenFlags};

use crate::error::{DatabaseClass, StoreError};

/// The name the schema gives the display order of names.
const COLLATION_NAME: &str = "zganda_root";

/// How long a connection waits for a lock before it reports busy: a reader that meets a
/// checkpoint waits for it and does not fail.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// The longest text or blob a connection reads or writes, in bytes. No row the store writes is
/// near it, and a damaged file cannot make a read allocate without bound.
const VALUE_LENGTH_MOST: i32 = 16 * 1024 * 1024;

/// The largest size the log file keeps after a checkpoint, in bytes, so that one large batch
/// does not leave a large file behind.
const JOURNAL_SIZE_LIMIT: i64 = 64 * 1024 * 1024;

/// The page cache of the write connection, in KiB; SQLite reads a negative `cache_size` as KiB.
const WRITER_CACHE_KIB: i64 = 64 * 1024;

/// The page cache of each read connection, in KiB.
const READER_CACHE_KIB: i64 = 16 * 1024;

/// A connection to the store's database file, with the settings every connection needs.
#[derive(Debug)]
pub(crate) struct Db {
    conn: Connection,
}

impl Db {
    /// Opens the write connection on an existing file. SQLite is not allowed to create the file:
    /// the store creates it first, with the mode it chooses.
    pub(crate) fn open_writer(path: &Path) -> Result<Self, StoreError> {
        let conn = writer_connection(path).map_err(|error| database_error(&error))?;
        check_settings(&conn)?;
        Ok(Self { conn })
    }

    /// Opens a read-only connection on an existing file.
    pub(crate) fn open_reader(path: &Path) -> Result<Self, StoreError> {
        let conn = reader_connection(path).map_err(|error| database_error(&error))?;
        check_settings(&conn)?;
        Ok(Self { conn })
    }
}

fn writer_connection(path: &Path) -> rusqlite::Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)?;
    set_file_settings(&conn)?;
    set_connection_settings(&conn, WRITER_CACHE_KIB)?;
    set_writer_settings(&conn)?;
    Ok(conn)
}

fn reader_connection(path: &Path) -> rusqlite::Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)?;
    set_connection_settings(&conn, READER_CACHE_KIB)?;
    Ok(conn)
}

/// The settings stored in the file itself. SQLite applies the page size and the vacuum mode
/// only before the first table exists and ignores them afterwards, and the journal mode stays
/// with the file once set.
fn set_file_settings(conn: &Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "page_size", 4096_i64)?;
    conn.pragma_update(None, "auto_vacuum", "INCREMENTAL")?;
    conn.pragma_update(None, "journal_mode", "WAL")
}

/// The settings of every connection, each written out even where it equals SQLite's default,
/// so that a new SQLite version cannot change them.
fn set_connection_settings(conn: &Connection, cache_kib: i64) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    conn.busy_timeout(BUSY_TIMEOUT)?;
    conn.pragma_update(None, "cache_size", cache_kib.saturating_neg())?;
    // The schema of a file is not trusted to call functions.
    conn.pragma_update(None, "trusted_schema", false)?;
    // SQL cannot write the schema's own tables or the file's pages directly.
    let _: bool = conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    // A misspelt column name is an error, not a string.
    let _: bool = conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, false)?;
    let _: bool = conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, false)?;
    let _: i32 = conn.set_limit(Limit::SQLITE_LIMIT_LENGTH, VALUE_LENGTH_MOST)?;
    register_collation(conn)
}

/// The settings only the write connection needs.
fn set_writer_settings(conn: &Connection) -> rusqlite::Result<()> {
    // A commit waits until the log is on the disk; the writer lowers it per batch.
    conn.pragma_update(None, "synchronous", "FULL")?;
    // SQLite then uses the strongest flush the platform has wherever it synchronises; where the
    // ordinary flush is already the strongest, both are ignored.
    conn.pragma_update(None, "fullfsync", true)?;
    conn.pragma_update(None, "checkpoint_fullfsync", true)?;
    conn.pragma_update(None, "wal_autocheckpoint", 1000_i64)?;
    conn.pragma_update(None, "journal_size_limit", JOURNAL_SIZE_LIMIT)
}

/// Reads back the two settings whose failure SQLite reports by an answer and not by an error:
/// the journal mode stays what it was where the file system cannot share memory between
/// connections, and foreign keys stay off in a build without them.
fn check_settings(conn: &Connection) -> Result<(), StoreError> {
    let journal_mode: String = conn
        .pragma_query_value(None, "journal_mode", |row| row.get(0_usize))
        .map_err(|error| database_error(&error))?;
    let foreign_keys: bool = conn
        .pragma_query_value(None, "foreign_keys", |row| row.get(0_usize))
        .map_err(|error| database_error(&error))?;
    if journal_mode == "wal" && foreign_keys {
        Ok(())
    } else {
        Err(StoreError::Database {
            class: DatabaseClass::Other,
            code: 0_i32,
        })
    }
}

/// Registers the display order of names: the root collation of UTS #10, the same for every
/// user, so that an index built in it does not change when the user's language does.
fn register_collation(conn: &Connection) -> rusqlite::Result<()> {
    let collator = root_collator();
    conn.create_collation(COLLATION_NAME, move |left, right| {
        collator.compare(left, right)
    })
}

/// The collator of the root locale at its default, tertiary, strength.
fn root_collator() -> CollatorBorrowed<'static> {
    Collator::try_new(CollatorPreferences::default(), CollatorOptions::default())
        .expect("the root collation's data is compiled into the program")
}

/// Keeps SQLite's extended result code and drops its message, which can quote a schema name or
/// a stored value.
fn database_error(error: &rusqlite::Error) -> StoreError {
    let code = error
        .sqlite_error()
        .map_or(0_i32, |failure| failure.extended_code.get());
    StoreError::Database {
        class: DatabaseClass::of(code & 0xFF),
        code,
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::fs::File;
    use std::path::PathBuf;

    use rusqlite::{StatementStatus, TransactionBehavior};
    use tempfile::TempDir;

    use super::*;

    /// An empty database file in a directory of its own, made as the store makes it.
    fn empty_file() -> (TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("zganda.sqlite3");
        let file = File::create(&path).unwrap();
        drop(file);
        (directory, path)
    }

    fn pragma_integer(db: &Db, name: &str) -> i64 {
        db.conn
            .pragma_query_value(None, name, |row| row.get(0_usize))
            .unwrap()
    }

    fn count(db: &Db) -> i64 {
        db.conn
            .query_row("SELECT count(*) FROM t", [], |row| row.get(0_usize))
            .unwrap()
    }

    #[test]
    fn every_setting_reads_back() {
        let (_directory, path) = empty_file();
        let db = Db::open_writer(&path).unwrap();
        let journal_mode: String = db
            .conn
            .pragma_query_value(None, "journal_mode", |row| row.get(0_usize))
            .unwrap();

        assert_eq!(pragma_integer(&db, "page_size"), 4096, "page_size");
        assert_eq!(pragma_integer(&db, "auto_vacuum"), 2, "auto_vacuum");
        assert_eq!(journal_mode, "wal", "journal_mode");
        assert_eq!(pragma_integer(&db, "foreign_keys"), 1, "foreign_keys");
        assert_eq!(pragma_integer(&db, "busy_timeout"), 5000, "busy_timeout");
        assert_eq!(pragma_integer(&db, "cache_size"), -65_536, "cache_size");
        assert_eq!(pragma_integer(&db, "trusted_schema"), 0, "trusted_schema");
        assert_eq!(pragma_integer(&db, "fullfsync"), 1, "fullfsync");
        assert_eq!(
            pragma_integer(&db, "checkpoint_fullfsync"),
            1,
            "checkpoint_fullfsync"
        );
        assert_eq!(
            pragma_integer(&db, "wal_autocheckpoint"),
            1000,
            "wal_autocheckpoint"
        );
        assert_eq!(
            pragma_integer(&db, "journal_size_limit"),
            67_108_864,
            "journal_size_limit"
        );
        assert_eq!(
            db.conn.limit(Limit::SQLITE_LIMIT_LENGTH).unwrap(),
            16_777_216_i32,
            "the length limit"
        );
        assert!(
            db.conn
                .db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE)
                .unwrap(),
            "defensive mode is on"
        );
        assert!(
            !db.conn
                .db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML)
                .unwrap(),
            "double-quoted strings are off for data statements"
        );
        assert!(
            !db.conn
                .db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL)
                .unwrap(),
            "double-quoted strings are off for schema statements"
        );

        let reader = Db::open_reader(&path).unwrap();
        assert_eq!(
            pragma_integer(&reader, "cache_size"),
            -16_384,
            "the reader's cache_size"
        );
        assert_eq!(
            pragma_integer(&reader, "foreign_keys"),
            1,
            "the reader's foreign_keys"
        );
        assert_eq!(
            pragma_integer(&reader, "busy_timeout"),
            5000,
            "the reader's busy_timeout"
        );
        assert!(
            reader
                .conn
                .db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE)
                .unwrap(),
            "the reader's defensive mode is on"
        );
        assert!(
            !reader
                .conn
                .db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML)
                .unwrap(),
            "the reader's double-quoted strings are off for data statements"
        );
        assert!(
            !reader
                .conn
                .db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL)
                .unwrap(),
            "the reader's double-quoted strings are off for schema statements"
        );
    }

    #[test]
    fn opening_never_creates_the_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("zganda.sqlite3");

        assert!(Db::open_writer(&path).is_err(), "the writer needs a file");
        assert!(Db::open_reader(&path).is_err(), "the reader needs a file");
        assert!(!path.exists(), "neither open created the file");
        assert!(
            directory.path().read_dir().unwrap().next().is_none(),
            "nor any file beside it"
        );
    }

    #[test]
    fn a_reader_sees_only_what_is_committed() {
        let (_directory, path) = empty_file();
        let mut writer = Db::open_writer(&path).unwrap();
        writer
            .conn
            .execute_batch("CREATE TABLE t (id INTEGER PRIMARY KEY) STRICT")
            .unwrap();
        let reader = Db::open_reader(&path).unwrap();

        let transaction = writer
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let inserted = transaction
            .execute("INSERT INTO t (id) VALUES (1)", [])
            .unwrap();
        assert_eq!(inserted, 1, "one row inserted");
        assert_eq!(count(&reader), 0, "the uncommitted row is not seen");
        transaction.commit().unwrap();
        assert_eq!(count(&reader), 1, "the committed row is seen");
    }

    #[test]
    fn the_level_changes_between_transactions() {
        let (_directory, path) = empty_file();
        let mut writer = Db::open_writer(&path).unwrap();
        writer
            .conn
            .execute_batch("CREATE TABLE t (id INTEGER PRIMARY KEY) STRICT")
            .unwrap();

        for (level, row) in [(2_i64, 1_i64), (1_i64, 2_i64)] {
            writer
                .conn
                .pragma_update(None, "synchronous", level)
                .unwrap();
            assert_eq!(
                pragma_integer(&writer, "synchronous"),
                level,
                "the level before the transaction"
            );
            let transaction = writer
                .conn
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .unwrap();
            let inserted = transaction
                .execute("INSERT INTO t (id) VALUES (?1)", [row])
                .unwrap();
            assert_eq!(inserted, 1, "one row inserted");
            transaction.commit().unwrap();
            assert_eq!(
                pragma_integer(&writer, "synchronous"),
                level,
                "the level after the transaction"
            );
        }
    }

    #[test]
    fn a_collation_orders_an_index() {
        let (_directory, path) = empty_file();
        let writer = Db::open_writer(&path).unwrap();
        writer
            .conn
            .execute_batch(
                "CREATE TABLE n (id INTEGER PRIMARY KEY, name TEXT NOT NULL) STRICT;
                 CREATE INDEX n_name ON n (name COLLATE zganda_root);",
            )
            .unwrap();
        let names = ["b", "A", "a", "ä", "Z"];
        for name in names {
            let inserted = writer
                .conn
                .execute("INSERT INTO n (name) VALUES (?1)", [name])
                .unwrap();
            assert_eq!(inserted, 1, "one row inserted");
        }

        let mut statement = writer
            .conn
            .prepare("SELECT name FROM n ORDER BY name COLLATE zganda_root")
            .unwrap();
        let read: Vec<String> = statement
            .query_map([], |row| row.get(0_usize))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let collator = root_collator();
        let mut expected = names.map(str::to_owned).to_vec();
        expected.sort_by(|a, b| collator.compare(a, b));
        assert_eq!(read, expected, "the rows come back in the collator's order");
        assert_eq!(read, ["a", "A", "ä", "b", "Z"], "the root order");
        assert_eq!(
            statement.get_status(StatementStatus::Sort),
            0_i32,
            "the index gives the order"
        );
        assert_eq!(
            collator.compare("a", "A"),
            Ordering::Less,
            "lower case first"
        );

        // The statement does not name the collation; only the index it writes to does.
        let unregistered = Connection::open(&path).unwrap();
        let refused = unregistered
            .execute("INSERT INTO n (name) VALUES ('c')", [])
            .unwrap_err();
        assert_eq!(
            refused
                .sqlite_error()
                .map(|failure| failure.extended_code.get()),
            Some(257_i32),
            "a connection without the collation cannot write to the index: missing collation"
        );
    }

    #[test]
    fn counters_tell_a_scan_from_a_search() {
        let (_directory, path) = empty_file();
        let writer = Db::open_writer(&path).unwrap();
        writer
            .conn
            .execute_batch(
                "CREATE TABLE c (id INTEGER PRIMARY KEY, v INTEGER NOT NULL) STRICT;
                 INSERT INTO c (id, v) VALUES (1, 10), (2, 20), (3, 30), (4, 40);",
            )
            .unwrap();

        let mut by_key = writer
            .conn
            .prepare("SELECT v FROM c WHERE id = ?1")
            .unwrap();
        let value: i64 = by_key.query_row([3_i64], |row| row.get(0_usize)).unwrap();
        assert_eq!(value, 30, "the row by its key");
        assert_eq!(
            by_key.get_status(StatementStatus::FullscanStep),
            0_i32,
            "no scan"
        );
        assert_eq!(by_key.get_status(StatementStatus::Sort), 0_i32, "no sort");
        assert_eq!(
            by_key.get_status(StatementStatus::AutoIndex),
            0_i32,
            "no automatic index"
        );

        let mut by_value = writer
            .conn
            .prepare("SELECT id FROM c WHERE v = ?1")
            .unwrap();
        let key: i64 = by_value
            .query_row([30_i64], |row| row.get(0_usize))
            .unwrap();
        assert_eq!(key, 3, "the row by its value");
        assert!(
            by_value.get_status(StatementStatus::FullscanStep) > 0_i32,
            "an unindexed column is scanned"
        );
    }

    /// Copies the database file and its log, not its shared-memory file, into a new directory.
    fn copy_files(path: &Path) -> (TempDir, PathBuf, u64) {
        let directory = tempfile::tempdir().unwrap();
        let target = directory.path().join("zganda.sqlite3");
        let copied = std::fs::copy(path, &target).unwrap();
        assert!(copied > 0, "the database file has content");
        let log = path.with_file_name("zganda.sqlite3-wal");
        let log_size = std::fs::copy(&log, target.with_file_name("zganda.sqlite3-wal")).unwrap();
        (directory, target, log_size)
    }

    #[test]
    fn a_copy_taken_mid_transaction_opens_to_the_state_before() {
        let (_directory, path) = empty_file();
        let mut writer = Db::open_writer(&path).unwrap();
        // A cache of 8 pages cannot hold the transaction, so SQLite spills uncommitted pages to
        // the log before the commit.
        writer
            .conn
            .pragma_update(None, "cache_size", 8_i64)
            .unwrap();
        writer
            .conn
            .execute_batch("CREATE TABLE t (id INTEGER PRIMARY KEY, body BLOB NOT NULL) STRICT")
            .unwrap();
        let body = vec![0xAB_u8; 200];
        for id in 0_i64..100 {
            let inserted = writer
                .conn
                .execute("INSERT INTO t (id, body) VALUES (?1, ?2)", (id, &body))
                .unwrap();
            assert_eq!(inserted, 1, "one row inserted");
        }

        let mut copies = Vec::new();
        let log = path.with_file_name("zganda.sqlite3-wal");
        let before = std::fs::metadata(&log).unwrap().len();
        let transaction = writer
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        for id in 100_i64..5100 {
            let inserted = transaction
                .execute("INSERT INTO t (id, body) VALUES (?1, ?2)", (id, &body))
                .unwrap();
            assert_eq!(inserted, 1, "one row inserted");
            if (id - 99) % 500 == 0 {
                copies.push((copy_files(&path), 100_i64));
            }
        }
        let during = std::fs::metadata(&log).unwrap().len();
        assert!(
            during > before,
            "uncommitted pages were in the log: {before} then {during} octets"
        );
        assert_eq!(copies.len(), 10, "ten copies during the transaction");
        transaction.commit().unwrap();
        copies.push((copy_files(&path), 5100_i64));

        for ((_held, copy, log_size), rows) in copies {
            let db = Db::open_writer(&copy).unwrap();
            let check: String = db
                .conn
                .pragma_query_value(None, "integrity_check", |row| row.get(0_usize))
                .unwrap();
            assert_eq!(check, "ok", "integrity of a copy with a log of {log_size}");
            assert_eq!(count(&db), rows, "rows of a copy with a log of {log_size}");
        }
    }

    #[test]
    fn the_schema_creates_and_is_strict() {
        let (_directory, path) = empty_file();
        let db = Db::open_writer(&path).unwrap();
        db.conn.execute_batch(include_str!("schema.sql")).unwrap();

        let check: String = db
            .conn
            .pragma_query_value(None, "integrity_check", |row| row.get(0_usize))
            .unwrap();
        assert_eq!(check, "ok", "the new database passes the integrity check");
        let mut foreign_keys = db.conn.prepare("PRAGMA foreign_key_check").unwrap();
        let clean = foreign_keys.query([]).unwrap().next().unwrap().is_none();
        assert!(clean, "no foreign key is broken");

        let mut tables = db
            .conn
            .prepare(
                "SELECT name, strict FROM pragma_table_list
                 WHERE schema = 'main' AND type = 'table' AND substr(name, 1, 7) <> 'sqlite_'
                 ORDER BY name",
            )
            .unwrap();
        let read: Vec<(String, i64)> = tables
            .query_map([], |row| Ok((row.get(0_usize)?, row.get(1_usize)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let names: Vec<&str> = read.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "account",
                "cursor",
                "id_account",
                "id_identity",
                "id_mailbox",
                "id_message",
                "id_thread",
                "identity",
                "keyword",
                "mailbox",
                "message",
                "message_keyword",
                "message_mailbox",
                "store_meta",
                "thread",
            ],
            "the schema makes every table and no other"
        );
        for (name, strict) in &read {
            assert_eq!(*strict, 1_i64, "{name} is strict");
        }
    }
}
