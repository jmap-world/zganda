// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the store reports, as the codes the core knows. The detail a code has no room for, such as
//! SQLite's result code, is dropped.

use zganda_app::{RequestFailure, ViewFailure};
use zganda_store::{OpenError, StoreError, ViewFault};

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

#[cfg(test)]
mod tests {
    use zganda_domain::kind::Kind;
    use zganda_store::{DatabaseClass, Refusal};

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
}
