// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Every statement the store runs, each with its SQL.
//!
//! The SQL comes from a `const fn`, which can return only text written into the program: it
//! cannot format text or read a value made at run time, so no statement can be built from a
//! value. Values are bound to a statement's parameters instead.

/// A statement the store runs. The set is closed: a statement the store needs is a new variant
/// here, and a test prepares every variant on a new database.
#[derive(Clone, Copy, PartialEq, Eq, Debug, strum::VariantArray, strum::IntoStaticStr)]
pub(crate) enum Statement {
    /// Begins the write transaction, taking the write lock at once, so that a transaction that
    /// has begun cannot fail later for want of the lock.
    BeginImmediate,
    /// Begins a read transaction, whose snapshot is taken at its first read.
    BeginRead,
    /// Commits the transaction.
    Commit,
    /// Rolls the transaction back.
    Rollback,
    /// A commit waits until the log is on the disk.
    SynchronousFull,
    /// A commit does not wait for the disk; a checkpoint still does.
    SynchronousNormal,
    /// Lets SQLite refresh the statistics its query planner reads, where they are out of date.
    Optimize,
    /// Copies the log into the database file and empties the log. It returns one row: whether
    /// it was blocked, the pages in the log, and the pages copied.
    CheckpointTruncate,
    /// Turns foreign keys off. SQLite ignores it inside a transaction.
    ForeignKeysOff,
    /// Turns foreign keys on. SQLite ignores it inside a transaction.
    ForeignKeysOn,
    /// One row for each foreign key that names no row: the table, its row, the table named and
    /// the key's number.
    ForeignKeyCheck,
    /// One row, `ok`, for a sound file; otherwise one row for each fault found.
    IntegrityCheck,
    /// The application id the file holds, 0 in a new file.
    ApplicationId,
    /// The schema number the file holds, 0 in a new file.
    UserVersion,
    /// The number of tables in the file.
    TableCount,
    /// The name of every table in the main database that is not SQLite's own.
    TableNames,
    /// Writes the one row of `store_meta` into a new file: the commit number 0, the collation's
    /// stamp and the schema text.
    InsertMeta,
    /// The schema text the file was made from.
    SchemaText,
    /// The stamp of the collation the file's indexes were built with.
    CollationStamp,
    /// Writes the stamp of the collation the indexes were just built with.
    WriteCollationStamp,
    /// Builds again every index that uses the display order of names.
    ReindexCollation,
    /// Deletes every mailbox identifier with no server reference that nothing uses: no mailbox
    /// row, no mailbox naming it as parent, no message filed in it.
    SweepMailboxes,
    /// Deletes every thread identifier with no server reference that nothing uses: no thread
    /// row and no message in the thread.
    SweepThreads,
    /// Deletes every message identifier with no server reference and no message row. Every
    /// other table that names a message needs its row.
    SweepMessages,
    /// Deletes every identity identifier with no server reference and no identity row.
    SweepIdentities,
    /// Deletes every account identifier with no account row that no other identifier and no
    /// cursor names. Account identifiers have no server reference.
    SweepAccounts,
}

impl Statement {
    /// The statement's SQL.
    pub(crate) const fn sql(self) -> &'static str {
        match self {
            Self::BeginImmediate => "BEGIN IMMEDIATE",
            Self::BeginRead => "BEGIN DEFERRED",
            Self::Commit => "COMMIT",
            Self::Rollback => "ROLLBACK",
            Self::SynchronousFull => "PRAGMA synchronous = FULL",
            Self::SynchronousNormal => "PRAGMA synchronous = NORMAL",
            Self::Optimize => "PRAGMA optimize",
            Self::CheckpointTruncate => "PRAGMA wal_checkpoint(TRUNCATE)",
            Self::ForeignKeysOff => "PRAGMA foreign_keys = OFF",
            Self::ForeignKeysOn => "PRAGMA foreign_keys = ON",
            Self::ForeignKeyCheck => "PRAGMA foreign_key_check",
            Self::IntegrityCheck => "PRAGMA integrity_check",
            Self::ApplicationId => "PRAGMA application_id",
            Self::UserVersion => "PRAGMA user_version",
            Self::TableCount => "SELECT count(*) FROM sqlite_schema WHERE type = 'table'",
            Self::TableNames => {
                "SELECT name FROM pragma_table_list
                 WHERE schema = 'main' AND type = 'table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'"
            }
            Self::InsertMeta => {
                "INSERT INTO store_meta (id, seq, collation_stamp, schema_text) VALUES (1, 0, ?1, ?2)"
            }
            Self::SchemaText => "SELECT schema_text FROM store_meta WHERE id = 1",
            Self::CollationStamp => "SELECT collation_stamp FROM store_meta WHERE id = 1",
            Self::WriteCollationStamp => "UPDATE store_meta SET collation_stamp = ?1 WHERE id = 1",
            Self::ReindexCollation => "REINDEX zganda_root",
            Self::SweepMailboxes => {
                "DELETE FROM id_mailbox WHERE server_ref IS NULL
                 AND NOT EXISTS (SELECT 1 FROM mailbox WHERE mailbox.id = id_mailbox.id)
                 AND NOT EXISTS (
                     SELECT 1 FROM mailbox
                     WHERE mailbox.account = id_mailbox.account AND mailbox.parent = id_mailbox.id
                 )
                 AND NOT EXISTS (
                     SELECT 1 FROM message_mailbox WHERE message_mailbox.mailbox = id_mailbox.id
                 )"
            }
            Self::SweepThreads => {
                "DELETE FROM id_thread WHERE server_ref IS NULL
                 AND NOT EXISTS (SELECT 1 FROM thread WHERE thread.id = id_thread.id)
                 AND NOT EXISTS (
                     SELECT 1 FROM message
                     WHERE message.account = id_thread.account AND message.thread = id_thread.id
                 )"
            }
            Self::SweepMessages => {
                "DELETE FROM id_message WHERE server_ref IS NULL
                 AND NOT EXISTS (SELECT 1 FROM message WHERE message.id = id_message.id)"
            }
            Self::SweepIdentities => {
                "DELETE FROM id_identity WHERE server_ref IS NULL
                 AND NOT EXISTS (SELECT 1 FROM identity WHERE identity.id = id_identity.id)"
            }
            Self::SweepAccounts => {
                "DELETE FROM id_account
                 WHERE NOT EXISTS (SELECT 1 FROM account WHERE account.id = id_account.id)
                 AND NOT EXISTS (SELECT 1 FROM id_mailbox WHERE id_mailbox.account = id_account.id)
                 AND NOT EXISTS (SELECT 1 FROM id_thread WHERE id_thread.account = id_account.id)
                 AND NOT EXISTS (SELECT 1 FROM id_message WHERE id_message.account = id_account.id)
                 AND NOT EXISTS (
                     SELECT 1 FROM id_identity WHERE id_identity.account = id_account.id
                 )
                 AND NOT EXISTS (SELECT 1 FROM cursor WHERE cursor.account = id_account.id)"
            }
        }
    }
}
