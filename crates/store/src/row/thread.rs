// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A thread's row.

use zganda_domain::entity::{Thread, ThreadParts};
use zganda_domain::id::Id;

use super::code::{id_column, id_of};
use super::{Wrote, insert_or_update, never_assigned, readable};
use crate::db::statement::Statement;
use crate::db::{Db, Row, Value};
use crate::error::StoreError;

/// Writes `thread` to its row.
///
/// # Errors
///
/// `BatchRefused` for an identifier SQLite cannot hold; `Database` when SQLite fails, with
/// class `Constraint` when the identifier was never assigned or is another account's.
pub(crate) fn write(db: &Db, thread: &Thread) -> Result<Wrote, StoreError> {
    let id = id_column(thread.id()).ok_or_else(never_assigned)?;
    let account = id_column(thread.account()).ok_or_else(never_assigned)?;
    insert_or_update(
        db,
        Statement::InsertThread,
        Statement::UpdateThread,
        &[Value::Integer(id), Value::Integer(account)],
    )
}

/// Deletes the row of thread `id`, and says whether there was one.
///
/// # Errors
///
/// `Database` when SQLite fails.
pub(crate) fn delete(db: &Db, id: Id<Thread>) -> Result<bool, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(false);
    };
    Ok(db.execute(Statement::DeleteThread, &[Value::Integer(column)])? > 0)
}

/// The thread `id`, or none when it has no row.
///
/// # Errors
///
/// `Unreadable` when the row is not a valid thread; `Database` when SQLite fails.
pub(crate) fn read(db: &Db, id: Id<Thread>) -> Result<Option<Thread>, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(None);
    };
    db.query_row(Statement::ReadThread, &[Value::Integer(column)], |row| {
        entity(id, row)
    })
}

/// The threads of `ids`, in their order, one answer for each.
///
/// # Errors
///
/// `Database` when SQLite fails as a whole; an unreadable row is that thread's answer.
pub(crate) fn read_many(
    db: &Db,
    ids: &[Id<Thread>],
) -> Result<Vec<Result<Option<Thread>, StoreError>>, StoreError> {
    super::read_many(db, Statement::ReadThreads, 1, ids, entity, |_id, thread| {
        Ok(thread)
    })
}

/// The thread `id` that a row read by `ReadThread` or `ReadThreads` holds.
fn entity(id: Id<Thread>, row: &Row<'_>) -> Result<Thread, StoreError> {
    let thread = id_of(row.integer(0)?).map(|account| Thread::new(ThreadParts { id, account }));
    readable(id, thread)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row::fixture::{database, id, is_constraint, past_sql};

    fn sample() -> Thread {
        Thread::new(ThreadParts {
            id: id(20),
            account: id(1),
        })
    }

    // A thread has no field but its account, and moving a row to another account is refused,
    // so no write of a thread is an update.
    #[test]
    fn a_thread_round_trips() {
        let (_directory, db) = database();
        let thread = sample();
        assert_eq!(write(&db, &thread), Ok(Wrote::Created), "a new row");
        assert_eq!(
            read(&db, thread.id()),
            Ok(Some(thread.clone())),
            "read back"
        );
        assert_eq!(write(&db, &thread), Ok(Wrote::Unchanged), "written again");
        let moved = Thread::new(ThreadParts {
            id: id(20),
            account: id(2),
        });
        assert!(
            is_constraint(&write(&db, &moved)),
            "thread 20 is account 1's"
        );
        assert_eq!(
            read(&db, thread.id()),
            Ok(Some(thread.clone())),
            "unchanged"
        );
        assert_eq!(delete(&db, thread.id()), Ok(true), "the row is deleted");
        assert_eq!(delete(&db, thread.id()), Ok(false), "no row is left");
        assert_eq!(read(&db, thread.id()), Ok(None), "absent");
    }

    #[test]
    fn an_identifier_past_sql_is_never_assigned_and_absent() {
        let (_directory, db) = database();
        let thread = Thread::new(ThreadParts {
            id: past_sql(),
            account: id(1),
        });
        assert_eq!(write(&db, &thread), Err(never_assigned()), "refused");
        assert_eq!(read(&db, past_sql()), Ok(None), "absent");
        assert_eq!(delete(&db, past_sql()), Ok(false), "nothing to delete");
    }
}
