// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The checks a batch passes after its last operation and before it commits: what the foreign
//! keys checked at commit cannot say, each with the position of the operation it refuses.

use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::{Refusal, StoreError};

/// An identifier a batch destroyed that another row could still name. A message or an identity
/// is named by no other entity, and the rows that name a message are deleted with it, so
/// neither is listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Destroyed {
    /// An account, named by every identifier and cursor of the account.
    Account {
        /// The account's identifier.
        id: i64,
    },
    /// A mailbox, named by its children and by the messages filed in it.
    Mailbox {
        /// The mailbox's account.
        account: i64,
        /// The mailbox's identifier.
        id: i64,
    },
    /// A thread, named by its messages.
    Thread {
        /// The thread's account.
        account: i64,
        /// The thread's identifier.
        id: i64,
    },
}

/// Refuses the batch at the first operation in `destroyed` whose identifier a row still names.
///
/// The deferred foreign keys would refuse the commit as well, but without saying which
/// operation was the cause.
pub(crate) fn still_named(db: &Db, destroyed: &[(u16, Destroyed)]) -> Result<(), StoreError> {
    for &(index, identifier) in destroyed {
        let found = match identifier {
            Destroyed::Account { id } => {
                db.query_row(Statement::AccountStillNamed, &[Value::Integer(id)], |_| {
                    Ok(())
                })?
            }
            Destroyed::Mailbox { account, id } => db.query_row(
                Statement::MailboxStillNamed,
                &[Value::Integer(account), Value::Integer(id)],
                |_| Ok(()),
            )?,
            Destroyed::Thread { account, id } => db.query_row(
                Statement::ThreadStillNamed,
                &[Value::Integer(account), Value::Integer(id)],
                |_| Ok(()),
            )?,
        };
        if found.is_some() {
            return Err(refused(index, Refusal::StillNamed));
        }
    }
    Ok(())
}

/// Refuses the batch at the first mailbox put in `mailboxes` whose chain of parents comes back
/// to it. Each mailbox is checked as the whole batch left it, so the order in which a batch puts
/// a child and its parent does not matter.
pub(crate) fn parent_cycles(db: &Db, mailboxes: &[(u16, i64)]) -> Result<(), StoreError> {
    for &(index, id) in mailboxes {
        let cycle = db.query_row(Statement::MailboxParentCycle, &[Value::Integer(id)], |_| {
            Ok(())
        })?;
        if cycle.is_some() {
            return Err(refused(index, Refusal::ParentCycle));
        }
    }
    Ok(())
}

/// The refusal of the operation at `index`.
const fn refused(index: u16, reason: Refusal) -> StoreError {
    StoreError::BatchRefused {
        index: Some(index),
        reason,
    }
}
