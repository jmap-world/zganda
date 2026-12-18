// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Each entity to the columns of its rows, and back.
//!
//! Writing an entity first inserts its row, which does nothing when a row of its identifier is
//! there, then updates that row only where a column differs, so that the number of rows each
//! statement changed tells a new entity, a changed one and one written again unchanged apart.
//! Reading builds the entity again through the domain's constructors: a row they refuse is
//! reported as unreadable, never as a panic.

pub mod account;
pub mod code;
pub mod cursor;
pub mod identity;
pub mod json;
pub mod mailbox;
pub mod message;
pub mod thread;

#[cfg(test)]
pub mod fixture;

use zganda_domain::id::Id;
use zganda_domain::kind::Entity;

use crate::db::statement::Statement;
use crate::db::{Db, Value};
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
