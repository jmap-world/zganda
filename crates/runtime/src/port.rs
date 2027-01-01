// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the runtime asks of the store, as traits that the store's types implement.
//!
//! The scheduler of this crate's unit tests runs only this crate's threads and channels, and the
//! store's are the standard library's, so those tests put a stand-in behind these traits.

use zganda_domain::diff::AggregateDiff;
use zganda_domain::entity::{Account, Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_domain::view::{AggregateDefinition, ListView, ViewDefinition};
use zganda_store::{
    EagerSent, ListSent, OpenError, Reader, RecordSent, Sink, Store, StoreError, Views,
};

#[cfg(feature = "testing")]
use crate::testing::Hooks;
use crate::view::RowIds;

/// The live views, with the signatures and the promises of [`Views`]. Only `rows` may be called on
/// a thread that must not wait.
pub(crate) trait ViewsPort: Send + Sync {
    /// Opens a list of messages.
    fn open_messages(
        &self,
        id: Id<ViewDefinition>,
        view: ListView<Message>,
        sink: Box<dyn Sink<ListSent<Message>>>,
    ) -> Result<(), OpenError>;

    /// Opens the list of an account's mailboxes.
    fn open_mailboxes(
        &self,
        id: Id<ViewDefinition>,
        view: ListView<Mailbox>,
        sink: Box<dyn Sink<EagerSent<Mailbox>>>,
    ) -> Result<(), OpenError>;

    /// Opens the record of a mailbox.
    fn open_mailbox(
        &self,
        id: Id<ViewDefinition>,
        mailbox: Id<Mailbox>,
        sink: Box<dyn Sink<RecordSent<Mailbox>>>,
    ) -> Result<(), OpenError>;

    /// Opens the record of a message.
    fn open_message(
        &self,
        id: Id<ViewDefinition>,
        message: Id<Message>,
        sink: Box<dyn Sink<RecordSent<Message>>>,
    ) -> Result<(), OpenError>;

    /// Opens a figure.
    fn open_count(
        &self,
        id: Id<ViewDefinition>,
        count: AggregateDefinition,
        sink: Box<dyn Sink<AggregateDiff>>,
    ) -> Result<(), OpenError>;

    /// Closes a view.
    fn close(&self, id: Id<ViewDefinition>);

    /// Asks for rows of a message list, and gives the identifiers back when there is no room now.
    fn rows(&self, id: Id<ViewDefinition>, ids: RowIds) -> Result<(), RowIds>;
}

impl ViewsPort for Views {
    fn open_messages(
        &self,
        id: Id<ViewDefinition>,
        view: ListView<Message>,
        sink: Box<dyn Sink<ListSent<Message>>>,
    ) -> Result<(), OpenError> {
        Self::open_messages(self, id, view, sink)
    }

    fn open_mailboxes(
        &self,
        id: Id<ViewDefinition>,
        view: ListView<Mailbox>,
        sink: Box<dyn Sink<EagerSent<Mailbox>>>,
    ) -> Result<(), OpenError> {
        Self::open_mailboxes(self, id, view, sink)
    }

    fn open_mailbox(
        &self,
        id: Id<ViewDefinition>,
        mailbox: Id<Mailbox>,
        sink: Box<dyn Sink<RecordSent<Mailbox>>>,
    ) -> Result<(), OpenError> {
        Self::open_mailbox(self, id, mailbox, sink)
    }

    fn open_message(
        &self,
        id: Id<ViewDefinition>,
        message: Id<Message>,
        sink: Box<dyn Sink<RecordSent<Message>>>,
    ) -> Result<(), OpenError> {
        Self::open_message(self, id, message, sink)
    }

    fn open_count(
        &self,
        id: Id<ViewDefinition>,
        count: AggregateDefinition,
        sink: Box<dyn Sink<AggregateDiff>>,
    ) -> Result<(), OpenError> {
        Self::open_count(self, id, count, sink)
    }

    fn close(&self, id: Id<ViewDefinition>) {
        Self::close(self, id);
    }

    fn rows(&self, id: Id<ViewDefinition>, ids: RowIds) -> Result<(), RowIds> {
        Self::rows(self, id, ids)
    }
}

/// The reads that answer the core's questions. Each reads one committed state.
pub(crate) trait ReadPort: Send {
    /// Every account, in the order of their identifiers.
    fn accounts(&mut self) -> Result<Vec<Id<Account>>, StoreError>;

    /// The first mailbox of `account` that has `role`, in the order a mailbox list shows them.
    fn mailbox_of_role(
        &mut self,
        account: Id<Account>,
        role: &MailboxRole,
    ) -> Result<Option<Id<Mailbox>>, StoreError>;
}

impl ReadPort for Reader {
    fn accounts(&mut self) -> Result<Vec<Id<Account>>, StoreError> {
        let snapshot = self.snapshot()?;
        // The store lowers the number asked for to the most that one page holds.
        every_page(|after| snapshot.ids::<Account>(after, u16::MAX))
    }

    fn mailbox_of_role(
        &mut self,
        account: Id<Account>,
        role: &MailboxRole,
    ) -> Result<Option<Id<Mailbox>>, StoreError> {
        self.snapshot()?.mailbox_of_role(account, role)
    }
}

/// The identifiers of every page that `page` gives, which is asked for what comes after the last
/// identifier it gave until a page is empty.
pub(crate) fn every_page<K>(
    mut page: impl FnMut(Option<Id<K>>) -> Result<Vec<Id<K>>, StoreError>,
) -> Result<Vec<Id<K>>, StoreError> {
    let mut all = Vec::new();
    loop {
        let next = page(all.last().copied())?;
        if next.is_empty() {
            return Ok(all);
        }
        all.extend(next);
    }
}

/// The store, as what ends it.
pub(crate) trait StorePort: Send {
    /// Ends the store's threads and closes its file.
    fn close(self: Box<Self>) -> Result<(), StoreError>;

    /// What a handle's testing methods reach the store through: nothing, unless the store is a
    /// real one.
    #[cfg(feature = "testing")]
    fn hooks(&self) -> Option<Hooks> {
        None
    }
}

impl StorePort for Store {
    fn close(self: Box<Self>) -> Result<(), StoreError> {
        Self::close(*self)
    }

    #[cfg(feature = "testing")]
    fn hooks(&self) -> Option<Hooks> {
        let views = self
            .views()
            .expect("the views thread was started with the runtime");
        Some(Hooks {
            writer: self.writer(),
            views,
        })
    }
}
