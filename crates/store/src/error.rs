// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Why the store could not do what was asked.

/// Why the store could not do what was asked.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// SQLite refused or failed. No variant holds SQLite's message text, which can quote a
    /// schema name or a stored value.
    #[error("SQLite failed with result code {code}")]
    Database {
        /// What kind of failure the result code names.
        class: DatabaseClass,
        /// SQLite's extended result code, or 0 when the failure did not come from SQLite.
        code: i32,
    },
}

/// The kind of failure a SQLite result code names, as far as a caller acts on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseClass {
    /// Another connection holds a lock the call needed.
    Busy,
    /// The disk or the database is full.
    Full,
    /// The operating system failed to read or write the file.
    Io,
    /// The file is damaged.
    Corrupt,
    /// The file is not a SQLite database.
    NotADatabase,
    /// The file or its directory may not be read or written.
    Permission,
    /// A constraint of the schema refused a change.
    Constraint,
    /// Any other failure.
    Other,
}

impl DatabaseClass {
    /// The class of SQLite's primary result code: the low eight bits of an extended code.
    pub(crate) const fn of(primary_code: i32) -> Self {
        match primary_code {
            // SQLITE_BUSY, SQLITE_LOCKED.
            5 | 6 => Self::Busy,
            // SQLITE_FULL.
            13 => Self::Full,
            // SQLITE_IOERR.
            10 => Self::Io,
            // SQLITE_CORRUPT.
            11 => Self::Corrupt,
            // SQLITE_NOTADB.
            26 => Self::NotADatabase,
            // SQLITE_PERM, SQLITE_READONLY, SQLITE_AUTH.
            3 | 8 | 23 => Self::Permission,
            // SQLITE_CONSTRAINT.
            19 => Self::Constraint,
            _ => Self::Other,
        }
    }
}
