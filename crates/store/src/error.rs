// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Why the store could not do what was asked.

use core::fmt;
use std::io;

use zganda_domain::kind::Kind;

/// Why the store could not do what was asked.
///
/// No variant holds text that SQLite or the file system wrote, which can quote a schema name, a
/// stored value or a path.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// The file is a database that some other program made: its application id is not ours. The
    /// file is left as it was.
    #[error("the file is a database of another program")]
    NotOurs,
    /// The file was written by a newer program, whose schema this program cannot read. The file
    /// is left as it was.
    #[error("the schema number {found} is newer than {known}, the newest this program knows")]
    TooNew {
        /// The schema number the file holds.
        found: u32,
        /// The newest schema number this program knows.
        known: u32,
    },
    /// The file was written by a program so old that this program cannot migrate it. The file
    /// is left as it was.
    #[error("the schema number {found} is older than {oldest}, the oldest this program migrates")]
    TooOld {
        /// The schema number the file holds.
        found: u32,
        /// The oldest schema number this program can migrate from.
        oldest: u32,
    },
    /// The file's schema number is this program's, but the schema text it was created from is
    /// not. The file is left as it was.
    #[error("the file was created from another schema than this program uses")]
    OtherLayout,
    /// The writer refused a batch and committed none of it.
    #[error("the batch was refused{}: {reason}", Position(*.index))]
    BatchRefused {
        /// The position in the batch of the operation refused, where one operation is the
        /// cause; none where the check runs on the whole batch at commit.
        index: Option<u16>,
        /// Why the batch was refused.
        reason: Refusal,
    },
    /// A stored row does not make a valid value of its entity: the file was changed by
    /// something other than this program, or damaged.
    #[error("the stored {kind} {id} is not a valid value")]
    Unreadable {
        /// The kind of entity the row holds.
        kind: Kind,
        /// The entity's identifier.
        id: u64,
    },
    /// Another store has the directory open, in this process or in another. Nothing in the
    /// directory was changed.
    #[error("another store has the directory open")]
    AlreadyOpen,
    /// Every read connection the store opens is taken, so none is left for the views.
    #[error("every reader of the store is taken")]
    NoReader,
    /// The store was closed, or its writer thread has ended.
    #[error("the store is closed")]
    Closed,
    /// SQLite or the file system failed.
    ///
    /// A failure of the file system before SQLite opens the file has class `Permission` when
    /// the operating system denied access, `Io` otherwise, and code 0.
    #[error("the database failed with result code {code}")]
    Database {
        /// What kind of failure the result code names.
        class: DatabaseClass,
        /// SQLite's extended result code, or 0 when the failure did not come from SQLite.
        code: i32,
    },
}

impl StoreError {
    /// The error of a file-system call made before SQLite opens the file. The operating
    /// system's message is dropped, since it can hold the path.
    pub(crate) fn of_io(error: &io::Error) -> Self {
        let class = if error.kind() == io::ErrorKind::PermissionDenied {
            DatabaseClass::Permission
        } else {
            DatabaseClass::Io
        };
        Self::Database { class, code: 0_i32 }
    }
}

/// Why the writer refused a batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// An operation names an identifier the store never assigned, or one that was destroyed.
    NeverAssigned,
    /// An operation names an identifier that belongs to another account than the entity's.
    OtherAccount,
    /// At commit, an entity names an identifier that is not assigned.
    NamesUnassigned,
    /// An identifier to be destroyed is still named by an entity.
    StillNamed,
    /// The parents of a mailbox would form a cycle.
    ParentCycle,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::NeverAssigned => "an identifier was never assigned",
            Self::OtherAccount => "an identifier belongs to another account",
            Self::NamesUnassigned => "an entity names an identifier that is not assigned",
            Self::StillNamed => "an identifier is still named",
            Self::ParentCycle => "the parents of a mailbox form a cycle",
        })
    }
}

/// The position of the refused operation in a batch's message, where there is one.
struct Position(Option<u16>);

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .map_or(Ok(()), |index| write!(f, " at operation {index}"))
    }
}

/// The kind of failure a SQLite result code names, as far as a caller acts on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseClass {
    /// Another connection holds a lock the call needed.
    Busy,
    /// The disk or the database is full.
    Full,
    /// The operating system failed to open, read or write the file.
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
            // SQLITE_IOERR, SQLITE_CANTOPEN. SQLite reports a directory it may not write, or a
            // path that names a directory, as CANTOPEN.
            10 | 14 => Self::Io,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_primary_code_has_its_class() {
        let cases = [
            (5_i32, DatabaseClass::Busy),
            (6_i32, DatabaseClass::Busy),
            (13_i32, DatabaseClass::Full),
            (10_i32, DatabaseClass::Io),
            (14_i32, DatabaseClass::Io),
            (11_i32, DatabaseClass::Corrupt),
            (26_i32, DatabaseClass::NotADatabase),
            (3_i32, DatabaseClass::Permission),
            (8_i32, DatabaseClass::Permission),
            (23_i32, DatabaseClass::Permission),
            (19_i32, DatabaseClass::Constraint),
            (1_i32, DatabaseClass::Other),
        ];
        for (code, class) in cases {
            assert_eq!(DatabaseClass::of(code), class, "primary code {code}");
        }
    }

    #[test]
    fn a_file_system_failure_is_permission_or_io() {
        let denied = io::Error::from(io::ErrorKind::PermissionDenied);
        let missing = io::Error::from(io::ErrorKind::NotFound);
        assert_eq!(
            StoreError::of_io(&denied),
            StoreError::Database {
                class: DatabaseClass::Permission,
                code: 0_i32
            },
            "access denied"
        );
        assert_eq!(
            StoreError::of_io(&missing),
            StoreError::Database {
                class: DatabaseClass::Io,
                code: 0_i32
            },
            "any other failure"
        );
    }

    /// One value of each variant, with every reason and class, and the digits its fields
    /// supply. The `match` makes a new variant fail to build here until it has a sample.
    fn samples() -> Vec<(StoreError, &'static str)> {
        let refusals = [
            Refusal::NeverAssigned,
            Refusal::OtherAccount,
            Refusal::NamesUnassigned,
            Refusal::StillNamed,
            Refusal::ParentCycle,
        ];
        let classes = [
            DatabaseClass::Busy,
            DatabaseClass::Full,
            DatabaseClass::Io,
            DatabaseClass::Corrupt,
            DatabaseClass::NotADatabase,
            DatabaseClass::Permission,
            DatabaseClass::Constraint,
            DatabaseClass::Other,
        ];
        let kinds = [
            Kind::Account,
            Kind::Mailbox,
            Kind::Message,
            Kind::Thread,
            Kind::Identity,
        ];
        let mut samples = vec![
            (StoreError::NotOurs, ""),
            (
                StoreError::TooNew {
                    found: 7_u32,
                    known: 2_u32,
                },
                "72",
            ),
            (
                StoreError::TooOld {
                    found: 1_u32,
                    oldest: 3_u32,
                },
                "13",
            ),
            (StoreError::OtherLayout, ""),
            (StoreError::AlreadyOpen, ""),
            (StoreError::NoReader, ""),
            (StoreError::Closed, ""),
        ];
        for reason in refusals {
            samples.push((
                StoreError::BatchRefused {
                    index: Some(905_u16),
                    reason,
                },
                "905",
            ));
            samples.push((
                StoreError::BatchRefused {
                    index: None,
                    reason,
                },
                "",
            ));
        }
        for kind in kinds {
            samples.push((StoreError::Unreadable { kind, id: 48_u64 }, "48"));
        }
        for class in classes {
            samples.push((
                StoreError::Database {
                    class,
                    code: 1555_i32,
                },
                "15",
            ));
        }
        for (sample, _) in &samples {
            match *sample {
                StoreError::NotOurs
                | StoreError::TooNew { found: _, known: _ }
                | StoreError::TooOld {
                    found: _,
                    oldest: _,
                }
                | StoreError::OtherLayout
                | StoreError::BatchRefused {
                    index: _,
                    reason: _,
                }
                | StoreError::Unreadable { kind: _, id: _ }
                | StoreError::AlreadyOpen
                | StoreError::NoReader
                | StoreError::Closed
                | StoreError::Database { class: _, code: _ } => {}
            }
        }
        samples
    }

    #[test]
    fn a_message_quotes_nothing_and_shows_only_its_numbers() {
        for (error, digits) in samples() {
            let text = error.to_string();
            assert!(!text.is_empty(), "{error:?} has a message");
            for character in text.chars() {
                assert!(
                    !matches!(
                        character,
                        '"' | '\'' | '`' | '\u{2018}' | '\u{2019}' | '\u{201C}' | '\u{201D}'
                    ),
                    "{error:?} quotes: {text}"
                );
                assert!(
                    !character.is_ascii_digit() || digits.contains(character),
                    "{error:?} shows a number that is not a field: {text}"
                );
            }
        }
    }
}
