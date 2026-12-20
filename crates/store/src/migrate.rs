// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Moving a file from an older schema number to this program's, by numbered scripts.

use crate::db::Db;
use crate::db::statement::Statement;
use crate::error::{DatabaseClass, StoreError};
use crate::schema::SCHEMA_NUMBER;

/// A script that moves a file from schema number `to - 1` to `to`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Migration {
    /// The schema number the file has once the script has run.
    pub(crate) to: u32,
    /// The statements, which take no values. A script runs inside the loop's transaction, with
    /// foreign keys off, so it begins and commits nothing itself.
    pub(crate) script: &'static str,
}

/// The program's migrations, in order of their numbers, the last one `SCHEMA_NUMBER`.
///
/// The list is empty while every file is made from `SCHEMA`, whose text a file stores and
/// opening compares, so a file of another layout is refused instead of migrated.
pub(crate) const MIGRATIONS: &[Migration] = &[];

/// The extended result code SQLite gives a foreign key that names no row at commit,
/// `SQLITE_CONSTRAINT_FOREIGNKEY`. The loop returns it when its own check finds such a row.
const FOREIGN_KEY_CODE: i32 = 787;

/// The oldest schema number `migrate` can start from with `migrations`: the number before the
/// first migration's, or `SCHEMA_NUMBER` when there is none.
pub(crate) fn oldest(migrations: &[Migration]) -> u32 {
    migrations
        .first()
        .map_or(SCHEMA_NUMBER, |first| first.to.saturating_sub(1))
}

/// Runs every migration whose number is above `found`, the file's schema number, in one
/// transaction, and returns the numbers migrated from and to, or none when nothing was pending.
///
/// Foreign keys are off while the scripts run: SQLite cannot change the setting inside a
/// transaction, and a table rebuilt with them on would delete or refuse the rows that name it.
/// Before the commit, a row whose foreign key names no row rolls everything back and is a
/// `Constraint` failure. Foreign keys are turned on again and read back whether or not the
/// scripts succeeded. Schema statements are transactional in SQLite, so a crash part way
/// leaves the old number, and the next open migrates again.
pub(crate) fn migrate(
    db: &Db,
    found: u32,
    migrations: &[Migration],
) -> Result<Option<(u32, u32)>, StoreError> {
    let Some(last) = migrations.last().filter(|last| last.to > found) else {
        return Ok(None);
    };
    let _: usize = db.execute(Statement::ForeignKeysOff, &[])?;
    let migrated = db.write_transaction(|| {
        for migration in migrations.iter().filter(|migration| migration.to > found) {
            db.run_script(migration.script)?;
        }
        if db
            .query_row(Statement::ForeignKeyCheck, &[], |_row| Ok(()))?
            .is_some()
        {
            return Err(StoreError::Database {
                class: DatabaseClass::Constraint,
                code: FOREIGN_KEY_CODE,
            });
        }
        db.set_user_version(last.to)
    });
    let restored = db
        .execute(Statement::ForeignKeysOn, &[])
        .and_then(|_changed: usize| db.check_foreign_keys());
    migrated?;
    restored?;
    Ok(Some((found, last.to)))
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    use tempfile::TempDir;

    use super::*;

    const V1: &str = include_str!("../tests/data/migrate/v1.sql");
    const FRESH_V3: &str = include_str!("../tests/data/migrate/fresh-v3.sql");

    const FIXTURE: &[Migration] = &[
        Migration {
            to: 2,
            script: include_str!("../tests/data/migrate/m2.sql"),
        },
        Migration {
            to: 3,
            script: include_str!("../tests/data/migrate/m3.sql"),
        },
    ];

    /// A migration that deletes a folder some notes are in.
    const ORPHANS: &[Migration] = &[Migration {
        to: 2,
        script: "DELETE FROM folder WHERE id = 2",
    }];

    /// A database in a new file, made by `script`.
    fn database(script: &'static str) -> (TempDir, Db) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture.sqlite3");
        let file = File::create(&path).unwrap();
        drop(file);
        let db = Db::open_writer(&path).unwrap();
        db.set_file_settings().unwrap();
        db.run_script(script).unwrap();
        (directory, db)
    }

    /// What the schema of `db` is made of, as queries of SQLite's tables and table-valued
    /// pragmas return it, each query named: every column, every index with its columns, every
    /// foreign key, and every table with its strictness. Columns come first, so that a missing
    /// column is named rather than counted. An index's position in its table's list is left
    /// out, since it follows the order the indexes were made in.
    fn structure(db: &Db) -> Vec<(&'static str, Vec<Vec<String>>)> {
        [
            (
                "columns",
                "SELECT t.name, c.* FROM sqlite_schema AS t, pragma_table_xinfo(t.name) AS c
                 WHERE t.type = 'table' ORDER BY t.name, c.cid",
            ),
            (
                "indexes",
                "SELECT t.name, i.name, i.\"unique\", i.origin, i.partial, x.*
                 FROM sqlite_schema AS t, pragma_index_list(t.name) AS i,
                     pragma_index_xinfo(i.name) AS x
                 WHERE t.type = 'table' ORDER BY t.name, i.name, x.seqno",
            ),
            (
                "foreign keys",
                "SELECT t.name, f.* FROM sqlite_schema AS t, pragma_foreign_key_list(t.name) AS f
                 WHERE t.type = 'table' ORDER BY t.name, f.id, f.seq",
            ),
            (
                "tables",
                "SELECT name, type, ncol, wr, strict FROM pragma_table_list
                 WHERE schema = 'main' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'
                 ORDER BY name",
            ),
        ]
        .map(|(what, sql)| (what, db.test_rows(sql).unwrap()))
        .to_vec()
    }

    /// Every row of the fixture's tables.
    fn rows(db: &Db) -> Vec<Vec<String>> {
        db.test_rows(
            "SELECT 'folder', id, name, sort_order, NULL FROM folder
             UNION ALL SELECT 'note', id, folder, title, NULL FROM note
             UNION ALL SELECT 'tag', id, label, NULL, NULL FROM tag
             ORDER BY 1, 2",
        )
        .unwrap()
    }

    fn rows_of(db: &Db, sql: &'static str) -> Vec<Vec<String>> {
        db.test_rows(sql).unwrap()
    }

    fn row(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn user_version(db: &Db) -> i64 {
        db.query_row(Statement::UserVersion, &[], |row| row.integer(0))
            .unwrap()
            .unwrap()
    }

    fn foreign_keys_on(db: &Db) -> bool {
        db.test_integers("PRAGMA foreign_keys").unwrap() == [1]
    }

    /// The rows `PRAGMA foreign_key_check` and `PRAGMA integrity_check` return.
    fn checks(db: &Db) -> (u32, Vec<String>) {
        let mut broken = 0_u32;
        db.query_each(Statement::ForeignKeyCheck, &[], |_row| {
            broken = broken.saturating_add(1);
            Ok(())
        })
        .unwrap();
        let mut faults = Vec::new();
        db.query_each(Statement::IntegrityCheck, &[], |row| {
            faults.push(row.text(0)?.to_owned());
            Ok(())
        })
        .unwrap();
        (broken, faults)
    }

    #[test]
    fn the_fixture_migrates_to_the_fresh_layout() {
        let (_directory, db) = database(V1);
        let (_fresh_directory, fresh) = database(FRESH_V3);

        assert_eq!(
            migrate(&db, 1, FIXTURE),
            Ok(Some((1, 3))),
            "migrated from 1 to 3"
        );
        for ((what, migrated), (_, expected)) in structure(&db).into_iter().zip(structure(&fresh)) {
            assert_eq!(migrated, expected, "the {what} of the fresh layout");
        }
        assert_eq!(checks(&db), (0, vec!["ok".to_owned()]), "the checks");
        assert_eq!(user_version(&db), 3, "the schema number");
        assert_eq!(
            rows_of(&db, "SELECT id, name, sort_order FROM folder ORDER BY id"),
            [
                row(&["Integer(1)", "Text(\"Inbox\")", "Integer(1)"]),
                // `Debug` writes the zero-width non-joiner inside the word as an escape.
                row(&["Integer(2)", "Text(\"نامه\\u{200c}ها\")", "Integer(2)"]),
            ],
            "every folder, with its values"
        );
        assert_eq!(
            rows_of(
                &db,
                "SELECT id, folder, title, pinned FROM note ORDER BY id"
            ),
            [
                row(&["Integer(1)", "Integer(1)", "Text(\"first\")", "Integer(0)"]),
                row(&["Integer(2)", "Integer(1)", "Text(\"second\")", "Integer(0)"]),
                row(&["Integer(3)", "Integer(2)", "Text(\"third\")", "Integer(0)"]),
            ],
            "every note, with its values and the new column at its default"
        );
        assert_eq!(
            rows_of(&db, "SELECT id, label FROM tag ORDER BY id"),
            [
                row(&["Integer(1)", "Text(\"work\")"]),
                row(&["Integer(2)", "Text(\"home\")"]),
            ],
            "every tag, with its values"
        );
    }

    #[test]
    fn a_migration_that_orphans_a_row_changes_nothing() {
        let (_directory, db) = database(V1);
        let before = (structure(&db), rows(&db));

        assert_eq!(
            migrate(&db, 1, ORPHANS),
            Err(StoreError::Database {
                class: DatabaseClass::Constraint,
                code: FOREIGN_KEY_CODE,
            }),
            "a note left in no folder"
        );
        assert_eq!(user_version(&db), 1, "the schema number");
        assert_eq!((structure(&db), rows(&db)), before, "the tables as before");
    }

    #[test]
    fn migrating_twice_does_nothing() {
        let (_directory, db) = database(V1);
        assert_eq!(migrate(&db, 1, FIXTURE), Ok(Some((1, 3))), "the first time");
        let before = (structure(&db), rows(&db));

        assert_eq!(migrate(&db, 3, FIXTURE), Ok(None), "the second time");
        assert_eq!(migrate(&db, 1, &[]), Ok(None), "with no migrations");
        assert_eq!((structure(&db), rows(&db)), before, "nothing changed");
    }

    #[test]
    fn foreign_keys_are_on_afterwards() {
        let (_directory, db) = database(V1);
        let _: Option<(u32, u32)> = migrate(&db, 1, FIXTURE).unwrap();
        assert!(foreign_keys_on(&db), "after a migration");

        let (_failed_directory, failed) = database(V1);
        let _: StoreError = migrate(&failed, 1, ORPHANS).unwrap_err();
        assert!(foreign_keys_on(&failed), "after a migration that failed");
    }

    /// A copy of a database file and its log, taken after a statement.
    struct Image {
        directory: TempDir,
        statement: &'static str,
        committed: bool,
        /// The length of the log in octets, zero where there was none.
        log: u64,
    }

    /// The length of the log beside `path`, or zero when there is none.
    fn log_length(path: &Path) -> u64 {
        let name = path.file_name().unwrap().to_str().unwrap();
        fs::metadata(path.with_file_name(format!("{name}-wal")))
            .map_or(0, |metadata| metadata.len())
    }

    /// Copies `path` and its log, when there is one, into a new directory. The shared-memory
    /// file is left behind: SQLite builds it again from the log.
    fn copy(path: &Path) -> TempDir {
        let directory = tempfile::tempdir().unwrap();
        let name = path.file_name().unwrap();
        let _: u64 = fs::copy(path, directory.path().join(name)).unwrap();
        let log = path.with_file_name(format!("{}-wal", name.to_str().unwrap()));
        if log.exists() {
            let _: u64 = fs::copy(&log, directory.path().join(log.file_name().unwrap())).unwrap();
        }
        directory
    }

    #[test]
    fn the_migration_survives_a_kill_at_every_statement() {
        let (directory, mut db) = database(V1);
        // Folders with long names, so that rebuilding their table writes more pages than the
        // cache holds, and some reach the log before the commit.
        db.run_script(
            "WITH RECURSIVE n (i) AS (SELECT 3 UNION ALL SELECT i + 1 FROM n WHERE i < 300)
             INSERT INTO folder (id, name, sort_order)
             SELECT i, replace(hex(zeroblob(100)), '0', 'x') || i, i FROM n",
        )
        .unwrap();
        db.set_user_version(1).unwrap();
        let before = rows(&db);
        let path = directory.path().join("fixture.sqlite3");
        let log_at_start = log_length(&path);
        let taken = Arc::new(Mutex::new(Vec::new()));
        let observer = {
            let shared = Arc::clone(&taken);
            let mut committed = false;
            move |statement: &'static str| {
                committed = committed || statement == "Commit";
                shared.lock().unwrap().push(Image {
                    log: log_length(&path),
                    directory: copy(&path),
                    statement,
                    committed,
                });
            }
        };
        db.instrument(Some(Box::new(observer)), Some(8), false, true)
            .unwrap();

        assert_eq!(migrate(&db, 1, FIXTURE), Ok(Some((1, 3))), "migrated");
        let after = rows(&db);
        drop(db);

        let images = Arc::into_inner(taken).unwrap().into_inner().unwrap();
        let statements: Vec<&str> = images.iter().map(|image| image.statement).collect();
        assert_eq!(
            statements,
            [
                "ForeignKeysOff",
                "BeginImmediate",
                "Script",
                "Script",
                "ForeignKeyCheck",
                "SetUserVersion",
                "Commit",
                "ForeignKeysOn",
            ],
            "an image after every statement"
        );
        // Otherwise every copy before the commit holds the file as it was, and nothing is tested.
        assert!(
            images
                .iter()
                .any(|image| !image.committed && image.log > log_at_start),
            "an image before the commit holds uncommitted pages in the log, of {log_at_start} \
             octets at the start"
        );
        for image in &images {
            let copied = Db::open_writer(&image.directory.path().join("fixture.sqlite3")).unwrap();
            let expected = if image.committed {
                (3, &after)
            } else {
                (1, &before)
            };
            assert_eq!(
                (user_version(&copied), &rows(&copied)),
                expected,
                "the copy after {}",
                image.statement
            );
            assert_eq!(
                checks(&copied),
                (0, vec!["ok".to_owned()]),
                "the checks of the copy after {}",
                image.statement
            );
        }
    }

    #[test]
    fn the_oldest_number_is_before_the_first_migration() {
        assert_eq!(oldest(FIXTURE), 1, "the fixture's list");
        assert_eq!(oldest(&[]), SCHEMA_NUMBER, "no migrations");
    }

    #[test]
    fn the_program_migrates_to_its_own_number() {
        let numbers: Vec<u32> = MIGRATIONS.iter().map(|migration| migration.to).collect();
        let consecutive: Vec<u32> =
            (oldest(MIGRATIONS).saturating_add(1)..=SCHEMA_NUMBER).collect();
        assert_eq!(
            numbers, consecutive,
            "one migration for each number up to the program's"
        );
    }
}
