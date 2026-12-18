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
        }
    }
}
