// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The one module that reaches SQLite. Its connection is a private field, so that no other
//! module of the store can run SQL of its own.

use std::path::Path;

use rusqlite::types::{FromSqlError, ValueRef};
use rusqlite::{Connection, OpenFlags, params_from_iter};

use crate::bounds::{READER_CACHE, WRITER_CACHE};
use crate::error::{DatabaseClass, StoreError};

mod collation;
mod settings;
pub(crate) mod statement;

use settings::{
    check_foreign_keys, check_journal_mode, check_settings, set_connection_settings,
    set_file_settings, set_writer_settings,
};
use statement::Statement;

/// A connection to the store's database file, with the settings every connection needs.
#[derive(Debug)]
pub(crate) struct Db {
    conn: Connection,
    /// What the crash test watches the connection through.
    #[cfg(any(test, feature = "testing"))]
    hooks: Hooks,
}

/// A function called after each statement a connection runs, with the statement's name.
#[cfg(any(test, feature = "testing"))]
pub(crate) type Observer = Box<dyn FnMut(&'static str) + Send>;

/// What a test build adds to a connection: the observer, and whether every commit is forced.
///
/// The observer is behind a `RefCell` because it is called from methods that take the connection
/// by shared reference. It never runs a statement itself, so it is never borrowed twice.
#[cfg(any(test, feature = "testing"))]
#[derive(Default)]
struct Hooks {
    observer: core::cell::RefCell<Option<Observer>>,
    force_every_commit: bool,
    skip_flush: bool,
}

#[cfg(any(test, feature = "testing"))]
impl core::fmt::Debug for Hooks {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Hooks")
            .field("observed", &self.observer.borrow().is_some())
            .field("force_every_commit", &self.force_every_commit)
            .field("skip_flush", &self.skip_flush)
            .finish()
    }
}

/// A value bound to a parameter of a statement.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Value<'a> {
    /// A signed 64-bit integer.
    Integer(i64),
    /// Text, in UTF-8.
    Text(&'a str),
    /// Bytes.
    Blob(&'a [u8]),
    /// SQL's `NULL`.
    Null,
}

impl<'a> Value<'a> {
    const fn to_sql(self) -> ValueRef<'a> {
        match self {
            Self::Integer(number) => ValueRef::Integer(number),
            Self::Text(text) => ValueRef::Text(text.as_bytes()),
            Self::Blob(bytes) => ValueRef::Blob(bytes),
            Self::Null => ValueRef::Null,
        }
    }
}

/// A row a statement returned, read column by column. A column of another type than the one
/// asked for is an error, as is a column index past the last.
pub(crate) struct Row<'a> {
    row: &'a rusqlite::Row<'a>,
}

impl Row<'_> {
    /// The integer in column `column`.
    pub(crate) fn integer(&self, column: usize) -> Result<i64, StoreError> {
        self.value(column)?.as_i64().map_err(conversion_error)
    }

    /// The integer in column `column`, or none for `NULL`.
    pub(crate) fn optional_integer(&self, column: usize) -> Result<Option<i64>, StoreError> {
        self.value(column)?
            .as_i64_or_null()
            .map_err(conversion_error)
    }

    /// The text in column `column`.
    pub(crate) fn text(&self, column: usize) -> Result<&str, StoreError> {
        self.value(column)?.as_str().map_err(conversion_error)
    }

    /// The text in column `column`, or none for `NULL`.
    pub(crate) fn optional_text(&self, column: usize) -> Result<Option<&str>, StoreError> {
        self.value(column)?
            .as_str_or_null()
            .map_err(conversion_error)
    }

    /// The bytes in column `column`.
    pub(crate) fn blob(&self, column: usize) -> Result<&[u8], StoreError> {
        self.value(column)?.as_blob().map_err(conversion_error)
    }

    /// The bytes in column `column`, or none for `NULL`.
    pub(crate) fn optional_blob(&self, column: usize) -> Result<Option<&[u8]>, StoreError> {
        self.value(column)?
            .as_blob_or_null()
            .map_err(conversion_error)
    }

    fn value(&self, column: usize) -> Result<ValueRef<'_>, StoreError> {
        self.row
            .get_ref(column)
            .map_err(|error| database_error(&error))
    }
}

/// What SQLite counted while a prepared statement ran, over the runs between two reads. The
/// scan, sort and index counts are zero for a statement that finds its rows through an index
/// alone. The tests read them to show that a statement scans no table, and the virtual machine's
/// steps to show that it ran.
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Counters {
    /// The steps taken through a table or an index from its start, rather than by a search.
    pub(crate) full_scan_steps: i32,
    /// The sorts the statement needed, which an index in the right order avoids.
    pub(crate) sorts: i32,
    /// The rows put into indexes that SQLite built for the statement alone, for want of one in
    /// the schema.
    pub(crate) automatic_index_rows: i32,
    /// The steps of SQLite's virtual machine, which any run of a statement takes.
    pub(crate) vm_steps: i32,
}

impl Db {
    /// Opens the write connection on an existing file. SQLite is not allowed to create the file:
    /// the store creates it first, with the mode it chooses.
    ///
    /// Nothing is written to the file, so that a file the store refuses is left as it was. The
    /// settings stored in the file are written by `set_file_settings`, once the file is known
    /// to be new.
    pub(crate) fn open_writer(path: &Path) -> Result<Self, StoreError> {
        let conn = writer_connection(path).map_err(|error| database_error(&error))?;
        check_foreign_keys(&conn)?;
        Ok(Self {
            conn,
            #[cfg(any(test, feature = "testing"))]
            hooks: Hooks::default(),
        })
    }

    /// Writes the settings stored in the file: the page size, the vacuum mode and the journal
    /// mode. It must run before the first table is made, and outside a transaction, which
    /// SQLite requires to change the journal mode. The journal mode is read back.
    pub(crate) fn set_file_settings(&self) -> Result<(), StoreError> {
        set_file_settings(&self.conn).map_err(|error| database_error(&error))?;
        check_journal_mode(&self.conn)
    }

    /// Reads back the foreign keys setting, which SQLite leaves as it was when it is changed
    /// inside a transaction.
    pub(crate) fn check_foreign_keys(&self) -> Result<(), StoreError> {
        check_foreign_keys(&self.conn)
    }

    /// Reads back the journal mode of a file made earlier, which `set_file_settings` set.
    pub(crate) fn check_journal_mode(&self) -> Result<(), StoreError> {
        check_journal_mode(&self.conn)
    }

    /// Opens a read-only connection on an existing file.
    pub(crate) fn open_reader(path: &Path) -> Result<Self, StoreError> {
        let conn = reader_connection(path).map_err(|error| database_error(&error))?;
        check_settings(&conn)?;
        Ok(Self {
            conn,
            #[cfg(any(test, feature = "testing"))]
            hooks: Hooks::default(),
        })
    }

    /// Runs a statement that returns no rows, with `values` bound to its parameters in order,
    /// and returns the number of rows it changed.
    pub(crate) fn execute(
        &self,
        statement: Statement,
        values: &[Value<'_>],
    ) -> Result<usize, StoreError> {
        let changed = self
            .conn
            .prepare_cached(statement.sql())
            .and_then(|mut prepared| prepared.execute(params_from_iter(sql_values(values))))
            .map_err(|error| database_error(&error));
        #[cfg(any(test, feature = "testing"))]
        self.observe(statement.into());
        changed
    }

    /// Runs a statement and reads its first row with `read`, or returns none when it returned
    /// no row.
    pub(crate) fn query_row<T>(
        &self,
        statement: Statement,
        values: &[Value<'_>],
        read: impl FnOnce(&Row<'_>) -> Result<T, StoreError>,
    ) -> Result<Option<T>, StoreError> {
        let first = self.first_row(statement, values, read);
        #[cfg(any(test, feature = "testing"))]
        self.observe(statement.into());
        first
    }

    fn first_row<T>(
        &self,
        statement: Statement,
        values: &[Value<'_>],
        read: impl FnOnce(&Row<'_>) -> Result<T, StoreError>,
    ) -> Result<Option<T>, StoreError> {
        let mut prepared = self
            .conn
            .prepare_cached(statement.sql())
            .map_err(|error| database_error(&error))?;
        let mut rows = prepared
            .query(params_from_iter(sql_values(values)))
            .map_err(|error| database_error(&error))?;
        rows.next()
            .map_err(|error| database_error(&error))?
            .map(|row| read(&Row { row }))
            .transpose()
    }

    /// Runs a statement and calls `each` on every row it returns, stopping at the first error.
    pub(crate) fn query_each(
        &self,
        statement: Statement,
        values: &[Value<'_>],
        each: impl FnMut(&Row<'_>) -> Result<(), StoreError>,
    ) -> Result<(), StoreError> {
        let every = self.every_row(statement, values, each);
        #[cfg(any(test, feature = "testing"))]
        self.observe(statement.into());
        every
    }

    fn every_row(
        &self,
        statement: Statement,
        values: &[Value<'_>],
        mut each: impl FnMut(&Row<'_>) -> Result<(), StoreError>,
    ) -> Result<(), StoreError> {
        let mut prepared = self
            .conn
            .prepare_cached(statement.sql())
            .map_err(|error| database_error(&error))?;
        let mut rows = prepared
            .query(params_from_iter(sql_values(values)))
            .map_err(|error| database_error(&error))?;
        while let Some(row) = rows.next().map_err(|error| database_error(&error))? {
            each(&Row { row })?;
        }
        Ok(())
    }

    /// Runs a script of statements that take no values: the schema, or a migration. Only text
    /// written into the program is accepted, so a script cannot be built from a value.
    pub(crate) fn run_script(&self, script: &'static str) -> Result<(), StoreError> {
        let ran = self
            .conn
            .execute_batch(script)
            .map_err(|error| database_error(&error));
        #[cfg(any(test, feature = "testing"))]
        self.observe("Script");
        ran
    }

    /// Whether no transaction is open on this connection.
    pub(crate) fn is_autocommit(&self) -> bool {
        self.conn.is_autocommit()
    }

    /// Runs `write` in a write transaction and commits it. When `write` or the commit fails,
    /// the transaction is rolled back, unless SQLite has rolled it back already, and the
    /// failure is returned.
    pub(crate) fn write_transaction<T>(
        &self,
        write: impl FnOnce() -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let _: usize = self.execute(Statement::BeginImmediate, &[])?;
        let written = write().and_then(|value| {
            let _: usize = self.execute(Statement::Commit, &[])?;
            Ok(value)
        });
        if written.is_err() && !self.is_autocommit() {
            // The first failure is the one returned: it says why the write did not happen. A
            // rollback that fails too leaves the transaction open, and the next write fails as
            // it begins.
            let _: Option<usize> = self.execute(Statement::Rollback, &[]).ok();
        }
        written
    }

    /// Writes the schema number. SQLite takes it only as part of the `PRAGMA`'s text, which
    /// `rusqlite` writes from the integer. SQLite holds it as a signed 32-bit integer and reads
    /// a larger number as 0, so a number above `i32::MAX` is refused and nothing is written.
    pub(crate) fn set_user_version(&self, number: u32) -> Result<(), StoreError> {
        let Ok(stored) = i32::try_from(number) else {
            return Err(StoreError::Database {
                class: DatabaseClass::Other,
                code: 0_i32,
            });
        };
        let written = self
            .conn
            .pragma_update(None, "user_version", stored)
            .map_err(|error| database_error(&error));
        #[cfg(any(test, feature = "testing"))]
        self.observe("SetUserVersion");
        written
    }

    /// Writes the application id, which marks the file as the store's. SQLite takes it only as
    /// part of the `PRAGMA`'s text, which `rusqlite` writes from the integer.
    pub(crate) fn set_application_id(&self, id: i32) -> Result<(), StoreError> {
        let written = self
            .conn
            .pragma_update(None, "application_id", id)
            .map_err(|error| database_error(&error));
        #[cfg(any(test, feature = "testing"))]
        self.observe("SetApplicationId");
        written
    }

    /// Calls `observer` after every statement the connection runs from now on, sets the page
    /// cache to `cache_pages` pages where given, and forces every commit when
    /// `force_every_commit` is set. A small cache makes SQLite write uncommitted pages to the log
    /// before the commit, which the crash test needs to see.
    ///
    /// With `skip_flush`, nothing the connection writes waits for the disk, whatever the batch
    /// holds and whatever `force_every_commit` says: for tests of what is stored, not of what
    /// survives a power failure, where each flush costs milliseconds and slows every other
    /// test that flushes.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) fn instrument(
        &mut self,
        observer: Option<Observer>,
        cache_pages: Option<u32>,
        force_every_commit: bool,
        skip_flush: bool,
    ) -> Result<(), StoreError> {
        if let Some(pages) = cache_pages {
            // A positive `cache_size` counts pages; a negative one counts kibibytes.
            self.conn
                .pragma_update(None, "cache_size", i64::from(pages))
                .map_err(|error| database_error(&error))?;
        }
        if skip_flush {
            self.conn
                .pragma_update(None, "synchronous", "OFF")
                .and_then(|()| self.conn.pragma_update(None, "fullfsync", false))
                .and_then(|()| self.conn.pragma_update(None, "checkpoint_fullfsync", false))
                .map_err(|error| database_error(&error))?;
        }
        self.hooks = Hooks {
            observer: core::cell::RefCell::new(observer),
            force_every_commit,
            skip_flush,
        };
        Ok(())
    }

    /// Calls `observer` after every statement the connection runs from now on.
    #[cfg(feature = "testing")]
    pub(crate) fn observe_with(&self, observer: Observer) {
        drop(self.hooks.observer.replace(Some(observer)));
    }

    /// Whether nothing the connection writes waits for the disk.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) const fn skips_flush(&self) -> bool {
        self.hooks.skip_flush
    }

    /// Whether every commit is forced, whatever its batch holds.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) const fn forces_every_commit(&self) -> bool {
        self.hooks.force_every_commit
    }

    /// Tells the observer, if any, that the statement `name` has returned.
    #[cfg(any(test, feature = "testing"))]
    fn observe(&self, name: &'static str) {
        if let Some(observer) = self.hooks.observer.borrow_mut().as_mut() {
            observer(name);
        }
    }

    /// Runs a query written in a test and returns the integer in the first column of each row.
    /// The store's own statements are all in `Statement`; this serves tests that look at a
    /// table no statement reads.
    #[cfg(test)]
    pub(crate) fn test_integers(&self, sql: &'static str) -> Result<Vec<i64>, StoreError> {
        let mut prepared = self
            .conn
            .prepare(sql)
            .map_err(|error| database_error(&error))?;
        let rows = prepared
            .query_map([], |row| row.get(0_usize))
            .map_err(|error| database_error(&error))?;
        rows.collect::<rusqlite::Result<Vec<i64>>>()
            .map_err(|error| database_error(&error))
    }

    /// Runs a query written in a test and returns every row, each value written out with its
    /// type, so that two databases can be compared by what queries of their schema return.
    #[cfg(test)]
    pub(crate) fn test_rows(&self, sql: &'static str) -> Result<Vec<Vec<String>>, StoreError> {
        let mut prepared = self
            .conn
            .prepare(sql)
            .map_err(|error| database_error(&error))?;
        let columns = prepared.column_count();
        let rows = prepared
            .query_map([], |row| {
                (0..columns)
                    .map(|column| {
                        let value: rusqlite::types::Value = row.get(column)?;
                        Ok(format!("{value:?}"))
                    })
                    .collect::<rusqlite::Result<Vec<String>>>()
            })
            .map_err(|error| database_error(&error))?;
        rows.collect::<rusqlite::Result<Vec<Vec<String>>>>()
            .map_err(|error| database_error(&error))
    }

    /// The plan SQLite makes for `statement` with `values` bound: the text of each step. Only a
    /// test asks, so the one place that writes SQL from text is a test's.
    #[cfg(test)]
    pub(crate) fn plan(
        &self,
        statement: Statement,
        values: &[Value<'_>],
    ) -> Result<Vec<String>, StoreError> {
        let mut prepared = self
            .conn
            .prepare(&format!("EXPLAIN QUERY PLAN {}", statement.sql()))
            .map_err(|error| database_error(&error))?;
        let rows = prepared
            .query_map(params_from_iter(sql_values(values)), |row| {
                row.get::<_, String>(3_usize)
            })
            .map_err(|error| database_error(&error))?;
        rows.collect::<rusqlite::Result<Vec<String>>>()
            .map_err(|error| database_error(&error))
    }

    /// What SQLite counted while `statement` ran on this connection since the previous call for
    /// the same statement, or since it was first prepared, and sets the counts to zero.
    ///
    /// SQLite keeps the counts with the prepared statement and adds every run to them, and
    /// neither finishing a run nor taking the statement from the cache clears them. A call
    /// before the work and one after it therefore tell what that work alone did.
    #[cfg(test)]
    pub(crate) fn counters(&self, statement: Statement) -> Result<Counters, StoreError> {
        let prepared = self
            .conn
            .prepare_cached(statement.sql())
            .map_err(|error| database_error(&error))?;
        Ok(Counters {
            full_scan_steps: prepared.reset_status(rusqlite::StatementStatus::FullscanStep),
            sorts: prepared.reset_status(rusqlite::StatementStatus::Sort),
            automatic_index_rows: prepared.reset_status(rusqlite::StatementStatus::AutoIndex),
            vm_steps: prepared.reset_status(rusqlite::StatementStatus::VmStep),
        })
    }
}

/// The version of the SQLite library the store is built with, such as `3.50.4`, for a
/// measurement or a report to name: SQLite is compiled into the program, so the system's own
/// SQLite says nothing about it.
#[must_use]
pub fn sqlite_version() -> &'static str {
    rusqlite::version()
}

fn sql_values<'a>(values: &'a [Value<'a>]) -> impl Iterator<Item = ValueRef<'a>> {
    values.iter().map(|value| value.to_sql())
}

fn writer_connection(path: &Path) -> rusqlite::Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)?;
    set_connection_settings(&conn, WRITER_CACHE)?;
    set_writer_settings(&conn)?;
    Ok(conn)
}

fn reader_connection(path: &Path) -> rusqlite::Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)?;
    set_connection_settings(&conn, READER_CACHE)?;
    Ok(conn)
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

/// A column held another type than the one asked for. In a `STRICT` table that means the file
/// was changed by something other than the store.
fn conversion_error(error: FromSqlError) -> StoreError {
    database_error(&error.into())
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::fs::File;
    use std::path::PathBuf;

    use rusqlite::config::DbConfig;
    use rusqlite::limits::Limit;
    use rusqlite::{StatementStatus, TransactionBehavior};
    use strum::VariantArray as _;
    use tempfile::TempDir;

    use super::*;
    use crate::collation::compare;

    /// An empty database file in a directory of its own, made as the store makes it.
    fn empty_file() -> (TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("zganda.sqlite3");
        let file = File::create(&path).unwrap();
        drop(file);
        (directory, path)
    }

    /// The write connection on a new file, with the file's settings written, as the store
    /// opens a new database.
    fn new_writer(path: &Path) -> Db {
        let db = Db::open_writer(path).unwrap();
        db.set_file_settings().unwrap();
        db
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
    fn the_sqlite_version_is_a_release_of_sqlite_3() {
        let version = sqlite_version();
        assert!(version.starts_with("3."), "{version}");
        assert_eq!(
            version.split('.').count(),
            3,
            "a major, a minor and a patch number"
        );
    }

    #[test]
    fn every_setting_reads_back() {
        let (_directory, path) = empty_file();
        let db = new_writer(&path);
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
        let mut writer = new_writer(&path);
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
        let mut writer = new_writer(&path);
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
        let writer = new_writer(&path);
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
        let mut expected = names.map(str::to_owned).to_vec();
        expected.sort_by(|a, b| compare(a, b));
        assert_eq!(read, expected, "the rows come back in the collator's order");
        assert_eq!(read, ["a", "A", "ä", "b", "Z"], "the root order");
        assert_eq!(
            statement.get_status(StatementStatus::Sort),
            0_i32,
            "the index gives the order"
        );
        assert_eq!(compare("a", "A"), Ordering::Less, "lower case first");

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
        let writer = new_writer(&path);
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
        let mut writer = new_writer(&path);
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
        // One transaction, so that the rows before cost one flush rather than one each.
        let setup = writer.conn.transaction().unwrap();
        for id in 0_i64..100 {
            let inserted = setup
                .execute("INSERT INTO t (id, body) VALUES (?1, ?2)", (id, &body))
                .unwrap();
            assert_eq!(inserted, 1, "one row inserted");
        }
        setup.commit().unwrap();

        let mut copies = Vec::new();
        let log = path.with_file_name("zganda.sqlite3-wal");
        let before = std::fs::metadata(&log).unwrap().len();
        let transaction = writer
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        for id in 100_i64..500 {
            let inserted = transaction
                .execute("INSERT INTO t (id, body) VALUES (?1, ?2)", (id, &body))
                .unwrap();
            assert_eq!(inserted, 1, "one row inserted");
            if (id - 99) % 100 == 0 {
                copies.push((copy_files(&path), 100_i64));
            }
        }
        let during = std::fs::metadata(&log).unwrap().len();
        assert!(
            during > before,
            "uncommitted pages were in the log: {before} then {during} octets"
        );
        assert_eq!(copies.len(), 4, "four copies during the transaction");
        transaction.commit().unwrap();
        copies.push((copy_files(&path), 500_i64));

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
        let db = new_writer(&path);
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
                "mailbox_count",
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

    /// A new database made from the schema, as the store makes one.
    fn new_database() -> (TempDir, Db) {
        let (directory, path) = empty_file();
        let db = new_writer(&path);
        db.run_script(include_str!("schema.sql")).unwrap();
        (directory, db)
    }

    #[test]
    fn every_statement_prepares() {
        let (_directory, db) = new_database();
        for statement in Statement::VARIANTS.iter().copied() {
            let prepared = db.conn.prepare(statement.sql());
            assert!(prepared.is_ok(), "{statement:?} prepares: {prepared:?}");
        }
    }

    #[test]
    fn each_command_runs() {
        let (_directory, db) = new_database();
        for statement in [
            Statement::SynchronousNormal,
            Statement::SynchronousFull,
            Statement::ForeignKeysOff,
            Statement::ForeignKeysOn,
            Statement::BeginImmediate,
            Statement::Commit,
            Statement::BeginRead,
            Statement::Rollback,
            Statement::Optimize,
        ] {
            assert_eq!(
                db.execute(statement, &[]),
                Ok(0),
                "{} runs and changes no row",
                <&'static str>::from(statement)
            );
        }
        let checkpoint = db.query_row(Statement::CheckpointTruncate, &[], |row| {
            Ok((row.integer(0)?, row.integer(1)?, row.integer(2)?))
        });
        assert_eq!(
            checkpoint,
            Ok(Some((0, 0, 0))),
            "the checkpoint was not blocked and left the log empty"
        );
    }

    #[test]
    fn the_reads_of_a_new_database() {
        let (_directory, db) = new_database();
        let integer = |row: &Row<'_>| row.integer(0);

        assert_eq!(
            db.query_row(Statement::ApplicationId, &[], integer),
            Ok(Some(0)),
            "the application id"
        );
        assert_eq!(
            db.query_row(Statement::UserVersion, &[], integer),
            Ok(Some(0)),
            "the schema number before it is written"
        );
        db.set_user_version(i32::MAX.unsigned_abs()).unwrap();
        assert_eq!(
            db.query_row(Statement::UserVersion, &[], integer),
            Ok(Some(i64::from(i32::MAX))),
            "the largest schema number SQLite holds"
        );
        assert_eq!(
            db.set_user_version(u32::MAX),
            Err(StoreError::Database {
                class: DatabaseClass::Other,
                code: 0_i32,
            }),
            "a schema number SQLite cannot hold"
        );
        assert_eq!(
            db.query_row(Statement::UserVersion, &[], integer),
            Ok(Some(i64::from(i32::MAX))),
            "the refused number was not written"
        );
        let tables = db.query_row(Statement::TableCount, &[], integer).unwrap();
        assert!(
            tables.is_some_and(|count| count >= 15),
            "the schema's tables: {tables:?}"
        );

        let mut faults = Vec::new();
        db.query_each(Statement::IntegrityCheck, &[], |row| {
            faults.push(row.text(0)?.to_owned());
            Ok(())
        })
        .unwrap();
        assert_eq!(faults, ["ok"], "the integrity check");
        let mut broken = 0_u32;
        db.query_each(Statement::ForeignKeyCheck, &[], |_row| {
            broken = broken.saturating_add(1);
            Ok(())
        })
        .unwrap();
        assert_eq!(broken, 0, "no foreign key is broken");
    }

    #[test]
    fn a_failure_in_a_row_stops_the_read() {
        let (_directory, db) = new_database();
        let refusal = StoreError::Closed;
        let mut calls = 0_u32;
        let read = db.query_each(Statement::IntegrityCheck, &[], |_row| {
            calls = calls.saturating_add(1);
            Err(StoreError::Closed)
        });
        assert_eq!(read, Err(refusal.clone()), "the reader's error is returned");
        assert_eq!(calls, 1, "no row is read after the error");
        assert_eq!(
            db.query_row(Statement::UserVersion, &[], |_row| Err::<(), _>(
                StoreError::Closed
            )),
            Err(refusal),
            "the reader's error is returned"
        );
    }

    #[test]
    fn values_bind_and_columns_read_by_type() {
        let (_directory, db) = new_database();
        let bytes = [0_u8, 0xFF, 7];
        let values = [
            Value::Integer(i64::MIN),
            Value::Text("نام 名前"),
            Value::Blob(&bytes),
            Value::Null,
        ];
        let mut prepared = db
            .conn
            .prepare("SELECT ?1, ?2, ?3, ?4, typeof(?1), typeof(?2), typeof(?3), typeof(?4)")
            .unwrap();
        let mut rows = prepared
            .query(params_from_iter(sql_values(&values)))
            .unwrap();
        let row = Row {
            row: rows.next().unwrap().unwrap(),
        };

        assert_eq!(row.integer(0), Ok(i64::MIN), "an integer");
        assert_eq!(row.optional_integer(0), Ok(Some(i64::MIN)), "an integer");
        assert_eq!(row.text(1), Ok("نام 名前"), "text");
        assert_eq!(row.optional_text(1), Ok(Some("نام 名前")), "text");
        assert_eq!(row.blob(2), Ok(&bytes[..]), "bytes");
        assert_eq!(row.optional_blob(2), Ok(Some(&bytes[..])), "bytes");
        assert_eq!(row.optional_integer(3), Ok(None), "NULL as an integer");
        assert_eq!(row.optional_text(3), Ok(None), "NULL as text");
        assert_eq!(row.optional_blob(3), Ok(None), "NULL as bytes");
        let types: Vec<&str> = (4..8).map(|column| row.text(column).unwrap()).collect();
        assert_eq!(
            types,
            ["integer", "text", "blob", "null"],
            "each value is bound as its own type"
        );

        let other = StoreError::Database {
            class: DatabaseClass::Other,
            code: 0_i32,
        };
        assert_eq!(
            row.integer(1),
            Err(other.clone()),
            "text read as an integer"
        );
        assert_eq!(row.text(0), Err(other.clone()), "an integer read as text");
        assert_eq!(row.blob(1), Err(other.clone()), "text read as bytes");
        assert_eq!(
            row.integer(3),
            Err(other.clone()),
            "NULL read as an integer"
        );
        assert_eq!(row.integer(8), Err(other), "a column past the last");
    }

    #[test]
    fn a_failed_write_transaction_is_rolled_back() {
        let (_directory, db) = new_database();
        let refused = db.write_transaction(|| {
            db.run_script("INSERT INTO id_account (id) VALUES (1)")?;
            db.run_script("INSERT INTO id_account (id) VALUES (1)")
        });
        assert!(
            matches!(
                refused,
                Err(StoreError::Database {
                    class: DatabaseClass::Constraint,
                    code: _
                })
            ),
            "the second row is refused: {refused:?}"
        );
        assert!(db.conn.is_autocommit(), "no transaction is left open");
        assert_eq!(
            db.test_integers("SELECT id FROM id_account"),
            Ok(vec![]),
            "the first row was rolled back"
        );

        let written =
            db.write_transaction(|| db.run_script("INSERT INTO id_account (id) VALUES (2)"));
        assert_eq!(written, Ok(()), "a write that succeeds");
        assert!(db.conn.is_autocommit(), "the transaction was committed");
        assert_eq!(
            db.test_integers("SELECT id FROM id_account"),
            Ok(vec![2]),
            "the row was committed"
        );
    }

    #[test]
    fn a_value_without_a_parameter_is_refused() {
        let (_directory, db) = new_database();
        assert_eq!(
            db.execute(Statement::Commit, &[Value::Integer(1)]),
            Err(StoreError::Database {
                class: DatabaseClass::Other,
                code: 0_i32,
            }),
            "a value for a statement without parameters is refused"
        );
    }

    #[test]
    fn counters_cover_the_runs_since_the_last_read() {
        let (_directory, db) = new_database();
        let run = |on: &Db| {
            let _: Option<i64> = on
                .query_row(Statement::TableCount, &[], |row| row.integer(0))
                .unwrap();
        };
        let none = Counters {
            full_scan_steps: 0,
            sorts: 0,
            automatic_index_rows: 0,
            vm_steps: 0,
        };
        assert_eq!(
            db.counters(Statement::TableCount).unwrap(),
            none,
            "nothing is counted before the statement runs"
        );

        run(&db);
        let once = db.counters(Statement::TableCount).unwrap();
        assert!(
            once.full_scan_steps > 0_i32,
            "the schema table is scanned to count the tables"
        );
        assert_eq!(once.sorts, 0_i32, "no sort");
        assert!(once.vm_steps > 0_i32, "a run takes steps");
        assert_eq!(
            db.counters(Statement::TableCount).unwrap(),
            none,
            "a read sets the counts to zero"
        );

        run(&db);
        run(&db);
        let twice = db.counters(Statement::TableCount).unwrap();
        assert_eq!(
            twice.full_scan_steps,
            once.full_scan_steps.saturating_mul(2_i32),
            "runs between two reads add up"
        );
        assert_eq!(
            twice.vm_steps,
            once.vm_steps.saturating_mul(2_i32),
            "and so do the steps"
        );
    }
}
