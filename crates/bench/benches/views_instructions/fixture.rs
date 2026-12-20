// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The database the views benchmarks count on, and what a benchmark does with a copy of it.
//! Every function stops the program, with the reason, when the store fails: a benchmark on a
//! database it could not make counts nothing.

use std::fs;
use std::path::Path;
use std::sync::mpsc;

use tempfile::TempDir;
use zganda_domain::entity::{Account, Mailbox, Message, MessageParts};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::view::{
    Direction, ListView, MailboxFilter, MailboxSort, MessageFilter, MessageSort, MessageSortKey,
    ViewDefinition,
};
use zganda_store::views::source::{Frame as _, Source as _};
use zganda_store::{ListSent, Reader, Sink, Store, ViewFault};
use zganda_testkit::store_load::{Filing, LoadReport, load_fixture};

/// The messages of the database, all in one mailbox.
pub(crate) const MESSAGES: u64 = 10_000;

/// Makes a store of the first `messages` messages of the fixture, all in the first mailbox, in
/// `directory`, which must not hold one, and closes it.
pub(crate) fn fill(directory: &Path, messages: u64) {
    let (store, _opened) = Store::open(directory).expect("the store opens");
    let _: LoadReport =
        load_fixture(&store, directory, Filing::OneMailbox, messages).expect("the fixture loads");
    store.close().expect("the store closes");
}

/// A new temporary directory holding a copy of the closed store in `template`.
pub(crate) fn copy_of(template: &Path) -> TempDir {
    let directory = tempfile::tempdir().expect("a temporary directory can be made");
    for listed in fs::read_dir(template).expect("the template can be listed") {
        let entry = listed.expect("the template can be listed");
        let _: u64 = fs::copy(entry.path(), directory.path().join(entry.file_name()))
            .expect("the template's files can be copied");
    }
    directory
}

/// A reader of `store`.
pub(crate) fn reader(store: &Store) -> Reader {
    store
        .reader()
        .expect("a reader opens")
        .expect("no other reader is open")
}

/// The mailbox that holds every message: the first of the account's, which has the only account.
pub(crate) fn mailbox_of(reader: &mut Reader) -> Id<Mailbox> {
    let account = reader
        .snapshot()
        .expect("a snapshot begins")
        .ids::<Account>(None, 1)
        .expect("the accounts can be read")
        .first()
        .copied()
        .expect("the fixture has an account");
    let view = ListView::new(
        MailboxFilter::new(account),
        MailboxSort::ServerOrderThenName,
    );
    reader
        .begin()
        .expect("a snapshot begins")
        .mailboxes(&view, 16)
        .expect("the mailboxes can be read")
        .first()
        .copied()
        .expect("the fixture has a mailbox")
}

/// The plain list of `mailbox`, oldest first.
pub(crate) const fn plain(mailbox: Id<Mailbox>) -> ListView<Message> {
    ListView::new(
        MessageFilter::new(mailbox, None),
        MessageSort::new(MessageSortKey::ReceivedAt, Direction::Ascending),
    )
}

/// A sink that tells a channel when the list's first diff has arrived, and takes everything else.
pub(crate) struct Told(pub(crate) mpsc::Sender<()>);

impl Sink<ListSent<Message>> for Told {
    fn offer(&mut self, item: ListSent<Message>) -> Result<(), ListSent<Message>> {
        // A benchmark that stopped listening has nothing more to hear.
        let _unheard = self.0.send(());
        drop(item);
        Ok(())
    }

    fn ended(&mut self, _fault: ViewFault) {}
}

/// `message` with the keyword `$flagged` given, or taken away when it had it.
pub(crate) fn flagged(message: &Message) -> Message {
    let flag = Keyword::typed("$flagged").expect("a known keyword");
    let mut keywords = message.keywords().clone();
    if !keywords.remove(&flag) {
        let _: bool = keywords.insert(flag);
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
    .expect("a stored message with one keyword changed is a message")
}

/// The identifier a benchmark gives its one view.
pub(crate) fn view_id() -> Id<ViewDefinition> {
    Id::from_raw(1).expect("one is an identifier")
}
