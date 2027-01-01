// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Opening the database on the write connection: the file is created when absent, initialised
//! when it holds nothing yet, and otherwise refused unless it is a file of this program's
//! layout or of one it can migrate; then the pending migrations run, the indexes are built
//! again if the collation changed, and identifiers that nothing uses are deleted.

use std::path::Path;

use crate::collation::COLLATION_STAMP;
use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::{DatabaseClass, StoreError};
use crate::file::create_private;
use crate::migrate::{Migration, migrate, oldest};
use crate::schema::{APPLICATION_ID, SCHEMA, SCHEMA_NUMBER};

/// What opening did to the database, for the caller to log.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Opened {
    /// The file was new, or held nothing yet, and was initialised.
    pub created: bool,
    /// The schema numbers the file was migrated from and to, when it was migrated.
    pub migrated: Option<(u32, u32)>,
    /// The indexes in the display order of names were built again, since they had been built
    /// in another order.
    pub reindexed: bool,
    /// The number of identifiers deleted because nothing used them.
    pub swept: u64,
}

/// Opens the write connection on the database in `directory`, creating the directory and the
/// file when absent, and makes the file ready for the writer, running the `migrations` its
/// schema number is older than.
pub(crate) fn open_writer_connection(
    directory: &Path,
    migrations: &[Migration],
) -> Result<(Db, Opened), StoreError> {
    let path = create_private(directory)?;
    let db = Db::open_writer(&path)?;
    let created = !is_initialised(&db)? && initialise(&db)?;
    let migrated = if created {
        None
    } else {
        let found = check_file(&db, oldest(migrations))?;
        db.check_journal_mode()?;
        migrate(&db, found, migrations)?
    };
    let reindexed = restamp(&db)?;
    let swept = sweep(&db)?;
    Ok((
        db,
        Opened {
            created,
            migrated,
            reindexed,
            swept,
        },
    ))
}

/// Whether the file holds a table or an application id. A first open that stopped before its
/// transaction committed leaves neither, so such a file is initialised again like a new one.
fn is_initialised(db: &Db) -> Result<bool, StoreError> {
    Ok(integer(db, Statement::TableCount)? != 0 || integer(db, Statement::ApplicationId)? != 0)
}

/// Writes the file's settings, then the application id, the schema, its number and the one
/// row of `store_meta`, in one transaction, so that a file is either initialised in full or
/// not at all. Returns whether it did: the file is looked at again inside the transaction, and
/// one that another connection has initialised by then is checked like any other.
fn initialise(db: &Db) -> Result<bool, StoreError> {
    db.set_file_settings()?;
    db.write_transaction(|| {
        // The write lock is held from here, so what this reads cannot change before the commit.
        if is_initialised(db)? {
            return Ok(false);
        }
        db.set_application_id(APPLICATION_ID)?;
        db.run_script(SCHEMA)?;
        db.set_user_version(SCHEMA_NUMBER)?;
        let _: usize = db.execute(
            Statement::InsertMeta,
            &[Value::Text(COLLATION_STAMP), Value::Text(SCHEMA)],
        )?;
        Ok(true)
    })
}

/// Checks that an initialised file is one this program reads: its application id is ours, its
/// schema number is between `oldest` and this program's, and a file at this program's number
/// was made from this program's schema text. Returns the file's schema number.
///
/// Each check only reads, so a refused file is left as it was.
fn check_file(db: &Db, oldest: u32) -> Result<u32, StoreError> {
    if integer(db, Statement::ApplicationId)? != i64::from(APPLICATION_ID) {
        return Err(StoreError::NotOurs);
    }
    // SQLite holds the schema number as a signed 32-bit integer. No version of this program
    // writes a negative one, so a file that holds one was written by another program.
    let Ok(found) = u32::try_from(integer(db, Statement::UserVersion)?) else {
        return Err(StoreError::NotOurs);
    };
    if found > SCHEMA_NUMBER {
        return Err(StoreError::TooNew {
            found,
            known: SCHEMA_NUMBER,
        });
    }
    if found < oldest {
        return Err(StoreError::TooOld { found, oldest });
    }
    if found == SCHEMA_NUMBER {
        let same = db.query_row(Statement::SchemaText, &[], |row| Ok(row.text(0)? == SCHEMA))?;
        if same != Some(true) {
            return Err(StoreError::OtherLayout);
        }
    }
    Ok(found)
}

/// Builds the indexes in the display order of names again and writes the program's stamp, in
/// one transaction, when the file's stamp is another. Returns whether it did.
fn restamp(db: &Db) -> Result<bool, StoreError> {
    let same = db
        .query_row(Statement::CollationStamp, &[], |row| {
            Ok(row.text(0)? == COLLATION_STAMP)
        })?
        .ok_or(StoreError::OtherLayout)?;
    if same {
        return Ok(false);
    }
    db.write_transaction(|| {
        let _: usize = db.execute(Statement::ReindexCollation, &[])?;
        let _: usize = db.execute(
            Statement::WriteCollationStamp,
            &[Value::Text(COLLATION_STAMP)],
        )?;
        Ok(())
    })?;
    Ok(true)
}

/// Deletes, in one transaction, the identifiers that nothing uses and that no server will ask
/// for: those assigned to a caller that never wrote their entity. No caller holds one while
/// the store opens. Account identifiers go last, once the identifiers that name them are gone.
/// Returns how many were deleted.
fn sweep(db: &Db) -> Result<u64, StoreError> {
    db.write_transaction(|| {
        let mut swept = 0_u64;
        for statement in [
            Statement::SweepMailboxes,
            Statement::SweepThreads,
            Statement::SweepMessages,
            Statement::SweepIdentities,
            Statement::SweepAccounts,
        ] {
            let deleted = db.execute(statement, &[])?;
            swept = swept.saturating_add(u64::try_from(deleted).unwrap_or(u64::MAX));
        }
        Ok(swept)
    })
}

/// The integer a statement that returns one row of one integer returns.
fn integer(db: &Db, statement: Statement) -> Result<i64, StoreError> {
    db.query_row(statement, &[], |row| row.integer(0))?
        .ok_or(StoreError::Database {
            class: DatabaseClass::Other,
            code: 0_i32,
        })
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File, Permissions};
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::*;
    use crate::file::FILE_NAME;
    use crate::migrate::MIGRATIONS;

    /// A temporary directory and, inside it, the path of a store's directory not yet made.
    fn directory() -> (TempDir, PathBuf) {
        let temporary = tempfile::tempdir().unwrap();
        let directory = temporary.path().join("store");
        (temporary, directory)
    }

    /// Opens the store's database in `directory` and closes it again.
    fn open(directory: &Path) -> Result<Opened, StoreError> {
        open_writer_connection(directory, MIGRATIONS).map(|(_db, opened)| opened)
    }

    /// A write connection on the database in `directory`, which must exist, that changes
    /// nothing as it opens.
    fn writer(directory: &Path) -> Db {
        Db::open_writer(&directory.join(FILE_NAME)).unwrap()
    }

    /// An empty database file in a new directory.
    fn empty_file(directory: &Path) {
        fs::create_dir_all(directory).unwrap();
        let file = File::create(directory.join(FILE_NAME)).unwrap();
        drop(file);
    }

    /// The permission bits of `path`, in octal.
    fn mode(path: &Path) -> String {
        format!(
            "{:o}",
            fs::metadata(path).unwrap().permissions().mode() & 0o777
        )
    }

    fn integer(db: &Db, statement: Statement) -> i64 {
        db.query_row(statement, &[], |row| row.integer(0))
            .unwrap()
            .unwrap()
    }

    /// The bytes of the database file and of its log, when there is one.
    fn bytes(directory: &Path) -> (Vec<u8>, Option<Vec<u8>>) {
        let file = fs::read(directory.join(FILE_NAME)).unwrap();
        let log = directory.join(format!("{FILE_NAME}-wal"));
        (file, log.exists().then(|| fs::read(&log).unwrap()))
    }

    /// The names in `directory`, sorted.
    fn names(directory: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    const NOTHING_DONE: Opened = Opened {
        created: false,
        migrated: None,
        reindexed: false,
        swept: 0,
    };

    // Modes are asserted as they are under a umask of 022, the usual one, which leaves the
    // owner's bits alone. The test sets no umask, since the umask belongs to the whole process.
    #[test]
    fn a_new_directory_is_created_private() {
        let (_temporary, directory) = directory();
        let (db, opened) = open_writer_connection(&directory, MIGRATIONS).unwrap();

        assert!(opened.created, "a new database");
        assert_eq!(mode(&directory), "700", "the directory");
        for suffix in ["", "-wal", "-shm"] {
            let path = directory.join(format!("{FILE_NAME}{suffix}"));
            assert_eq!(mode(&path), "600", "the file {FILE_NAME}{suffix}");
        }
        drop(db);
    }

    #[test]
    fn an_existing_directory_keeps_its_mode() {
        let (_temporary, directory) = directory();
        fs::create_dir_all(&directory).unwrap();
        fs::set_permissions(&directory, Permissions::from_mode(0o755)).unwrap();

        let opened = open(&directory).unwrap();
        assert!(opened.created, "a new database");
        assert_eq!(mode(&directory), "755", "the directory keeps its mode");
    }

    #[test]
    fn a_second_open_creates_nothing() {
        let (_temporary, directory) = directory();
        assert_eq!(
            open(&directory),
            Ok(Opened {
                created: true,
                ..NOTHING_DONE
            }),
            "the first open creates the database and does nothing else"
        );
        assert_eq!(
            open(&directory),
            Ok(NOTHING_DONE),
            "the second open does nothing"
        );
    }

    #[test]
    fn a_file_initialised_by_another_opener_meanwhile_is_checked() {
        let (_temporary, directory) = directory();
        empty_file(&directory);
        let first = writer(&directory);
        let second = writer(&directory);
        assert!(!is_initialised(&first).unwrap(), "new to the first");
        assert!(!is_initialised(&second).unwrap(), "new to the second");

        assert_eq!(initialise(&first), Ok(true), "the first initialises");
        assert_eq!(initialise(&second), Ok(false), "the second finds it done");
        assert_eq!(
            integer(&second, Statement::TableCount),
            17,
            "one schema and SQLite's sequence table"
        );
        drop((first, second));
        assert_eq!(open(&directory), Ok(NOTHING_DONE), "a file like any other");
    }

    #[test]
    fn an_interrupted_first_open_is_initialised() {
        let (_zero_temporary, zero) = directory();
        empty_file(&zero);

        // The state a first open leaves when it stops after writing the file's settings and
        // before the transaction that makes the tables.
        let (_settings_temporary, settings) = directory();
        empty_file(&settings);
        let connection = writer(&settings);
        connection.set_file_settings().unwrap();
        drop(connection);
        assert!(
            !bytes(&settings).0.is_empty(),
            "the settings were written to the file"
        );

        for (directory, what) in [
            (&zero, "an empty file"),
            (&settings, "a file with settings"),
        ] {
            let opened = open(directory).unwrap();
            assert!(opened.created, "{what} is initialised");
            let db = writer(directory);
            assert_eq!(
                integer(&db, Statement::ApplicationId),
                i64::from(APPLICATION_ID),
                "{what} has our application id"
            );
            assert_eq!(
                integer(&db, Statement::UserVersion),
                i64::from(SCHEMA_NUMBER),
                "{what} has the schema number"
            );
            drop(db);
            assert_eq!(
                open(directory),
                Ok(NOTHING_DONE),
                "{what} opened again creates nothing"
            );
        }
    }

    /// Makes a database file in `directory` by running `script` on an empty file, and returns
    /// its bytes.
    fn foreign_file(directory: &Path, script: &'static str) -> (Vec<u8>, Option<Vec<u8>>) {
        empty_file(directory);
        writer(directory).run_script(script).unwrap();
        bytes(directory)
    }

    #[cfg(feature = "testing")]
    #[test]
    fn the_number_a_test_is_told_is_the_one_a_new_file_stores() {
        let (_temporary, directory) = directory();
        let _: Opened = open(&directory).unwrap();
        assert_eq!(
            integer(&writer(&directory), Statement::UserVersion),
            i64::from(crate::LAYOUT_NUMBER)
        );
    }

    #[test]
    fn a_file_of_another_program_is_refused() {
        let scripts = [
            "CREATE TABLE t (x INTEGER) STRICT",
            "PRAGMA application_id = 7; CREATE TABLE t (x INTEGER) STRICT",
            "PRAGMA application_id = 7",
            // SQLite holds the schema number as a signed 32-bit integer. No version of this
            // program writes a negative one, so a file holding one was written by another.
            "PRAGMA application_id = 2053598820; PRAGMA user_version = -1;
             CREATE TABLE t (x INTEGER) STRICT",
        ];
        for script in scripts {
            let (_temporary, directory) = directory();
            let before = foreign_file(&directory, script);
            assert_eq!(open(&directory), Err(StoreError::NotOurs), "{script}");
            assert_eq!(bytes(&directory), before, "{script}: the file is unchanged");
        }
    }

    #[test]
    fn a_newer_file_is_refused() {
        let (_temporary, directory) = directory();
        let _: Opened = open(&directory).unwrap();
        writer(&directory).set_user_version(2).unwrap();
        let before = bytes(&directory);

        assert_eq!(
            open(&directory),
            Err(StoreError::TooNew { found: 2, known: 1 }),
            "a schema number above the program's"
        );
        assert_eq!(bytes(&directory), before, "the file is unchanged");
    }

    #[test]
    fn an_older_file_is_refused() {
        let (_temporary, directory) = directory();
        let _: Opened = open(&directory).unwrap();
        let before = bytes(&directory);

        // The first migration moves a file to 3, so the oldest number it starts from is 2.
        let migrations = [Migration {
            to: 3,
            script: "CREATE TABLE extra (x INTEGER) STRICT",
        }];
        assert_eq!(
            open_writer_connection(&directory, &migrations).map(|(_db, opened)| opened),
            Err(StoreError::TooOld {
                found: 1,
                oldest: 2
            }),
            "a schema number below the oldest the program migrates"
        );
        assert_eq!(bytes(&directory), before, "the file is unchanged");
    }

    #[test]
    fn opening_runs_the_pending_migrations() {
        let (_temporary, directory) = directory();
        let _: Opened = open(&directory).unwrap();
        let migrations = [Migration {
            to: 2,
            script: "CREATE TABLE extra (x INTEGER) STRICT",
        }];

        let (db, opened) = open_writer_connection(&directory, &migrations).unwrap();
        assert_eq!(
            opened,
            Opened {
                migrated: Some((1, 2)),
                ..NOTHING_DONE
            },
            "the file is migrated from 1 to 2"
        );
        assert_eq!(integer(&db, Statement::UserVersion), 2, "the schema number");
        assert_eq!(
            db.test_integers("SELECT count(*) FROM extra"),
            Ok(vec![0]),
            "the migration's table"
        );
    }

    #[test]
    fn another_layout_is_refused() {
        let (_temporary, directory) = directory();
        let _: Opened = open(&directory).unwrap();
        let db = writer(&directory);
        db.run_script(
            "UPDATE store_meta SET schema_text = replace(
                 schema_text,
                 '    seq INTEGER NOT NULL CHECK (seq >= 0),',
                 '    seq INTEGER NOT NULL CHECK (seq >= 0),
    extra INTEGER,'
             )",
        )
        .unwrap();
        let stored = db
            .query_row(Statement::SchemaText, &[], |row| {
                Ok(row.text(0)?.to_owned())
            })
            .unwrap()
            .unwrap();
        assert_eq!(
            stored,
            SCHEMA.replacen(
                "    seq INTEGER NOT NULL CHECK (seq >= 0),\n",
                "    seq INTEGER NOT NULL CHECK (seq >= 0),\n    extra INTEGER,\n",
                1
            ),
            "the stored text is the schema with one more column"
        );
        assert_ne!(stored, SCHEMA, "the stored text differs");
        drop(db);
        let before = bytes(&directory);

        assert_eq!(open(&directory), Err(StoreError::OtherLayout), "the layout");
        assert_eq!(bytes(&directory), before, "the file is unchanged");
    }

    #[test]
    fn a_changed_stamp_reindexes() {
        let (_temporary, directory) = directory();
        let _: Opened = open(&directory).unwrap();
        writer(&directory)
            .run_script("UPDATE store_meta SET collation_stamp = 'root-0'")
            .unwrap();

        assert_eq!(
            open(&directory),
            Ok(Opened {
                reindexed: true,
                ..NOTHING_DONE
            }),
            "another stamp reindexes"
        );
        let stamp = writer(&directory)
            .query_row(Statement::CollationStamp, &[], |row| {
                Ok(row.text(0)?.to_owned())
            })
            .unwrap();
        assert_eq!(
            stamp.as_deref(),
            Some(COLLATION_STAMP),
            "the program's stamp"
        );
        assert_eq!(open(&directory), Ok(NOTHING_DONE), "no second reindex");
    }

    #[test]
    fn unused_identifiers_are_swept() {
        let (_temporary, directory) = directory();
        let _: Opened = open(&directory).unwrap();
        writer(&directory)
            .run_script(
                "INSERT INTO id_account (id) VALUES (1), (2);
                 INSERT INTO id_mailbox (id, account, server_ref)
                 VALUES (1, 1, NULL), (2, 1, X'6D32'), (3, 1, NULL), (4, 1, X'6D34');
                 INSERT INTO mailbox (id, account, parent, name, sort_order, rights, subscription)
                 VALUES (4, 1, 3, 'Inbox', 0, 0, 1);",
            )
            .unwrap();

        assert_eq!(
            open(&directory),
            Ok(Opened {
                swept: 2,
                ..NOTHING_DONE
            }),
            "the mailbox identifier without a server reference and the unnamed account"
        );
        let db = writer(&directory);
        assert_eq!(
            db.test_integers("SELECT id FROM id_mailbox ORDER BY id"),
            Ok(vec![2, 3, 4]),
            "the mailbox identifiers with a server reference, or named as a parent, stay"
        );
        assert_eq!(
            db.test_integers("SELECT id FROM id_account ORDER BY id"),
            Ok(vec![1]),
            "the account an identifier names stays"
        );
    }

    #[test]
    fn a_directory_that_cannot_be_written_is_a_typed_failure() {
        // A directory the owner may read but not write.
        let (_read_only_temporary, read_only) = directory();
        fs::create_dir_all(&read_only).unwrap();
        fs::set_permissions(&read_only, Permissions::from_mode(0o500)).unwrap();
        let read_only_refused = open(&read_only);
        let left = names(&read_only);
        fs::set_permissions(&read_only, Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            read_only_refused,
            Err(StoreError::Database {
                class: DatabaseClass::Permission,
                code: 0_i32
            }),
            "a directory that cannot be written"
        );
        assert!(left.is_empty(), "nothing was created: {left:?}");

        // A directory where the database file should be.
        let (_occupied_temporary, occupied) = directory();
        fs::create_dir_all(occupied.join(FILE_NAME)).unwrap();
        let occupied_refused = open(&occupied);
        assert!(
            matches!(
                occupied_refused,
                Err(StoreError::Database {
                    class: DatabaseClass::Io,
                    code
                }) if code & 0xFF_i32 == 14_i32
            ),
            "a directory named as the file cannot be opened: {occupied_refused:?}"
        );
        assert_eq!(names(&occupied), [FILE_NAME], "nothing was created");
        assert!(
            names(&occupied.join(FILE_NAME)).is_empty(),
            "nothing was created in the directory"
        );

        // A path that passes through a regular file.
        let (temporary, _) = directory();
        let file = temporary.path().join("file");
        fs::write(&file, b"text").unwrap();
        assert_eq!(
            open(&file.join("store")),
            Err(StoreError::Database {
                class: DatabaseClass::Io,
                code: 0_i32
            }),
            "a path through a regular file"
        );
        assert_eq!(names(temporary.path()), ["file"], "nothing was created");
        assert_eq!(fs::read(&file).unwrap(), b"text", "the file is unchanged");
    }
}
