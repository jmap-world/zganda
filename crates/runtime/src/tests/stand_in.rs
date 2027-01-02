// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A stand-in for the store and a shell that shows nothing. Both write what they are asked to one
//! shared list, so that the order between them can be read from it.
//!
//! Every value here that locks or sends uses `shuttle`'s types, so a test uses them inside a
//! `shuttle` check.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};

use zganda_app::{
    Change, Client, Effect, Event, FindMailbox, Folder, ListAccounts, Model, WindowId,
};
use zganda_domain::diff::{AggregateDiff, ListDiff, Presence, RecordDiff, Reset};
use zganda_domain::entity::{Account, Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_domain::number::Count;
use zganda_domain::view::{
    AggregateDefinition, ListDefinition, ListView, RecordDefinition, ViewDefinition,
};
use zganda_kit::{Core, Input, Request};
use zganda_store::{OpenError, Sink, StoreError, ViewFault};

use crate::port::{ReadPort, StorePort, ViewsPort, every_page};
use crate::shell::Shell;
use crate::sync::{Arc, Mutex, mpsc};
use crate::view::{EagerSent, ListSent, Outlet, RecordSent, RowIds};

/// The identifier `raw`, of any kind.
pub(crate) fn id<K>(raw: u64) -> Id<K> {
    Id::from_raw(raw).unwrap()
}

/// The five kinds of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewKind {
    Messages,
    Mailboxes,
    Mailbox,
    Message,
    Count,
}

/// A view the stand-in was asked to open, by the opening of `kind`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Opened {
    pub(crate) kind: ViewKind,
    pub(crate) view: Id<ViewDefinition>,
    pub(crate) definition: ViewDefinition,
}

/// One thing the stand-in or the shell was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Call {
    /// The shell was asked for an outlet.
    OutletAsked(ViewKind, Id<ViewDefinition>),
    /// The shell's outlet took an item.
    Offered(ViewKind, Id<ViewDefinition>),
    /// The shell was given changes.
    Changed(Vec<Change>),
    /// The core's thread let go of the shell.
    ShellDropped,
    Opened(Opened),
    ViewClosed(Id<ViewDefinition>),
    FolderAsked(Option<WindowId>, Folder, PathBuf),
    RowsAsked(Id<ViewDefinition>, RowIds),
    AccountsRead,
    MailboxOfRole(Id<Account>, MailboxRole),
    /// The lookup thread let go of its reader.
    ReaderDropped,
    StoreClosed,
}

/// Every call, in order.
#[derive(Debug, Clone, Default)]
pub(crate) struct Log(Arc<Mutex<Vec<Call>>>);

impl Log {
    fn push(&self, call: Call) {
        self.0.lock().unwrap().push(call);
    }

    /// The calls so far.
    pub(crate) fn calls(&self) -> Vec<Call> {
        self.0.lock().unwrap().clone()
    }
}

/// Writes its call when it is dropped, and so when what holds it is. A field of this type leaves
/// its holder without a `Drop` of its own, so that a test can name some fields of a holder and take
/// the rest from a plain one.
pub(crate) struct Parting {
    log: Log,
    call: Call,
}

impl Drop for Parting {
    fn drop(&mut self) {
        self.log.push(self.call.clone());
    }
}

/// A sink the stand-in was given.
pub(crate) enum KeptSink {
    Messages(Box<dyn Sink<ListSent<Message>>>),
    Mailboxes(Box<dyn Sink<EagerSent<Mailbox>>>),
    Mailbox(Box<dyn Sink<RecordSent<Mailbox>>>),
    Message(Box<dyn Sink<RecordSent<Message>>>),
    Count(Box<dyn Sink<AggregateDiff>>),
}

impl KeptSink {
    /// Offers the sink one item of its kind, which it must take.
    pub(crate) fn offer_one(self) {
        let taken = match self {
            Self::Messages(mut sink) => sink.offer(ListSent::Rows(Vec::new())).is_ok(),
            Self::Mailboxes(mut sink) => {
                let diff = ListDiff::Reset(Reset::new(Vec::new()).unwrap());
                let rows = Vec::new();
                sink.offer(EagerSent { diff, rows }).is_ok()
            }
            Self::Mailbox(mut sink) => sink.offer(absent()).is_ok(),
            Self::Message(mut sink) => sink.offer(absent()).is_ok(),
            Self::Count(mut sink) => sink.offer(AggregateDiff::Reset(Count::new(0))).is_ok(),
        };
        assert!(taken, "the sink has room");
    }

    /// Tells the sink that its view ended with `fault`, then drops it, as the store does.
    pub(crate) fn end(self, fault: ViewFault) {
        match self {
            Self::Messages(mut sink) => sink.ended(fault),
            Self::Mailboxes(mut sink) => sink.ended(fault),
            Self::Mailbox(mut sink) => sink.ended(fault),
            Self::Message(mut sink) => sink.ended(fault),
            Self::Count(mut sink) => sink.ended(fault),
        }
    }
}

/// The first state of a record that does not exist.
const fn absent<K>() -> RecordSent<K> {
    RecordSent {
        diff: RecordDiff::Reset(Presence::Absent),
        entity: None,
    }
}

/// The sinks of the open views.
#[derive(Clone, Default)]
pub(crate) struct Sinks(Arc<Mutex<BTreeMap<Id<ViewDefinition>, KeptSink>>>);

impl Sinks {
    fn keep(&self, view: Id<ViewDefinition>, sink: KeptSink) {
        let before = self.0.lock().unwrap().insert(view, sink);
        assert!(before.is_none(), "a view is opened once");
    }

    /// Takes the sink of `view` out, so that it is used with the lock let go.
    pub(crate) fn take(&self, view: Id<ViewDefinition>) -> Option<KeptSink> {
        self.0.lock().unwrap().remove(&view)
    }
}

/// Stands for the store's views.
pub(crate) struct StandInViews {
    pub(crate) log: Log,
    pub(crate) sinks: Sinks,
    /// What every opening is refused with, if anything.
    pub(crate) refusal: Option<OpenError>,
}

impl StandInViews {
    fn open(&self, opened: Opened, sink: KeptSink) -> Result<(), OpenError> {
        let view = opened.view;
        self.log.push(Call::Opened(opened));
        if let Some(error) = self.refusal {
            return Err(error);
        }
        self.sinks.keep(view, sink);
        Ok(())
    }
}

impl ViewsPort for StandInViews {
    fn open_messages(
        &self,
        id: Id<ViewDefinition>,
        view: ListView<Message>,
        sink: Box<dyn Sink<ListSent<Message>>>,
    ) -> Result<(), OpenError> {
        let opened = Opened {
            kind: ViewKind::Messages,
            view: id,
            definition: ViewDefinition::List(ListDefinition::Messages(view)),
        };
        self.open(opened, KeptSink::Messages(sink))
    }

    fn open_mailboxes(
        &self,
        id: Id<ViewDefinition>,
        view: ListView<Mailbox>,
        sink: Box<dyn Sink<EagerSent<Mailbox>>>,
    ) -> Result<(), OpenError> {
        let opened = Opened {
            kind: ViewKind::Mailboxes,
            view: id,
            definition: ViewDefinition::List(ListDefinition::Mailboxes(view)),
        };
        self.open(opened, KeptSink::Mailboxes(sink))
    }

    fn open_mailbox(
        &self,
        id: Id<ViewDefinition>,
        mailbox: Id<Mailbox>,
        sink: Box<dyn Sink<RecordSent<Mailbox>>>,
    ) -> Result<(), OpenError> {
        let opened = Opened {
            kind: ViewKind::Mailbox,
            view: id,
            definition: ViewDefinition::Record(RecordDefinition::Mailbox(mailbox)),
        };
        self.open(opened, KeptSink::Mailbox(sink))
    }

    fn open_message(
        &self,
        id: Id<ViewDefinition>,
        message: Id<Message>,
        sink: Box<dyn Sink<RecordSent<Message>>>,
    ) -> Result<(), OpenError> {
        let opened = Opened {
            kind: ViewKind::Message,
            view: id,
            definition: ViewDefinition::Record(RecordDefinition::Message(message)),
        };
        self.open(opened, KeptSink::Message(sink))
    }

    fn open_count(
        &self,
        id: Id<ViewDefinition>,
        count: AggregateDefinition,
        sink: Box<dyn Sink<AggregateDiff>>,
    ) -> Result<(), OpenError> {
        let opened = Opened {
            kind: ViewKind::Count,
            view: id,
            definition: ViewDefinition::Aggregate(count),
        };
        self.open(opened, KeptSink::Count(sink))
    }

    fn close(&self, id: Id<ViewDefinition>) {
        self.log.push(Call::ViewClosed(id));
        drop(self.sinks.take(id));
    }

    fn rows(&self, id: Id<ViewDefinition>, ids: RowIds) -> Result<(), RowIds> {
        let closed = self.log.calls().contains(&Call::StoreClosed);
        self.log.push(Call::RowsAsked(id, ids.clone()));
        if closed { Err(ids) } else { Ok(()) }
    }
}

/// Stands for the store's reader. It gives its pages of accounts in turn.
pub(crate) struct StandInReader {
    pub(crate) log: Log,
    pub(crate) _parting: Parting,
    pub(crate) pages: Vec<Vec<Id<Account>>>,
    pub(crate) mailbox: Option<Id<Mailbox>>,
    /// What every read fails with, if anything.
    pub(crate) failure: Option<StoreError>,
}

impl StandInReader {
    /// A reader of a store that holds nothing.
    pub(crate) fn new(log: &Log) -> Self {
        Self {
            log: log.clone(),
            _parting: Parting {
                log: log.clone(),
                call: Call::ReaderDropped,
            },
            pages: Vec::new(),
            mailbox: None,
            failure: None,
        }
    }
}

impl ReadPort for StandInReader {
    fn accounts(&mut self) -> Result<Vec<Id<Account>>, StoreError> {
        self.log.push(Call::AccountsRead);
        let mut pages = VecDeque::from(self.pages.clone());
        let mut last = None;
        every_page(|after| {
            assert_eq!(after, last, "a page is asked for after the one before it");
            if let Some(error) = &self.failure {
                return Err(error.clone());
            }
            let page = pages.pop_front().unwrap_or_default();
            last = page.last().copied();
            Ok(page)
        })
    }

    fn mailbox_of_role(
        &mut self,
        account: Id<Account>,
        role: &MailboxRole,
    ) -> Result<Option<Id<Mailbox>>, StoreError> {
        self.log.push(Call::MailboxOfRole(account, role.clone()));
        self.failure.clone().map_or(Ok(self.mailbox), Err)
    }
}

/// Stands for the store, as what is closed.
pub(crate) struct StandInStore {
    pub(crate) log: Log,
}

impl StorePort for StandInStore {
    fn close(self: Box<Self>) -> Result<(), StoreError> {
        self.log.push(Call::StoreClosed);
        Ok(())
    }
}

/// A shell that writes down what it is asked and given.
pub(crate) struct RecordingShell {
    pub(crate) log: Log,
    pub(crate) _parting: Parting,
    /// Told each time the shell is given changes.
    pub(crate) told: Option<mpsc::Sender<()>>,
    /// Holds the core's thread in the first changes until something comes.
    pub(crate) hold: Option<mpsc::Receiver<()>>,
}

impl RecordingShell {
    /// A shell that tells nobody and holds nothing.
    pub(crate) fn new(log: &Log) -> Self {
        Self {
            log: log.clone(),
            _parting: Parting {
                log: log.clone(),
                call: Call::ShellDropped,
            },
            told: None,
            hold: None,
        }
    }

    fn outlet<T>(&self, kind: ViewKind, view: Id<ViewDefinition>) -> Box<dyn Outlet<T>> {
        self.log.push(Call::OutletAsked(kind, view));
        Box::new(RecordingOutlet {
            log: self.log.clone(),
            kind,
            view,
        })
    }
}

impl Shell for RecordingShell {
    fn changes(&mut self, changes: Vec<Change>) {
        self.log.push(Call::Changed(changes));
        if let Some(told) = &self.told {
            // A test that waits for the first changes only has gone on.
            let _: Option<()> = told.send(()).ok();
        }
        if let Some(hold) = self.hold.take() {
            hold.recv().unwrap();
        }
    }

    fn messages(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<ListSent<Message>>> {
        self.outlet(ViewKind::Messages, view)
    }

    fn mailboxes(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<EagerSent<Mailbox>>> {
        self.outlet(ViewKind::Mailboxes, view)
    }

    fn mailbox(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Mailbox>>> {
        self.outlet(ViewKind::Mailbox, view)
    }

    fn message(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Message>>> {
        self.outlet(ViewKind::Message, view)
    }

    fn count(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<AggregateDiff>> {
        self.outlet(ViewKind::Count, view)
    }

    fn open_folder(&mut self, window: Option<WindowId>, folder: Folder, path: &Path) {
        self.log
            .push(Call::FolderAsked(window, folder, path.to_owned()));
    }
}

/// An outlet that writes down that it took an item.
struct RecordingOutlet {
    log: Log,
    kind: ViewKind,
    view: Id<ViewDefinition>,
}

impl<T> Outlet<T> for RecordingOutlet {
    fn offer(&mut self, _item: T) -> Result<(), T> {
        self.log.push(Call::Offered(self.kind, self.view));
        Ok(())
    }
}

/// The effects `core` asks for on `input`. Only a driver makes a request, so the tests take theirs
/// from one.
fn effects(core: &mut Core<Client>, input: Input<Event>) -> Vec<Effect> {
    core.handle(input).effects
}

/// The core that has asked for the accounts, and its request.
fn asking_accounts() -> (Core<Client>, Request<ListAccounts>) {
    let (mut core, _first) = Core::new(Client, Model::default());
    let asked = effects(&mut core, Input::Event(Event::Started));
    let [Effect::ListAccounts(request)] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    (core, request.clone())
}

/// A request for the accounts.
pub(crate) fn list_accounts() -> Request<ListAccounts> {
    asking_accounts().1
}

/// A request for the inbox of `account`.
pub(crate) fn find_mailbox(account: Id<Account>) -> Request<FindMailbox> {
    let (mut core, accounts) = asking_accounts();
    let reply = accounts.resolve(Ok(vec![account]));
    let asked = effects(&mut core, Input::Reply(reply));
    let [Effect::FindMailbox(request)] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    request.clone()
}
