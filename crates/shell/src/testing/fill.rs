// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Fills a test's store with sample mail, and changes it.

use core::ops::RangeInclusive;
use std::collections::BTreeSet;
use std::fs::{self, File, TryLockError};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use zganda_domain::entity::{Account, AccountParts, Mailbox, Message, Thread, ThreadParts};
use zganda_domain::id::Id;
use zganda_domain::server_ref::ServerRef;
use zganda_domain::service::{Service, Services};
use zganda_domain::text::AccountName;
use zganda_runtime::testing::{
    AssignList, Batch, LAYOUT_NUMBER, Operation, Store, Synced, Writer, bounds,
};

use super::rows;

/// Raise it when what the filler writes into the store of a million messages changes, so that a
/// store a run kept before is filled again.
const FILL_VERSION: u32 = 1;

/// The messages in the first mailbox of the store of a million.
pub const MILLION: u32 = 1_000_000;

/// The messages in the second mailbox of that store, for a test to switch between the two.
pub const BESIDE_THE_MILLION: u32 = 100;

/// The mailboxes of that store.
pub const MILLION_MAILBOXES: u32 = 300;

/// The file that says a kept store was filled whole and holds what the filler wrote.
const COMPLETE: &str = "complete";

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
    fill_placed(writer, mailboxes, messages, |number| {
        mailbox_of(number, mailboxes)
    });
}

/// [`fill`], with each message in the mailbox `place` gives for its number.
///
/// # Panics
///
/// As [`fill`] does.
pub fn fill_placed(
    writer: &Writer,
    mailboxes: u32,
    messages: u32,
    place: impl Fn(u32) -> Id<Mailbox>,
) {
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
    put_messages(writer, 1..=messages, place);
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
    put_messages(writer, 1..=messages, |number| mailbox_of(number, mailboxes));
}

/// Commits the messages numbered `numbers`, each in a thread of its own and in the mailbox `place`
/// gives for its number.
fn put_messages(writer: &Writer, numbers: RangeInclusive<u32>, place: impl Fn(u32) -> Id<Mailbox>) {
    commit(
        writer,
        numbers.flat_map(|number| {
            let thread = Thread::new(ThreadParts {
                id: id(u64::from(number)),
                account: id(1),
            });
            let message = rows::message_in(id(u64::from(number)), place(number));
            [
                Operation::PutThread(thread),
                Operation::PutMessage(Box::new(message)),
            ]
        }),
    );
}

/// The kept store of a million messages, which no other program uses while the value lives.
#[derive(Debug)]
pub struct KeptStore {
    directory: PathBuf,
    /// Held open for its lock, which ends with the value.
    _lock: File,
}

impl KeptStore {
    /// The directory the store is in.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }
}

/// The kept store of a million messages, filled if need be.
///
/// It is under the workspace's `target/`, and is filled here unless an earlier run left it whole:
/// [`MILLION_MAILBOXES`] mailboxes, [`MILLION`] messages in the first and [`BESIDE_THE_MILLION`] in
/// the second.
///
/// A test that changes the store calls [`mark_changed`] first and [`mark_whole`] once it has put
/// the store back, so that a run killed between the two leaves a store that is filled again.
///
/// # Panics
///
/// When another program uses the store, or the store cannot be removed, made or filled.
#[must_use]
pub fn million_store() -> KeptStore {
    let directory = million_directory();
    let Some(lock) = try_hold(&directory) else {
        unreachable!(
            "another program uses the kept store {}: run one at a time",
            directory.display()
        );
    };
    let kept = KeptStore {
        directory,
        _lock: lock,
    };
    let path = kept.directory();
    if fs::read_to_string(path.join(COMPLETE)).is_ok_and(|held| held == stamp()) {
        return kept;
    }
    match fs::remove_dir_all(path) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => unreachable!("a test can remove {}: {error}", path.display()),
    }
    fs::create_dir_all(path).expect("a test can write under target");
    let (store, _opened) = Store::open(path).expect("a store opens in a new directory");
    fill_placed(
        &store.writer(),
        MILLION_MAILBOXES,
        MILLION.saturating_add(BESIDE_THE_MILLION),
        |number| id(if number <= MILLION { 1 } else { 2 }),
    );
    store.close().expect("a store just filled closes");
    mark_whole(path);
    kept
}

/// Locks the file beside `directory` that stands for its use, and returns it, or nothing while
/// another holds the lock. The file stays when the lock ends: a program that removed it could
/// remove one that another has just locked.
fn try_hold(directory: &Path) -> Option<File> {
    let path = directory.with_extension("lock");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("a test can write under target");
    }
    let file = File::options()
        .create(true)
        .append(true)
        .open(&path)
        .expect("a test can write under target");
    match file.try_lock() {
        Ok(()) => Some(file),
        Err(TryLockError::WouldBlock) => None,
        Err(TryLockError::Error(error)) => {
            unreachable!("a test can lock {}: {error}", path.display())
        }
    }
}

/// Notes that the kept store in `directory` is about to change.
///
/// # Panics
///
/// When the note cannot be removed.
pub fn mark_changed(directory: &Path) {
    fs::remove_file(directory.join(COMPLETE)).expect("a kept store in use was whole");
}

/// Notes that the kept store in `directory` holds what the filler wrote.
///
/// # Panics
///
/// When the note cannot be written.
pub fn mark_whole(directory: &Path) {
    fs::write(directory.join(COMPLETE), stamp()).expect("a test can write under target");
}

/// What tells one kind of kept store from another: the filler's version and the layout's number.
fn stamp() -> String {
    format!("{FILL_VERSION}-{LAYOUT_NUMBER}")
}

/// Where [`million_store`] keeps the store of this filler and layout, filled or not.
#[must_use]
pub fn million_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/fixtures")
        .join(format!("shell-million-{}", stamp()))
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
    put_messages(writer, numbers, |number| mailbox_of(number, mailboxes));
}

/// Commits one more message in the first mailbox, in a thread of its own.
///
/// Returns its identifier, for [`discard_message`] to take back. `reference` is the server's name
/// for it, which no message had before.
///
/// # Panics
///
/// When the store refuses the batch.
#[must_use]
pub fn add_passing_message(writer: &Writer, reference: &str) -> Id<Message> {
    // A thread is numbered before each message, so a message's number is a thread's too.
    let _thread: Id<Thread> = assign_named(writer, reference);
    let added: Id<Message> = assign_named(writer, reference);
    let number = added.get().get();
    commit(
        writer,
        [
            Operation::PutThread(Thread::new(ThreadParts {
                id: id(number),
                account: id(1),
            })),
            Operation::PutMessage(Box::new(rows::message_in(added, id(1)))),
        ]
        .into_iter(),
    );
    added
}

/// Removes a message [`add_passing_message`] added, and its thread.
///
/// # Panics
///
/// When the store refuses the batch.
pub fn discard_message(writer: &Writer, added: Id<Message>) {
    commit(
        writer,
        [
            Operation::DestroyMessage(added),
            Operation::DestroyThread(id(added.get().get())),
        ]
        .into_iter(),
    );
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

/// Commits the message numbered `number`, in the first mailbox, as read or as the samples have it.
///
/// # Panics
///
/// When the store refuses the batch.
pub fn set_seen_in_first(writer: &Writer, number: u32, seen: bool) {
    let message = id(u64::from(number));
    let written = if seen {
        rows::seen_message_in(message, id(1))
    } else {
        rows::message_in(message, id(1))
    };
    commit(
        writer,
        core::iter::once(Operation::PutMessage(Box::new(written))),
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

/// Commits the mailbox numbered `mailbox`, which the store holds, under the name `name`.
///
/// # Panics
///
/// When `name` is not a mailbox's name, or the store refuses the batch.
pub fn rename_mailbox(writer: &Writer, mailbox: u32, name: &str) {
    let renamed = id(u64::from(mailbox));
    commit(
        writer,
        core::iter::once(Operation::PutMailbox(rows::mailbox_named(
            renamed,
            rows::parent(renamed),
            name,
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

/// The identifier the store gives the entity of a kind the server names `reference`.
fn assign_named<K: Synced>(writer: &Writer, reference: &str) -> Id<K> {
    let name = ServerRef::from_bytes(reference.as_bytes()).expect("a test's reference is a name");
    writer
        .assign(
            id(1),
            &AssignList::new(vec![name]).expect("one reference is within the bound"),
        )
        .expect("the store numbers the samples")
        .into_iter()
        .next()
        .expect("one reference, one identifier")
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
