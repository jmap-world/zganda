// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The display order of names, registered with SQLite.

use rusqlite::Connection;

use crate::collation::{COLLATION_NAME, compare};

/// Registers the display order of names under the name the schema gives it. SQLite refuses a
/// statement that writes to an index in a collation it does not know, so every connection
/// registers it before its first statement.
///
/// `rusqlite` turns a panic inside the comparison into "less than", which would put an index
/// out of order without an error; `compare` cannot panic.
pub(super) fn register(conn: &Connection) -> rusqlite::Result<()> {
    conn.create_collation(COLLATION_NAME, compare)
}
