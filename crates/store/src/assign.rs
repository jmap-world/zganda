// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Assigning local identifiers: one for each server reference in an account and kind, and a new
//! one for each account made on this machine. No number is given twice.

use core::num::NonZeroU64;

use zganda_domain::server_ref::ServerRef;

use crate::batch::BatchError;
use crate::bounds::ASSIGN_MOST;
use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::{DatabaseClass, Refusal, StoreError};
use crate::kinds::{SyncedKind, reference_statements};

/// The server references of one kind to assign identifiers to in one call: at most
/// [`ASSIGN_MOST`]. A reference may appear more than once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignList<K>(Vec<ServerRef<K>>);

impl<K> AssignList<K> {
    /// The list of `references`, in their order.
    ///
    /// # Errors
    ///
    /// [`BatchError::TooManyReferences`] when there are more than [`ASSIGN_MOST`].
    pub fn new(references: Vec<ServerRef<K>>) -> Result<Self, BatchError> {
        if references.len() > ASSIGN_MOST {
            return Err(BatchError::TooManyReferences);
        }
        Ok(Self(references))
    }

    /// The octets of each reference, in order, to send to the writer.
    pub(crate) fn octets(&self) -> References {
        References(
            self.0
                .iter()
                .map(|reference| Box::from(reference.as_bytes()))
                .collect(),
        )
    }
}

/// The octets of the server references of one call, in order: at most [`ASSIGN_MOST`], each a
/// valid server reference, since only an [`AssignList`] makes them.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct References(Vec<Box<[u8]>>);

/// Shows the count and the octet total, never the octets: a server reference is opaque server
/// data that stays out of logs.
impl core::fmt::Debug for References {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("References")
            .field("count", &self.0.len())
            .field(
                "octets",
                &self
                    .0
                    .iter()
                    .map(|reference| reference.len())
                    .sum::<usize>(),
            )
            .finish()
    }
}

impl References {
    /// The number of references.
    #[cfg(test)]
    pub(crate) const fn len(&self) -> usize {
        self.0.len()
    }
}

/// Returns the identifier of each of `references` of `kind` in `account`, in their order,
/// assigning a new one to each reference not seen before, in one transaction. A reference given
/// twice is assigned once, and both places answer with its identifier.
///
/// The transaction is not forced to the disk: an identifier lost with a crash is assigned again
/// by the next call, and nothing that used it was committed after it.
pub(crate) fn assign(
    db: &Db,
    kind: SyncedKind,
    account: u64,
    references: &References,
) -> Result<Vec<NonZeroU64>, StoreError> {
    let statements = reference_statements(kind);
    // SQLite holds no larger number, so no account of such a number was ever assigned.
    let Ok(stored) = i64::try_from(account) else {
        return Err(names_unassigned());
    };
    unforced(db, || {
        let known = db.query_row(
            Statement::AccountAssigned,
            &[Value::Integer(stored)],
            |_| Ok(()),
        )?;
        if known.is_none() {
            return Err(names_unassigned());
        }
        references
            .0
            .iter()
            .map(|reference| {
                let values = [Value::Integer(stored), Value::Blob(reference)];
                let found = db.query_row(statements.find, &values, |row| row.integer(0))?;
                let raw = match found {
                    Some(raw) => raw,
                    None => db
                        .query_row(statements.insert, &values, |row| row.integer(0))?
                        .ok_or_else(corrupt)?,
                };
                identifier(raw)
            })
            .collect()
    })
}

/// Assigns the identifier of a new account made on this machine, in one transaction that is not
/// forced to the disk: the account's own batch, which writes its row, is.
pub(crate) fn assign_account(db: &Db) -> Result<NonZeroU64, StoreError> {
    unforced(db, || {
        let raw = db
            .query_row(Statement::InsertAccountId, &[], |row| row.integer(0))?
            .ok_or_else(corrupt)?;
        identifier(raw)
    })
}

/// Runs `write` in a write transaction that a commit does not wait for the disk to keep.
fn unforced<T>(db: &Db, write: impl FnOnce() -> Result<T, StoreError>) -> Result<T, StoreError> {
    let unflushed_by_test = cfg_select! {
        any(test, feature = "testing") => db.skips_flush(),
        _ => false,
    };
    // A test store that never flushes keeps the level it was given when it was opened.
    if !unflushed_by_test {
        let _: usize = db.execute(Statement::SynchronousNormal, &[])?;
    }
    db.write_transaction(write)
}

/// The identifier SQLite returned. The schema holds only positive identifiers, so any other
/// number means the file was changed by something other than the store.
fn identifier(raw: i64) -> Result<NonZeroU64, StoreError> {
    u64::try_from(raw)
        .ok()
        .and_then(NonZeroU64::new)
        .ok_or_else(corrupt)
}

/// The refusal of an account that was never assigned.
const fn names_unassigned() -> StoreError {
    StoreError::BatchRefused {
        index: None,
        reason: Refusal::NamesUnassigned,
    }
}

/// The error of a statement that must return a row and returned none, or a value the schema
/// does not allow: the file was changed by something other than the store.
const fn corrupt() -> StoreError {
    StoreError::Database {
        class: DatabaseClass::Corrupt,
        code: 0_i32,
    }
}

#[cfg(test)]
mod tests {
    use zganda_domain::entity::Mailbox;

    use super::*;
    use crate::row::fixture::database;

    fn references(names: &[&[u8]]) -> References {
        AssignList::<Mailbox>::new(
            names
                .iter()
                .map(|name| ServerRef::from_bytes(name).unwrap())
                .collect(),
        )
        .unwrap()
        .octets()
    }

    #[test]
    fn debug_output_holds_no_reference_byte() {
        let shown = format!("{:?}", references(&[b"qzxwv", b"jkjkj"]));
        assert_eq!(shown, "References { count: 2, octets: 10 }");
    }

    #[test]
    fn a_reference_is_found_before_it_is_inserted() {
        let (_directory, db) = database();
        let first = assign(
            &db,
            SyncedKind::Mailbox,
            1,
            &references(&[b"a", b"b", b"a"]),
        )
        .unwrap();
        assert_eq!(first.first(), first.get(2), "the repeated reference");
        let second = assign(&db, SyncedKind::Mailbox, 1, &references(&[b"b"])).unwrap();
        assert_eq!(second.first(), first.get(1), "found again");
        assert_eq!(
            db.test_integers("SELECT count(*) FROM id_mailbox WHERE server_ref IS NOT NULL"),
            Ok(vec![2]),
            "one row for each reference"
        );
    }

    #[test]
    fn an_assignment_is_not_forced() {
        let (_directory, db) = database();
        let _: usize = db.execute(Statement::SynchronousFull, &[]).unwrap();
        let _: NonZeroU64 = assign_account(&db).unwrap();
        assert_eq!(
            db.test_integers("PRAGMA synchronous"),
            Ok(vec![1]),
            "NORMAL, not FULL"
        );
    }

    #[test]
    fn an_identifier_outside_the_schema_is_corrupt() {
        assert_eq!(identifier(0), Err(corrupt()), "zero");
        assert_eq!(identifier(-1), Err(corrupt()), "negative");
        assert_eq!(identifier(7).map(NonZeroU64::get), Ok(7), "positive");
    }
}
