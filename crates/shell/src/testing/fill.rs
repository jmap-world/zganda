// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Fills a test's store with sample mail, and changes it.

use core::ops::RangeInclusive;
use std::collections::BTreeSet;

use zganda_domain::entity::{Account, AccountParts, Mailbox, Message, Thread, ThreadParts};
use zganda_domain::id::Id;
use zganda_domain::server_ref::ServerRef;
use zganda_domain::service::{Service, Services};
use zganda_domain::text::AccountName;
use zganda_runtime::testing::{AssignList, Batch, Operation, Synced, Writer, bounds};

use crate::synthetic::rows;

/// An identifier from its number.
fn id<K>(number: u64) -> Id<K> {
    Id::from_raw(number).expect("the samples are numbered from one")
}

/// The mailbox of the message numbered `message`, from one, among `mailboxes` mailboxes: every
/// second message is in the first, and the others take turns in the rest.
///
/// # Panics
///
/// When `message` is zero.
#[must_use]
pub fn mailbox_of(message: u32, mailboxes: u32) -> Id<Mailbox> {
    let rest = mailboxes.saturating_sub(1);
    let turn = message.div_euclid(2).saturating_sub(1).checked_rem(rest);
    match turn {
        Some(place) if message.is_multiple_of(2) => id(u64::from(place).saturating_add(2)),
        Some(_) | None => id(1),
    }
}

/// Commits one account, `mailboxes` mailboxes, the first of them the inbox, and `messages` messages
/// placed as [`mailbox_of`] says, each in a thread of its own.
///
/// The store must be a new one, so that it numbers every kind from one, as the samples are.
///
/// # Panics
///
/// When the store holds an account already, or refuses a batch, as it does messages without a
/// mailbox to be in.
pub fn fill(writer: &Writer, mailboxes: u32, messages: u32) {
    let account = writer
        .assign_account()
        .expect("the store numbers an account");
    assert_eq!(account, id(1), "the samples belong to the first account");
    commit(
        writer,
        core::iter::once(Operation::PutAccount(
            Account::new(AccountParts {
                id: account,
                name: AccountName::typed("Sample").expect("a sample name is a name"),
                services: Services::only(Service::MailStore),
            })
            .expect("an account with a service is an account"),
        )),
    );
    extend(writer, mailboxes, messages);
}

/// Commits the account's mailboxes and messages up to those numbered `mailboxes` and `messages`.
///
/// Those the store holds already are written again as they were, each message in the mailbox that
/// [`mailbox_of`] names for the new number of mailboxes.
///
/// # Panics
///
/// When the store refuses a batch.
pub fn extend(writer: &Writer, mailboxes: u32, messages: u32) {
    assign::<Mailbox>(writer, 1..=mailboxes);
    assign::<Thread>(writer, 1..=messages);
    assign::<Message>(writer, 1..=messages);
    commit(
        writer,
        (1..=mailboxes).map(|number| {
            let mailbox = id(u64::from(number));
            Operation::PutMailbox(rows::mailbox(mailbox, rows::parent(mailbox)))
        }),
    );
    put_messages(writer, mailboxes, 1..=messages);
}

/// Commits the messages numbered `numbers`, each in a thread of its own.
fn put_messages(writer: &Writer, mailboxes: u32, numbers: RangeInclusive<u32>) {
    commit(
        writer,
        numbers.flat_map(|number| {
            let thread = Thread::new(ThreadParts {
                id: id(u64::from(number)),
                account: id(1),
            });
            let message = rows::message_in(id(u64::from(number)), mailbox_of(number, mailboxes));
            [
                Operation::PutThread(thread),
                Operation::PutMessage(Box::new(message)),
            ]
        }),
    );
}

/// Commits the messages numbered `numbers`, which the store has never numbered, each in the mailbox
/// [`mailbox_of`] names among `mailboxes`. They must follow the last one numbered.
///
/// # Panics
///
/// When the store refuses a batch.
pub fn add_messages(writer: &Writer, mailboxes: u32, numbers: RangeInclusive<u32>) {
    assign::<Thread>(writer, numbers.clone());
    assign::<Message>(writer, numbers.clone());
    put_messages(writer, mailboxes, numbers);
}

/// Commits the messages numbered `numbers` as read, each in the mailbox [`mailbox_of`] names among
/// `mailboxes`.
///
/// # Panics
///
/// When the store refuses the batch, as it does a message it has removed.
pub fn mark_seen(writer: &Writer, mailboxes: u32, numbers: impl IntoIterator<Item = u32>) {
    commit(
        writer,
        numbers.into_iter().map(|number| {
            let mailbox = mailbox_of(number, mailboxes);
            let message = rows::seen_message_in(id(u64::from(number)), mailbox);
            Operation::PutMessage(Box::new(message))
        }),
    );
}

/// Removes the messages numbered `numbers`.
///
/// # Panics
///
/// When the store refuses a batch.
pub fn remove_messages(writer: &Writer, numbers: impl IntoIterator<Item = u32>) {
    commit(
        writer,
        numbers
            .into_iter()
            .map(|number| Operation::DestroyMessage(id(u64::from(number)))),
    );
}

/// Commits the mailbox numbered `mailbox`, which the store has never numbered and which follows the
/// last one numbered, under its parent in the samples.
///
/// # Panics
///
/// When the store refuses the batch.
pub fn add_mailbox(writer: &Writer, mailbox: u32) {
    assign::<Mailbox>(writer, mailbox..=mailbox);
    let added = id(u64::from(mailbox));
    commit(
        writer,
        core::iter::once(Operation::PutMailbox(rows::mailbox(
            added,
            rows::parent(added),
        ))),
    );
}

/// Removes the mailbox numbered `mailbox`, which no message and no mailbox may still name.
///
/// # Panics
///
/// When the store refuses the batch, as it does while something names the mailbox.
pub fn remove_mailbox(writer: &Writer, mailbox: u32) {
    commit(
        writer,
        core::iter::once(Operation::DestroyMailbox(id(u64::from(mailbox)))),
    );
}

/// The number of the mailbox at the row `row` of the tree that shows the mailboxes numbered
/// `mailboxes`, every row expanded; `None` past its end.
///
/// The tree lists each mailbox before those under it, and mailboxes of one parent in the order of
/// their numbers, which is their sort order in the samples.
#[must_use]
pub fn mailbox_at_row(row: usize, mailboxes: &BTreeSet<u32>) -> Option<u32> {
    let under = |parent: Option<u32>| {
        mailboxes.iter().rev().copied().filter(move |&number| {
            rows::parent(id(u64::from(number))) == parent.map(|of| id(u64::from(of)))
        })
    };
    // The next mailbox to list is the last.
    let mut waiting: Vec<u32> = under(None).collect();
    let mut passed = 0_usize;
    while let Some(number) = waiting.pop() {
        if passed == row {
            return Some(number);
        }
        passed = passed.saturating_add(1);
        waiting.extend(under(Some(number)));
    }
    None
}

/// Has the store number the entities of a kind numbered `numbers`, those it has not numbered
/// following the last it has.
fn assign<K: Synced>(writer: &Writer, numbers: RangeInclusive<u32>) {
    let all: Vec<u32> = numbers.collect();
    for part in all.chunks(bounds::ASSIGN_MOST) {
        let references = part
            .iter()
            .map(|number| {
                ServerRef::from_bytes(number.to_string().as_bytes())
                    .expect("a number is a server's name for an entity")
            })
            .collect();
        let assigned = writer
            .assign::<K>(
                id(1),
                &AssignList::new(references).expect("a part is within the bound"),
            )
            .expect("the store numbers the samples");
        let expected: Vec<Id<K>> = part.iter().map(|&number| id(u64::from(number))).collect();
        assert_eq!(assigned, expected, "a new store numbers from one, in order");
    }
}

/// Commits `operations` in batches of the size the store takes.
fn commit(writer: &Writer, mut operations: impl Iterator<Item = Operation>) {
    loop {
        let batch: Vec<Operation> = operations
            .by_ref()
            .take(bounds::BATCH_OPERATIONS_MOST)
            .collect();
        if batch.is_empty() {
            return;
        }
        let _committed = writer
            .commit(Batch::new(batch, Vec::new()).expect("each entity is written once"))
            .expect("the store takes the samples");
    }
}
