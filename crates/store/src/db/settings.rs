// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The settings of the database file and of each connection to it.

use std::time::Duration;

use rusqlite::Connection;
use rusqlite::config::DbConfig;
use rusqlite::limits::Limit;

use super::database_error;
use crate::bounds::{BUSY_TIMEOUT_MS, JOURNAL_SIZE_LIMIT, VALUE_LENGTH_MOST};
use crate::db::statement::Statement;
use crate::error::{DatabaseClass, StoreError};
use strum::VariantArray as _;

/// The settings stored in the file itself. SQLite applies the page size and the vacuum mode
/// only before the first table exists and ignores them afterwards, and the journal mode stays
/// with the file once set.
pub(super) fn set_file_settings(conn: &Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "page_size", 4096_i64)?;
    conn.pragma_update(None, "auto_vacuum", "INCREMENTAL")?;
    conn.pragma_update(None, "journal_mode", "WAL")
}

/// The settings of every connection, each written out even where it equals SQLite's default,
/// so that a new SQLite version cannot change them.
pub(super) fn set_connection_settings(conn: &Connection, cache: i64) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    conn.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS))?;
    conn.pragma_update(None, "cache_size", cache.saturating_neg())?;
    // The schema of a file is not trusted to call functions.
    conn.pragma_update(None, "trusted_schema", false)?;
    // SQL cannot write the schema's own tables or the file's pages directly.
    let _: bool = conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    // A misspelt column name is an error, not a string.
    let _: bool = conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, false)?;
    let _: bool = conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, false)?;
    let _: i32 = conn.set_limit(Limit::SQLITE_LIMIT_LENGTH, VALUE_LENGTH_MOST)?;
    // Every statement stays prepared once it has run, so that none is prepared twice.
    conn.set_prepared_statement_cache_capacity(Statement::VARIANTS.len());
    super::collation::register(conn)
}

/// The settings only the write connection needs.
pub(super) fn set_writer_settings(conn: &Connection) -> rusqlite::Result<()> {
    // A commit waits until the log is on the disk; the writer lowers it per batch.
    conn.pragma_update(None, "synchronous", "FULL")?;
    // SQLite then uses the strongest flush the platform has wherever it synchronises; where the
    // ordinary flush is already the strongest, both are ignored.
    conn.pragma_update(None, "fullfsync", true)?;
    conn.pragma_update(None, "checkpoint_fullfsync", true)?;
    conn.pragma_update(None, "wal_autocheckpoint", 1000_i64)?;
    conn.pragma_update(None, "journal_size_limit", JOURNAL_SIZE_LIMIT)
}

/// Reads back the two settings whose failure SQLite reports by an answer and not by an error.
pub(super) fn check_settings(conn: &Connection) -> Result<(), StoreError> {
    check_journal_mode(conn)?;
    check_foreign_keys(conn)
}

/// Reads back the journal mode, which stays what it was where the file system cannot share
/// memory between connections.
pub(super) fn check_journal_mode(conn: &Connection) -> Result<(), StoreError> {
    let journal_mode: String = conn
        .pragma_query_value(None, "journal_mode", |row| row.get(0_usize))
        .map_err(|error| database_error(&error))?;
    if journal_mode == "wal" {
        Ok(())
    } else {
        Err(StoreError::Database {
            class: DatabaseClass::Other,
            code: 0_i32,
        })
    }
}

/// Reads back the foreign keys setting, which stays off in a build without them.
pub(super) fn check_foreign_keys(conn: &Connection) -> Result<(), StoreError> {
    let foreign_keys: bool = conn
        .pragma_query_value(None, "foreign_keys", |row| row.get(0_usize))
        .map_err(|error| database_error(&error))?;
    if foreign_keys {
        Ok(())
    } else {
        Err(StoreError::Database {
            class: DatabaseClass::Other,
            code: 0_i32,
        })
    }
}
