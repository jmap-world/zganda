// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Fills a test's store with sample mail.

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
    assign::<Mailbox>(writer, mailboxes);
    assign::<Thread>(writer, messages);
    assign::<Message>(writer, messages);
    commit(
        writer,
        (1..=mailboxes).map(|number| {
            let mailbox = id(u64::from(number));
            Operation::PutMailbox(rows::mailbox(mailbox, rows::parent(mailbox)))
        }),
    );
    commit(
        writer,
        (1..=messages).flat_map(|number| {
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

/// Has the store number the first `count` entities of a kind from one.
fn assign<K: Synced>(writer: &Writer, count: u32) {
    let numbers: Vec<u32> = (1..=count).collect();
    for part in numbers.chunks(bounds::ASSIGN_MOST) {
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
