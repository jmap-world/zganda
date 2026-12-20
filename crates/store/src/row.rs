// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Each entity to the columns of its rows, and back.
//!
//! Writing an entity first inserts its row, which does nothing when a row of its identifier is
//! there, then updates that row only where a column differs, so that the number of rows each
//! statement changed tells a new entity, a changed one and one written again unchanged apart.
//! Reading builds the entity again through the domain's constructors: a row they refuse is
//! reported as unreadable, never as a panic.

pub(crate) mod account;
pub(crate) mod code;
pub(crate) mod count;
pub(crate) mod cursor;
pub(crate) mod identity;
pub(crate) mod json;
pub(crate) mod mailbox;
pub(crate) mod message;
pub(crate) mod thread;
pub(crate) mod view;

#[cfg(test)]
pub(crate) mod fixture;

use std::collections::BTreeMap;

use zganda_domain::id::Id;
use zganda_domain::kind::Entity;

use crate::db::statement::Statement;
use crate::db::{Db, Row, Value};
use crate::error::{Refusal, StoreError};

/// What writing an entity did to its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wrote {
    /// There was no row of the entity's identifier, and one was written.
    Created,
    /// The row held another value, and was rewritten.
    Updated,
    /// The row held the same value, and nothing was written.
    Unchanged,
}

/// Runs an entity's insert, then its update when the insert found a row there already.
fn insert_or_update(
    db: &Db,
    insert: Statement,
    update: Statement,
    values: &[Value<'_>],
) -> Result<Wrote, StoreError> {
    if db.execute(insert, values)? > 0 {
        return Ok(Wrote::Created);
    }
    Ok(if db.execute(update, values)? > 0 {
        Wrote::Updated
    } else {
        Wrote::Unchanged
    })
}

/// The refusal of an identifier that SQLite cannot hold, which the store therefore never
/// assigned.
const fn never_assigned() -> StoreError {
    StoreError::BatchRefused {
        index: None,
        reason: Refusal::NeverAssigned,
    }
}

/// The error of a row of `id` that the domain refuses.
const fn unreadable<E: Entity>(id: Id<E>) -> StoreError {
    StoreError::Unreadable {
        kind: E::KIND,
        id: id.get().get(),
    }
}

/// The value read from a row, or the row's error when the domain refused it.
fn readable<E: Entity, T>(id: Id<E>, value: Option<T>) -> Result<T, StoreError> {
    value.ok_or_else(|| unreadable(id))
}

/// The entity of each of `ids`, in their order: none for one with no row, and an error for one
/// whose rows are not a valid entity, so that one bad row fails alone.
///
/// `statement` takes the identifiers as one JSON array and returns each row found with its
/// identifier in column `id_column`. `fields` reads a row; `finish` completes what it read,
/// once per row, after the statement has run, so that it may run statements of its own.
///
/// # Errors
///
/// `Database` when the statement fails as a whole.
pub(crate) fn read_many<E: Entity + Clone, T>(
    db: &Db,
    statement: Statement,
    id_column: usize,
    ids: &[Id<E>],
    mut fields: impl FnMut(Id<E>, &Row<'_>) -> Result<T, StoreError>,
    mut finish: impl FnMut(Id<E>, T) -> Result<E, StoreError>,
) -> Result<Vec<Result<Option<E>, StoreError>>, StoreError> {
    // An identifier SQLite cannot hold has no row, so it is not asked for.
    let asked: BTreeMap<i64, Id<E>> = ids
        .iter()
        .filter_map(|&id| code::id_column(id).map(|column| (column, id)))
        .collect();
    let numbers: Vec<String> = asked.keys().map(i64::to_string).collect();
    let list = format!("[{}]", numbers.join(","));
    let mut read: Vec<(Id<E>, Result<T, StoreError>)> = Vec::with_capacity(asked.len());
    db.query_each(statement, &[Value::Text(&list)], |row| {
        // The statement returns only rows of the identifiers it was given.
        if let Some(&id) = asked.get(&row.integer(id_column)?) {
            read.push((id, fields(id, row)));
        }
        Ok(())
    })?;
    let found: BTreeMap<Id<E>, Result<E, StoreError>> = read
        .into_iter()
        .map(|(id, fields_read)| (id, fields_read.and_then(|value| finish(id, value))))
        .collect();
    Ok(ids
        .iter()
        .map(|id| found.get(id).cloned().transpose())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::fixture::{database, is_constraint};

    /// A message row as SQL, with the columns from `size` on given by the caller.
    macro_rules! message_row {
        ($rest:literal) => {
            concat!(
                "INSERT INTO message (id, account, thread, size, received_s, received_ns,
                 attachments, preview, from_header, sender_header, reply_to_header, to_header,
                 cc_header, bcc_header, subject_form, subject, sent_form, sent_s, sent_ns,
                 message_id_form, message_id, in_reply_to_header, references_header)
                 VALUES (30, 1, 20, 0, ",
                $rest,
                ")"
            )
        };
    }

    #[test]
    fn the_schema_refuses_what_no_row_holds() {
        let cases = [
            (
                "a well-formed row, which the others differ from",
                message_row!(
                    "0, 0, 2, '', '\"absent\"', '\"absent\"', '\"absent\"', '\"absent\"',
                     '\"absent\"', '\"absent\"', 1, NULL, 1, NULL, NULL, 1, NULL,
                     '\"absent\"', '\"absent\"'"
                ),
                false,
            ),
            (
                "a present subject with no value",
                message_row!(
                    "0, 0, 2, '', '\"absent\"', '\"absent\"', '\"absent\"', '\"absent\"',
                     '\"absent\"', '\"absent\"', 3, NULL, 1, NULL, NULL, 1, NULL,
                     '\"absent\"', '\"absent\"'"
                ),
                true,
            ),
            (
                "an absent subject with a value",
                message_row!(
                    "0, 0, 2, '', '\"absent\"', '\"absent\"', '\"absent\"', '\"absent\"',
                     '\"absent\"', '\"absent\"', 1, 'subject', 1, NULL, NULL, 1, NULL,
                     '\"absent\"', '\"absent\"'"
                ),
                true,
            ),
            (
                "a received time whose seconds and nanoseconds have opposite signs",
                message_row!(
                    "1, -1, 2, '', '\"absent\"', '\"absent\"', '\"absent\"', '\"absent\"',
                     '\"absent\"', '\"absent\"', 1, NULL, 1, NULL, NULL, 1, NULL,
                     '\"absent\"', '\"absent\"'"
                ),
                true,
            ),
            (
                "a sent time whose seconds and nanoseconds have opposite signs",
                message_row!(
                    "0, 0, 2, '', '\"absent\"', '\"absent\"', '\"absent\"', '\"absent\"',
                     '\"absent\"', '\"absent\"', 1, NULL, 3, -1, 5, 1, NULL,
                     '\"absent\"', '\"absent\"'"
                ),
                true,
            ),
            (
                "a code outside its range",
                message_row!(
                    "0, 0, 3, '', '\"absent\"', '\"absent\"', '\"absent\"', '\"absent\"',
                     '\"absent\"', '\"absent\"', 1, NULL, 1, NULL, NULL, 1, NULL,
                     '\"absent\"', '\"absent\"'"
                ),
                true,
            ),
            (
                "an account whose identifier was never assigned",
                "INSERT INTO account (id, name, services) VALUES (99, 'a', 1)",
                true,
            ),
            (
                "a thread whose identifier was never assigned",
                "INSERT INTO thread (id, account) VALUES (99, 1)",
                true,
            ),
            (
                "a thread whose identifier is another account's",
                "INSERT INTO thread (id, account) VALUES (20, 2)",
                true,
            ),
        ];
        for (what, script, refused) in cases {
            let (_directory, db) = database();
            let result = db.run_script(script);
            if refused {
                assert!(is_constraint(&result), "{what} is refused: {result:?}");
            } else {
                assert_eq!(result, Ok(()), "{what} is written");
            }
        }
    }
}
