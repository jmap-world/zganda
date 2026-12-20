// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The schema a new database is made from, and the numbers that mark a file as the store's.

/// The statements that make every table and index of a new database.
///
/// A new file stores this text, and opening a file compares the stored text with it, so a file
/// made from another layout is refused rather than read wrongly.
pub(crate) const SCHEMA: &str = include_str!("schema.sql");

/// The number of the layout `SCHEMA` makes, which a new file stores as its `user_version`.
pub(crate) const SCHEMA_NUMBER: u32 = 1;

/// The application id the store writes into every file it makes: the four ASCII letters
/// `zgnd`. A SQLite file with another id belongs to another program and is refused.
pub(crate) const APPLICATION_ID: i32 = 0x7A67_6E64;

/// Drops every index of `SCHEMA` that no key or constraint makes, so that a bulk load can write
/// rows without keeping them, and a measurement can tell what keeping them costs.
#[cfg(feature = "testing")]
pub(crate) const DROP_SECONDARY_INDEXES: &str = "DROP INDEX mailbox_by_parent;
DROP INDEX mailbox_by_display;
DROP INDEX message_by_thread;
DROP INDEX message_mailbox_by_message;";

/// Makes again the indexes `DROP_SECONDARY_INDEXES` drops, each in the words of `SCHEMA`, so
/// that the schema SQLite stores afterwards is the one a new database stores.
#[cfg(feature = "testing")]
pub(crate) const CREATE_SECONDARY_INDEXES: &str =
    "CREATE INDEX mailbox_by_parent ON mailbox (account, parent);
CREATE INDEX mailbox_by_display ON mailbox (account, sort_order, name COLLATE zganda_root);
CREATE INDEX message_by_thread ON message (account, thread);
CREATE INDEX message_mailbox_by_message ON message_mailbox (message, mailbox);";

/// What a table holds, which decides how the rest of the store treats its rows.
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TableKind {
    /// Data that exists only in this file: nothing on a server can restore it.
    LocalOnly,
    /// A copy of what a server holds, which a sync can fetch again.
    ServerHeld,
}

/// Every table the schema makes, with its kind. A test compares this list with the tables of a
/// new database, so a table cannot be added without choosing its kind.
#[cfg(test)]
pub(crate) const TABLES: &[(&str, TableKind)] = &[
    ("store_meta", TableKind::LocalOnly),
    ("id_account", TableKind::LocalOnly),
    ("id_mailbox", TableKind::LocalOnly),
    ("id_thread", TableKind::LocalOnly),
    ("id_message", TableKind::LocalOnly),
    ("id_identity", TableKind::LocalOnly),
    ("account", TableKind::LocalOnly),
    ("mailbox", TableKind::ServerHeld),
    ("thread", TableKind::ServerHeld),
    ("message", TableKind::ServerHeld),
    ("message_mailbox", TableKind::ServerHeld),
    ("keyword", TableKind::ServerHeld),
    ("message_keyword", TableKind::ServerHeld),
    ("identity", TableKind::ServerHeld),
    ("cursor", TableKind::ServerHeld),
    ("mailbox_count", TableKind::ServerHeld),
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::db::statement::Statement;
    use crate::migrate::MIGRATIONS;
    use crate::open::open_writer_connection;

    #[test]
    fn every_table_has_a_kind() {
        let temporary = tempfile::tempdir().unwrap();
        let (db, _opened) =
            open_writer_connection(&temporary.path().join("store"), MIGRATIONS).unwrap();
        let mut found = Vec::new();
        db.query_each(Statement::TableNames, &[], |row| {
            found.push(row.text(0)?.to_owned());
            Ok(())
        })
        .unwrap();
        let listed: Vec<&str> = TABLES.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            listed.iter().copied().collect::<BTreeSet<_>>().len(),
            listed.len(),
            "no table is listed twice"
        );
        assert_eq!(
            found.iter().map(String::as_str).collect::<BTreeSet<_>>(),
            listed.iter().copied().collect::<BTreeSet<_>>(),
            "the tables of a new database and the listed tables"
        );
    }
}
