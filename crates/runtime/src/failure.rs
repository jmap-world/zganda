// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the store and the start of the runtime report, as the codes the core knows. The detail a
//! code has no room for, which is SQLite's result code and its class, is for the log alone.

use zganda_app::{RequestFailure, StartFailure, ViewFailure};
use zganda_store::{DatabaseClass, OpenError, StoreError, ViewFault};

use crate::error::StartError;

/// The code of a runtime that did not start.
#[must_use]
pub const fn start_failure(error: &StartError) -> StartFailure {
    match error {
        StartError::NoDataDirectory => StartFailure::NoDataDirectory,
        StartError::Thread => StartFailure::Thread,
        StartError::Store(StoreError::AlreadyOpen) => StartFailure::AlreadyRunning,
        StartError::Store(StoreError::TooNew { found: _, known: _ }) => StartFailure::TooNew,
        StartError::Store(
            StoreError::NotOurs
            | StoreError::OtherLayout
            | StoreError::TooOld {
                found: _,
                oldest: _,
            },
        ) => StartFailure::NotUsable,
        StartError::Store(
            StoreError::BatchRefused {
                index: _,
                reason: _,
            }
            | StoreError::Unreadable { kind: _, id: _ }
            | StoreError::NoReader
            | StoreError::Closed
            | StoreError::Database { class: _, code: _ },
        ) => StartFailure::Data,
    }
}

/// The class and SQLite's result code of the fault of the database that kept a runtime from starting.
#[must_use]
pub const fn start_database(error: &StartError) -> Option<(DatabaseClass, i32)> {
    match error {
        StartError::Store(fault) => store_database(fault),
        StartError::NoDataDirectory | StartError::Thread => None,
    }
}

/// The number of the schema found and that of the newest one known, when a newer version of the
/// program wrote the data.
#[must_use]
pub const fn start_versions(error: &StartError) -> Option<(u32, u32)> {
    match *error {
        StartError::Store(StoreError::TooNew { found, known }) => Some((found, known)),
        StartError::NoDataDirectory
        | StartError::Thread
        | StartError::Store(
            StoreError::NotOurs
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
            | StoreError::Database { class: _, code: _ },
        ) => None,
    }
}

/// The code of the fault that ended a view.
pub(crate) const fn view_failure(fault: ViewFault) -> ViewFailure {
    match fault {
        ViewFault::TooManyRows { most: _ } => ViewFailure::TooManyRows,
        ViewFault::TooManyHeld { most: _ } => ViewFailure::TooManyHeld,
        ViewFault::Database { class: _, code: _ } | ViewFault::Store => ViewFailure::Store,
    }
}

/// The code of a view that was not opened.
///
/// # Panics
///
/// When the identifier was taken, which is a bug of the core.
pub(crate) fn open_failure(error: OpenError) -> ViewFailure {
    match error {
        OpenError::TooManyViews => ViewFailure::TooManyViews,
        OpenError::Closed => ViewFailure::Closed,
        OpenError::AlreadyOpen => unreachable!("the core uses no view identifier twice"),
    }
}

/// The code of a read that answers a request.
pub(crate) const fn request_failure(error: &StoreError) -> RequestFailure {
    match error {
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
        | StoreError::Database { class: _, code: _ } => RequestFailure::Store,
    }
}

/// The class and SQLite's result code of a fault of the database that ended a view.
pub(crate) const fn view_database(fault: ViewFault) -> Option<(DatabaseClass, i32)> {
    match fault {
        ViewFault::Database { class, code } => Some((class, code)),
        ViewFault::TooManyRows { most: _ }
        | ViewFault::TooManyHeld { most: _ }
        | ViewFault::Store => None,
    }
}

/// The class and SQLite's result code of a fault of the database that failed a read.
pub(crate) const fn store_database(error: &StoreError) -> Option<(DatabaseClass, i32)> {
    match *error {
        StoreError::Database { class, code } => Some((class, code)),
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
        | StoreError::Closed => None,
    }
}

#[cfg(test)]
mod tests {
    use zganda_domain::kind::Kind;
    use zganda_store::Refusal;

    use super::*;

    #[test]
    fn each_fault_of_a_view_has_its_code() {
        let table = [
            (
                ViewFault::TooManyRows { most: 10_000 },
                ViewFailure::TooManyRows,
            ),
            (ViewFault::TooManyHeld { most: 1 }, ViewFailure::TooManyHeld),
            (
                ViewFault::Database {
                    class: DatabaseClass::Corrupt,
                    code: 11_i32,
                },
                ViewFailure::Store,
            ),
            (
                ViewFault::Database {
                    class: DatabaseClass::Full,
                    code: 13_i32,
                },
                ViewFailure::Store,
            ),
            (ViewFault::Store, ViewFailure::Store),
        ];
        for (fault, code) in table {
            assert_eq!(view_failure(fault), code, "{fault:?}");
        }
    }

    #[test]
    fn each_refused_opening_has_its_code() {
        let table = [
            (OpenError::TooManyViews, ViewFailure::TooManyViews),
            (OpenError::Closed, ViewFailure::Closed),
        ];
        for (error, code) in table {
            assert_eq!(open_failure(error), code, "{error:?}");
        }
    }

    #[test]
    #[should_panic(expected = "no view identifier twice")]
    fn an_identifier_already_open_stops_the_program() {
        let _: ViewFailure = open_failure(OpenError::AlreadyOpen);
    }

    #[test]
    fn each_start_error_has_its_code() {
        // Each row is a variant's pattern, a value of it and its code. The `match` over the rows
        // builds only while every variant has one.
        macro_rules! rows {
            ($($variant:pat => $error:expr, $code:expr;)+) => {{
                let rows = [$((
                    {
                        let error: StartError = $error;
                        assert!(matches!(error, $variant), "{error:?} is not its row's variant");
                        error
                    },
                    $code,
                )),+];
                for (error, _) in &rows {
                    match error {
                        $($variant => {})+
                    }
                }
                rows
            }};
        }
        let table = rows! {
            StartError::NoDataDirectory =>
                StartError::NoDataDirectory, StartFailure::NoDataDirectory;
            StartError::Thread => StartError::Thread, StartFailure::Thread;
            StartError::Store(StoreError::NotOurs) =>
                StoreError::NotOurs.into(), StartFailure::NotUsable;
            StartError::Store(StoreError::TooNew { found: _, known: _ }) =>
                StoreError::TooNew { found: 2, known: 1 }.into(), StartFailure::TooNew;
            StartError::Store(StoreError::TooOld { found: _, oldest: _ }) =>
                StoreError::TooOld { found: 1, oldest: 2 }.into(), StartFailure::NotUsable;
            StartError::Store(StoreError::OtherLayout) =>
                StoreError::OtherLayout.into(), StartFailure::NotUsable;
            StartError::Store(StoreError::BatchRefused { index: _, reason: _ }) =>
                StoreError::BatchRefused { index: Some(3), reason: Refusal::NeverAssigned }.into(),
                StartFailure::Data;
            StartError::Store(StoreError::Unreadable { kind: _, id: _ }) =>
                StoreError::Unreadable { kind: Kind::Mailbox, id: 7 }.into(), StartFailure::Data;
            StartError::Store(StoreError::AlreadyOpen) =>
                StoreError::AlreadyOpen.into(), StartFailure::AlreadyRunning;
            StartError::Store(StoreError::NoReader) =>
                StoreError::NoReader.into(), StartFailure::Data;
            StartError::Store(StoreError::Closed) =>
                StoreError::Closed.into(), StartFailure::Data;
            StartError::Store(StoreError::Database { class: _, code: _ }) =>
                StoreError::Database { class: DatabaseClass::Corrupt, code: 11_i32 }.into(),
                StartFailure::Data;
        };
        for (error, code) in table {
            assert_eq!(start_failure(&error), code, "{error:?}");
        }
    }

    #[test]
    fn each_store_error_has_the_one_code_of_a_request() {
        let errors = [
            StoreError::NotOurs,
            StoreError::TooNew { found: 2, known: 1 },
            StoreError::TooOld {
                found: 1,
                oldest: 2,
            },
            StoreError::OtherLayout,
            StoreError::BatchRefused {
                index: Some(3),
                reason: Refusal::NeverAssigned,
            },
            StoreError::Unreadable {
                kind: Kind::Mailbox,
                id: 7,
            },
            StoreError::AlreadyOpen,
            StoreError::NoReader,
            StoreError::Closed,
            StoreError::Database {
                class: DatabaseClass::Busy,
                code: 5_i32,
            },
            StoreError::Database {
                class: DatabaseClass::Io,
                code: 0_i32,
            },
        ];
        for error in errors {
            assert_eq!(request_failure(&error), RequestFailure::Store, "{error:?}");
        }
    }

    #[test]
    fn only_a_fault_of_the_database_has_a_class_and_a_result_code() {
        let class = DatabaseClass::Full;
        let code = 13_i32;
        assert_eq!(
            view_database(ViewFault::Database { class, code }),
            Some((class, code))
        );
        assert_eq!(
            store_database(&StoreError::Database { class, code }),
            Some((class, code))
        );
        assert_eq!(view_database(ViewFault::Store), None);
        assert_eq!(store_database(&StoreError::Closed), None);
    }

    #[test]
    fn a_start_error_gives_the_detail_its_code_has_no_room_for() {
        let class = DatabaseClass::NotADatabase;
        let code = 26_i32;
        let database = StartError::from(StoreError::Database { class, code });
        assert_eq!(start_database(&database), Some((class, code)));
        assert_eq!(start_versions(&database), None);

        let newer = StartError::from(StoreError::TooNew { found: 9, known: 3 });
        assert_eq!(start_versions(&newer), Some((9, 3)));
        assert_eq!(start_database(&newer), None);

        for other in [
            StartError::NoDataDirectory,
            StartError::Thread,
            StoreError::AlreadyOpen.into(),
            StoreError::TooOld {
                found: 1,
                oldest: 2,
            }
            .into(),
        ] {
            assert_eq!(start_database(&other), None, "{other:?}");
            assert_eq!(start_versions(&other), None, "{other:?}");
        }
    }
}
