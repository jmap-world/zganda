// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Stores the tests run on, and what they do to them.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::mpsc;
use std::thread;

use zganda_domain::entity::{
    Account, AccountParts, Mailbox, MailboxParts, Message, MessageParts, Subscription,
};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::mailbox_right::MailboxRights;
use zganda_domain::mailbox_role::{KnownRole, MailboxRole};
use zganda_domain::number::SortOrder;
use zganda_domain::service::{Service, Services};
use zganda_domain::text::{AccountName, MailboxName};
use zganda_runtime::testing::{Batch, Operation, Seq, Store, Writer, bounds};
use zganda_runtime::{Runtime, start};
use zganda_testkit::store_load::{Filing, LoadReport, load_fixture};

use crate::recorder::{BOUND, Front, Recorder};

/// A directory of the test's own, removed when the value is dropped, also on a panic.
pub(super) fn temp_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("zganda-runtime-")
        .tempdir()
        .unwrap()
}

/// A closed store of the first `messages` of the fixture's mail.
pub(super) fn filled(messages: u64) -> tempfile::TempDir {
    let directory = temp_dir();
    let (store, _opened) = Store::open(directory.path()).unwrap();
    let _: LoadReport =
        load_fixture(&store, directory.path(), Filing::AsGenerated, messages).unwrap();
    store.close().unwrap();
    directory
}

/// The mailboxes and messages of a store, read before a runtime opens it.
pub(super) struct Contents {
    mailboxes: Vec<Mailbox>,
    pub(super) messages: Vec<Message>,
}

impl Contents {
    pub(super) fn read(directory: &Path) -> Self {
        let (store, _opened) = Store::open(directory).unwrap();
        let mut reader = store.reader().unwrap().expect("a reader is free");
        let snapshot = reader.snapshot().unwrap();
        let most = u16::try_from(bounds::PAGE_MOST).unwrap();
        let mailboxes = snapshot
            .ids::<Mailbox>(None, most)
            .unwrap()
            .into_iter()
            .map(|id| snapshot.get(id).unwrap().expect("a listed mailbox"))
            .collect();
        let ids = snapshot.ids::<Message>(None, most).unwrap();
        assert!(
            ids.len() < bounds::PAGE_MOST,
            "one page holds every message"
        );
        let messages = ids
            .into_iter()
            .map(|id| snapshot.get(id).unwrap().expect("a listed message"))
            .collect();
        drop(snapshot);
        drop(reader);
        store.close().unwrap();
        Self {
            mailboxes,
            messages,
        }
    }

    /// The identifiers of every mailbox.
    pub(super) fn mailbox_ids(&self) -> Vec<Id<Mailbox>> {
        self.mailboxes.iter().map(Mailbox::id).collect()
    }

    /// The mailbox of `role`.
    pub(super) fn mailbox(&self, role: KnownRole) -> Id<Mailbox> {
        self.mailboxes
            .iter()
            .find(|mailbox| mailbox.role() == Some(&MailboxRole::Known(role)))
            .expect("the fixture has a mailbox of each role")
            .id()
    }

    /// A message in `mailbox`.
    pub(super) fn message_in(&self, mailbox: Id<Mailbox>) -> Message {
        self.messages
            .iter()
            .find(|message| message.mailboxes().iter().any(|each| *each == mailbox))
            .expect("the mailbox holds a message")
            .clone()
    }
}

/// `message` with the flagged keyword set when it is unset, and unset when it is set.
pub(super) fn toggled(message: &Message) -> Message {
    let flagged = Keyword::typed("$flagged").unwrap();
    let mut keywords: BTreeSet<Keyword> = message.keywords().clone();
    if !keywords.remove(&flagged) {
        assert!(keywords.insert(flagged));
    }
    Message::new(MessageParts {
        id: message.id(),
        account: message.account(),
        thread: message.thread(),
        mailboxes: message.mailboxes().clone(),
        keywords,
        size: message.size(),
        received_at: message.received_at(),
        attachments: message.attachments(),
        preview: message.preview().clone(),
        envelope: message.envelope().clone(),
    })
    .unwrap()
}

/// Commits the toggled form of each of `messages`, which it keeps, and returns the commit's
/// number.
pub(super) fn toggle(writer: &Writer, messages: &mut [&mut Message]) -> Seq {
    let operations = messages
        .iter_mut()
        .map(|message| {
            **message = toggled(message);
            Operation::PutMessage(Box::new((**message).clone()))
        })
        .collect();
    writer
        .commit(Batch::new(operations, Vec::new()).unwrap())
        .unwrap()
        .seq
}

/// A runtime on the store in `directory`, and what its shell is told.
pub(super) fn running(directory: &Path) -> (Runtime, Front) {
    let (recorder, front) = Recorder::new();
    (start(directory, Box::new(recorder)).unwrap(), front)
}

/// Stops `runtime`, or fails when stopping does not return.
pub(super) fn stop(runtime: Runtime) {
    let (done, told) = mpsc::channel();
    let stopper = thread::spawn(move || {
        runtime.stop();
        done.send(()).unwrap();
    });
    told.recv_timeout(BOUND).expect("stop returns");
    stopper.join().unwrap();
}

/// Writes an account.
pub(super) fn put_account(id: Id<Account>) -> Operation {
    Operation::PutAccount(
        Account::new(AccountParts {
            id,
            name: AccountName::typed("Account").unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap(),
    )
}

/// Writes a mailbox named "Inbox" that has the inbox's role.
pub(super) fn put_inbox(account: Id<Account>, id: Id<Mailbox>) -> Operation {
    Operation::PutMailbox(
        Mailbox::new(MailboxParts {
            id,
            account,
            parent: None,
            name: MailboxName::typed("Inbox").unwrap(),
            role: Some(MailboxRole::Known(KnownRole::Inbox)),
            sort_order: SortOrder::new(0),
            rights: MailboxRights::all(),
            subscription: Subscription::Subscribed,
        })
        .unwrap(),
    )
}
