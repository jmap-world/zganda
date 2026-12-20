// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One sample batch for each kind of operation, and the batches that must be committed before
//! it.
//!
//! The kinds mirror the store's `Operation`, and `kind_of` maps each operation to its kind by a
//! `match` with no wildcard, so an operation added to the store fails to compile here until it
//! has a sample.

use std::collections::BTreeSet;

use zganda_domain::address::EmailAddress;
use zganda_domain::cursor::{Cursor, CursorKey, CursorScope};
use zganda_domain::entity::{
    Account, AccountParts, Attachments, Correspondents, Envelope, EnvelopeParts, Header, Identity,
    IdentityParts, Mailbox, MailboxParts, Message, MessageMailboxes, MessageParts, Removal,
    Subscription, Thread, ThreadParts,
};
use zganda_domain::id::Id;
use zganda_domain::mailbox_right::MailboxRights;
use zganda_domain::number::{MessageSize, SortOrder};
use zganda_domain::server_ref::ServerRef;
use zganda_domain::service::{Service, Services};
use zganda_domain::text::{AccountName, MailboxName, Preview};
use zganda_store::{AssignList, Batch, Operation, Synced, Writer};

/// The octets added to each server reference and account name, so that the rows of a sample
/// fill several pages: a sample of small rows would otherwise fit in the writer's cache.
const PADDING: usize = 600;

/// The kinds of `Operation`, one for each of its variants.
#[derive(Clone, Copy, PartialEq, Eq, Debug, strum::VariantArray)]
pub(crate) enum OperationKind {
    /// `Operation::PutAccount`.
    PutAccount,
    /// `Operation::PutMailbox`.
    PutMailbox,
    /// `Operation::PutThread`.
    PutThread,
    /// `Operation::PutMessage`.
    PutMessage,
    /// `Operation::PutIdentity`.
    PutIdentity,
    /// `Operation::DestroyAccount`.
    DestroyAccount,
    /// `Operation::DestroyMailbox`.
    DestroyMailbox,
    /// `Operation::DestroyThread`.
    DestroyThread,
    /// `Operation::DestroyMessage`.
    DestroyMessage,
    /// `Operation::DestroyIdentity`.
    DestroyIdentity,
}

/// The kind of `operation`.
#[must_use]
pub(crate) const fn kind_of(operation: &Operation) -> OperationKind {
    match *operation {
        Operation::PutAccount(_) => OperationKind::PutAccount,
        Operation::PutMailbox(_) => OperationKind::PutMailbox,
        Operation::PutThread(_) => OperationKind::PutThread,
        Operation::PutMessage(_) => OperationKind::PutMessage,
        Operation::PutIdentity(_) => OperationKind::PutIdentity,
        Operation::DestroyAccount(_) => OperationKind::DestroyAccount,
        Operation::DestroyMailbox(_) => OperationKind::DestroyMailbox,
        Operation::DestroyThread(_) => OperationKind::DestroyThread,
        Operation::DestroyMessage(_) => OperationKind::DestroyMessage,
        Operation::DestroyIdentity(_) => OperationKind::DestroyIdentity,
    }
}

/// A batch of one kind of operation, and what must be committed before it.
#[derive(Debug)]
pub(crate) struct Sample {
    /// The batches to commit first, in order.
    pub setup: Vec<Batch>,
    /// The batch under test: operations of one kind, and new values for every cursor of `keys`.
    pub batch: Batch,
    /// The cursor keys the setup and the batch write.
    pub keys: Vec<CursorKey>,
}

/// The sample of `kind`, with its identifiers assigned through `writer` on a new store.
///
/// The setup puts one account, which every other entity belongs to, and writes the cursors; a
/// sample that changes or destroys entities puts them in the setup too.
///
/// # Panics
///
/// When the store refuses an assignment, which it does only once closed.
#[must_use]
pub(crate) fn sample(kind: OperationKind, writer: &Writer) -> Sample {
    let account = writer.assign_account().unwrap();
    let keys = vec![key(account, "Email"), key(account, "Mailbox")];
    let mut setup = vec![
        Batch::new(
            vec![Operation::PutAccount(account_of(account, "a"))],
            cursors(&keys, "before"),
        )
        .unwrap(),
    ];
    let (more, operations) = operations(kind, writer, account);
    if !more.is_empty() {
        setup.push(Batch::new(more, Vec::new()).unwrap());
    }
    Sample {
        setup,
        batch: Batch::new(operations, cursors(&keys, "after")).unwrap(),
        keys,
    }
}

/// The operations the setup adds, and those of the batch under test.
fn operations(
    kind: OperationKind,
    writer: &Writer,
    account: Id<Account>,
) -> (Vec<Operation>, Vec<Operation>) {
    let rows = rows(kind);
    match kind {
        OperationKind::PutAccount => (Vec::new(), accounts(writer, rows)),
        OperationKind::PutMailbox => (Vec::new(), mailboxes(writer, account, rows)),
        OperationKind::PutThread => (Vec::new(), threads(writer, account, rows)),
        OperationKind::PutMessage => messages(writer, account, rows),
        OperationKind::PutIdentity => (Vec::new(), identities(writer, account, rows)),
        OperationKind::DestroyAccount => destroyed(accounts(writer, rows)),
        OperationKind::DestroyMailbox => destroyed(mailboxes(writer, account, rows)),
        OperationKind::DestroyThread => destroyed(threads(writer, account, rows)),
        OperationKind::DestroyMessage => {
            let (filing, messages) = messages(writer, account, rows);
            let (puts, destroys) = destroyed(messages);
            (filing.into_iter().chain(puts).collect(), destroys)
        }
        OperationKind::DestroyIdentity => destroyed(identities(writer, account, rows)),
    }
}

/// The operations in the sample batch of `kind`: enough that the writer's small page cache
/// fills and SQLite writes uncommitted pages to the log before the commit, and not many more,
/// since every page written to the log makes another image to open. A destroy dirties more
/// pages for each row than a put, and a message more than any other entity.
const fn rows(kind: OperationKind) -> usize {
    match kind {
        OperationKind::PutAccount
        | OperationKind::PutMailbox
        | OperationKind::PutThread
        | OperationKind::PutIdentity
        | OperationKind::DestroyAccount => 16,
        OperationKind::DestroyThread | OperationKind::DestroyIdentity => 8,
        OperationKind::PutMessage | OperationKind::DestroyMailbox => 6,
        OperationKind::DestroyMessage => 2,
    }
}

/// The puts, for the setup, and an operation destroying the entity of each.
fn destroyed(puts: Vec<Operation>) -> (Vec<Operation>, Vec<Operation>) {
    let destroys = puts.iter().map(destroy).collect();
    (puts, destroys)
}

/// The operation that destroys what `put` writes.
fn destroy(put: &Operation) -> Operation {
    match put {
        Operation::PutAccount(account) => Operation::DestroyAccount(account.id()),
        Operation::PutMailbox(mailbox) => Operation::DestroyMailbox(mailbox.id()),
        Operation::PutThread(thread) => Operation::DestroyThread(thread.id()),
        Operation::PutMessage(message) => Operation::DestroyMessage(message.id()),
        Operation::PutIdentity(identity) => Operation::DestroyIdentity(identity.id()),
        Operation::DestroyAccount(_)
        | Operation::DestroyMailbox(_)
        | Operation::DestroyThread(_)
        | Operation::DestroyMessage(_)
        | Operation::DestroyIdentity(_) => unreachable!("only a put is destroyed"),
    }
}

/// `rows` new accounts, with long names: an account has no server reference, and its row is
/// all there is to fill pages.
fn accounts(writer: &Writer, rows: usize) -> Vec<Operation> {
    (0..rows)
        .map(|number| {
            let id = writer.assign_account().unwrap();
            let name = format!("account {number:04} {}", "-".repeat(PADDING));
            Operation::PutAccount(account_of(id, &name))
        })
        .collect()
}

/// `rows` new mailboxes at the top of `account`.
fn mailboxes(writer: &Writer, account: Id<Account>, rows: usize) -> Vec<Operation> {
    assigned::<Mailbox>(writer, account, "mailbox", rows)
        .into_iter()
        .zip(0_usize..)
        .map(|(id, number)| {
            Operation::PutMailbox(mailbox_of(id, account, &format!("mailbox {number:04}")))
        })
        .collect()
}

/// `rows` new threads in `account`.
fn threads(writer: &Writer, account: Id<Account>, rows: usize) -> Vec<Operation> {
    assigned::<Thread>(writer, account, "thread", rows)
        .into_iter()
        .map(|id| Operation::PutThread(Thread::new(ThreadParts { id, account })))
        .collect()
}

/// A mailbox and a thread to put first, and `rows` new messages filed in both.
fn messages(
    writer: &Writer,
    account: Id<Account>,
    rows: usize,
) -> (Vec<Operation>, Vec<Operation>) {
    let mailbox = assigned_one::<Mailbox>(writer, account, "inbox");
    let thread = assigned_one::<Thread>(writer, account, "conversation");
    let filing = vec![
        Operation::PutMailbox(mailbox_of(mailbox, account, "Inbox")),
        Operation::PutThread(Thread::new(ThreadParts {
            id: thread,
            account,
        })),
    ];
    let messages = assigned::<Message>(writer, account, "message", rows)
        .into_iter()
        .zip(1_u64..)
        .map(|(id, size)| {
            Operation::PutMessage(Box::new(message_of(id, account, thread, mailbox, size)))
        })
        .collect();
    (filing, messages)
}

/// `rows` new identities in `account`.
fn identities(writer: &Writer, account: Id<Account>, rows: usize) -> Vec<Operation> {
    assigned::<Identity>(writer, account, "identity", rows)
        .into_iter()
        .map(|id| {
            Operation::PutIdentity(Identity::new(IdentityParts {
                id,
                account,
                name: None,
                address: EmailAddress::typed("me@example.com").unwrap(),
                reply_to: Correspondents::new(Vec::new()).unwrap(),
                bcc: Correspondents::new(Vec::new()).unwrap(),
                removal: Removal::Refused,
            }))
        })
        .collect()
}

/// `rows` identifiers assigned to server references that start `<prefix> <number>` in
/// `account`, padded by `PADDING` octets.
fn assigned<K: Synced>(
    writer: &Writer,
    account: Id<Account>,
    prefix: &str,
    rows: usize,
) -> Vec<Id<K>> {
    let references = (0..rows)
        .map(|number| reference(&format!("{prefix} {number:04} {}", "-".repeat(PADDING))))
        .collect();
    writer
        .assign(account, &AssignList::new(references).unwrap())
        .unwrap()
}

/// The identifier assigned to the server reference `name` in `account`.
fn assigned_one<K: Synced>(writer: &Writer, account: Id<Account>, name: &str) -> Id<K> {
    writer
        .assign(account, &AssignList::new(vec![reference(name)]).unwrap())
        .unwrap()
        .pop()
        .unwrap()
}

/// The server reference `name`.
///
/// # Panics
///
/// When `name` is empty or longer than a server reference may be.
#[must_use]
pub(crate) fn reference<K>(name: &str) -> ServerRef<K> {
    ServerRef::from_bytes(name.as_bytes()).unwrap()
}

/// The cursor of `scope` for the mail store of `account`.
fn key(account: Id<Account>, scope: &str) -> CursorKey {
    CursorKey::new(
        account,
        Service::MailStore,
        CursorScope::from_bytes(scope.as_bytes()).unwrap(),
    )
}

/// The value `value` for each of `keys`.
fn cursors(keys: &[CursorKey], value: &str) -> Vec<(CursorKey, Cursor)> {
    keys.iter()
        .map(|key| (key.clone(), Cursor::from_bytes(value.as_bytes()).unwrap()))
        .collect()
}

/// The account `id`, named `name`.
///
/// # Panics
///
/// When `name` is not a valid account name.
#[must_use]
pub(crate) fn account_of(id: Id<Account>, name: &str) -> Account {
    Account::new(AccountParts {
        id,
        name: AccountName::typed(name).unwrap(),
        services: Services::only(Service::MailStore),
    })
    .unwrap()
}

fn mailbox_of(id: Id<Mailbox>, account: Id<Account>, name: &str) -> Mailbox {
    Mailbox::new(MailboxParts {
        id,
        account,
        parent: None,
        name: MailboxName::typed(name).unwrap(),
        role: None,
        sort_order: SortOrder::new(0),
        rights: MailboxRights::empty(),
        subscription: Subscription::Unsubscribed,
    })
    .unwrap()
}

/// A message of `size` octets in `thread`, filed in `mailbox`, with a preview long enough that
/// a few messages fill a page.
fn message_of(
    id: Id<Message>,
    account: Id<Account>,
    thread: Id<Thread>,
    mailbox: Id<Mailbox>,
    size: u64,
) -> Message {
    Message::new(MessageParts {
        id,
        account,
        thread,
        mailboxes: MessageMailboxes::new(mailbox),
        keywords: BTreeSet::new(),
        size: MessageSize::new(size),
        received_at: "2026-01-01T00:00:00Z".parse().unwrap(),
        attachments: Attachments::Absent,
        preview: Preview::typed(&"preview ".repeat(120)).unwrap(),
        envelope: Envelope::new(EnvelopeParts {
            from: Header::Absent,
            sender: Header::Absent,
            reply_to: Header::Absent,
            to: Header::Absent,
            cc: Header::Absent,
            bcc: Header::Absent,
            subject: Header::Absent,
            sent_at: Header::Absent,
            message_id: Header::Absent,
            in_reply_to: Header::Absent,
            references: Header::Absent,
        }),
    })
    .unwrap()
}
