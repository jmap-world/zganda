// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Live views of the store: what opens and closes them, and the thread that keeps them current.

use core::fmt;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use zganda_domain::diff::AggregateDiff;
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::view::{AggregateDefinition, ListView, ViewDefinition};

use crate::bounds::{VIEWS_OPEN_MOST, VIEWS_QUEUE};
use crate::error::StoreError;
use crate::publish::{Subscription, Waker};
#[cfg(feature = "testing")]
use crate::reader::Ran;
use crate::reader::{IdList, Reader};
#[cfg(any(test, feature = "testing"))]
use crate::seq::Seq;
use crate::sync::atomic::{AtomicBool, Ordering};
use crate::sync::thread::{Builder, JoinHandle};
use crate::sync::{Arc, Mutex, MutexGuard, mpsc};
use crate::views::kept::{Mark, Tuning};
use crate::views::sent::{EagerSent, ListSent, OpenError, RecordSent};
use crate::views::sink::Sink;
use crate::views::thread::{Opening, Request};

#[doc(hidden)]
pub mod compare;
#[doc(hidden)]
pub mod edit;
pub(crate) mod kept;
pub(crate) mod place;
pub(crate) mod sent;
pub(crate) mod sink;
#[doc(hidden)]
pub mod source;
mod thread;

/// The name of the thread that keeps the views current, as debuggers and crash reports show it.
const VIEWS_THREAD: &str = "zganda-store-views";

/// Why a poisoned lock stops the program: the register is locked for one look and one change.
const POISONED: &str = "the register's lock is held only to look up, enter or remove a mark";

/// The identifiers that are taken, and whether the store still takes openings.
///
/// Every handle shares it, so it outlives the store and the views thread.
#[derive(Default)]
struct Registered {
    /// Each taken identifier with the mark that closes its view.
    ///
    /// An identifier stays here until its owner closes it, also when its view has ended with a
    /// fault, so this may hold identifiers the views thread no longer has. The marks are set
    /// under the register's lock: an identifier can be entered again only once the earlier
    /// view's mark is set, so the thread never holds two views of one identifier that are both
    /// open.
    marks: BTreeMap<Id<ViewDefinition>, Mark>,
    /// Set when the store stops the views thread, and never cleared. An opening reads it before
    /// the identifiers: what was open when the store closed must not decide its answer.
    closed: bool,
}

/// What every handle shares, under one lock.
type Register = Mutex<Registered>;

/// A handle that opens and closes views and asks for their rows. Handles are cheap to clone, and
/// one held after the store is closed answers that it is closed.
///
/// An identifier names a view from its opening until [`Views::close`]. The caller chooses it, and
/// best uses none twice.
#[derive(Clone)]
pub struct Views {
    requests: mpsc::SyncSender<Request>,
    waker: Waker,
    register: Arc<Register>,
    /// The statements the views thread has run.
    #[cfg(feature = "testing")]
    ran: Ran,
}

/// Written by hand so that it shows no more than what the value is: the register may hold a
/// thousand identifiers.
impl fmt::Debug for Views {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Views").finish_non_exhaustive()
    }
}

impl Views {
    /// Opens a list of messages under `id`.
    ///
    /// The sink is sent the list's identifiers first, as a reset, and then each change. Rows are
    /// sent when [`Views::rows`] asks for them.
    ///
    /// This and the other openings return once the request is queued. They wait for room in the
    /// queue, for as long as a sink that has no room holds the views thread. What the view is,
    /// or the fault that ended it, reaches the sink afterwards. A sink is told nothing when the
    /// store is closed: it is dropped.
    ///
    /// # Errors
    ///
    /// [`OpenError::AlreadyOpen`] when `id` is taken, [`OpenError::TooManyViews`] when
    /// [`VIEWS_OPEN_MOST`] identifiers are, and [`OpenError::Closed`] once the store is closed.
    pub fn open_messages(
        &self,
        id: Id<ViewDefinition>,
        view: ListView<Message>,
        sink: Box<dyn Sink<ListSent<Message>>>,
    ) -> Result<(), OpenError> {
        self.open(id, Opening::Messages(view, sink))
    }

    /// Opens the list of an account's mailboxes under `id`. Each diff carries the rows it names.
    ///
    /// # Errors
    ///
    /// As [`Views::open_messages`].
    pub fn open_mailboxes(
        &self,
        id: Id<ViewDefinition>,
        view: ListView<Mailbox>,
        sink: Box<dyn Sink<EagerSent<Mailbox>>>,
    ) -> Result<(), OpenError> {
        self.open(id, Opening::Mailboxes(view, sink))
    }

    /// Opens the record of a mailbox under `id`. The mailbox need not exist.
    ///
    /// # Errors
    ///
    /// As [`Views::open_messages`].
    pub fn open_mailbox(
        &self,
        id: Id<ViewDefinition>,
        mailbox: Id<Mailbox>,
        sink: Box<dyn Sink<RecordSent<Mailbox>>>,
    ) -> Result<(), OpenError> {
        self.open(id, Opening::Mailbox(mailbox, sink))
    }

    /// Opens the record of a message under `id`. The message need not exist.
    ///
    /// # Errors
    ///
    /// As [`Views::open_messages`].
    pub fn open_message(
        &self,
        id: Id<ViewDefinition>,
        message: Id<Message>,
        sink: Box<dyn Sink<RecordSent<Message>>>,
    ) -> Result<(), OpenError> {
        self.open(id, Opening::Message(message, sink))
    }

    /// Opens the figure `count` under `id`.
    ///
    /// # Errors
    ///
    /// As [`Views::open_messages`].
    pub fn open_count(
        &self,
        id: Id<ViewDefinition>,
        count: AggregateDefinition,
        sink: Box<dyn Sink<AggregateDiff>>,
    ) -> Result<(), OpenError> {
        self.open(id, Opening::Count(count, sink))
    }

    /// Enters `id` in the register, then queues the opening with the register unlocked, since the
    /// queue may have no room until a view is closed.
    fn open(&self, id: Id<ViewDefinition>, opening: Opening) -> Result<(), OpenError> {
        let mark = Mark::default();
        {
            let mut register = self.registered();
            if register.closed {
                return Err(OpenError::Closed);
            }
            let full = register.marks.len() >= VIEWS_OPEN_MOST;
            match register.marks.entry(id) {
                Entry::Occupied(_) => return Err(OpenError::AlreadyOpen),
                Entry::Vacant(_) if full => return Err(OpenError::TooManyViews),
                Entry::Vacant(free) => {
                    let _: &mut Mark = free.insert(Mark::clone(&mark));
                }
            }
        }
        let request = Request::Open(id, opening, Mark::clone(&mark));
        if self.requests.send(request).is_err() {
            let mut register = self.registered();
            // Another caller may have closed the identifier and entered it again since.
            if register
                .marks
                .get(&id)
                .is_some_and(|entered| Arc::ptr_eq(entered, &mark))
            {
                drop(register.marks.remove(&id));
            }
            drop(register);
            return Err(OpenError::Closed);
        }
        self.waker.nudge();
        Ok(())
    }

    /// Closes the view of `id` and frees the identifier. It does nothing for an identifier that
    /// is not open.
    ///
    /// It sends nothing through the queue, so it returns whatever the queue holds. Once it
    /// returns, the view's sink is offered at most the one item then on its way; the views thread
    /// drops the view and the sink soon after.
    pub fn close(&self, id: Id<ViewDefinition>) {
        let mut register = self.registered();
        let Some(mark) = register.marks.remove(&id) else {
            return;
        };
        // The mark is set before the lock is let go, so before the identifier can be entered
        // again.
        mark.store(true, Ordering::SeqCst);
        drop(register);
        self.waker.nudge();
    }

    /// Asks for the rows of `ids` in the message list `id`. Those that exist are sent to its
    /// sink, in the order asked, after everything sent before. They are as of the last change
    /// sent or a later commit. Nothing is sent for an identifier that is not open, nor for a view
    /// of another kind.
    ///
    /// It waits for nothing and takes no lock, so a thread that must not wait may call it.
    ///
    /// A request names only the identifier: one that is read after the view was closed and
    /// another opened under the same identifier is answered to the new view. So a caller opens
    /// an identifier again only when no such request can be on its way.
    ///
    /// # Errors
    ///
    /// Gives `ids` back when the queue is full, or the store is closed.
    pub fn rows(
        &self,
        id: Id<ViewDefinition>,
        ids: IdList<Message>,
    ) -> Result<(), IdList<Message>> {
        match self.requests.try_send(Request::Rows(id, ids)) {
            Ok(()) => {
                self.waker.nudge();
                Ok(())
            }
            Err(mpsc::TrySendError::Full(request) | mpsc::TrySendError::Disconnected(request)) => {
                let Request::Rows(_, back) = request else {
                    unreachable!("the request that comes back is the one that was sent")
                };
                Err(back)
            }
        }
    }

    /// Waits until every open view is true at the commit `seq` or a later one, and everything
    /// made has been taken by its sink.
    ///
    /// # Errors
    ///
    /// [`StoreError::Closed`] when the store is closed first.
    #[cfg(any(test, feature = "testing"))]
    pub fn settle(&self, seq: Seq) -> Result<(), StoreError> {
        let (reply_to, reply) = mpsc::sync_channel(1);
        self.requests
            .send(Request::Settle(seq, reply_to))
            .map_err(|_unsent| StoreError::Closed)?;
        self.waker.nudge();
        reply.recv().map_err(|_ended| StoreError::Closed)
    }

    /// Holds the views thread until the value returned is dropped. It returns once the thread is
    /// held, or the store is closed. Closing the store waits for the value to be dropped.
    #[cfg(any(test, feature = "testing"))]
    #[must_use]
    pub fn stall(&self) -> Stalled {
        let (held, release) = mpsc::sync_channel(1);
        let (entered, told) = mpsc::sync_channel(1);
        // Once the store is closed there is no thread to hold: the send and the wait both fail.
        drop(self.requests.send(Request::Stall { entered, release }));
        self.waker.nudge();
        let _: Option<()> = told.recv().ok();
        Stalled { _held: held }
    }

    /// How many times the views thread has run each statement, by the statement's name.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn statements(&self) -> BTreeMap<&'static str, u64> {
        self.ran
            .lock()
            .expect("a count of statements does not panic")
            .clone()
    }

    /// The register, locked.
    fn registered(&self) -> MutexGuard<'_, Registered> {
        self.register.lock().expect(POISONED)
    }
}

/// Holds the views thread until it is dropped.
#[cfg(any(test, feature = "testing"))]
#[derive(Debug)]
pub struct Stalled {
    _held: mpsc::SyncSender<()>,
}

/// The views thread, as the store that owns it holds it.
#[derive(Debug)]
pub(crate) struct Running {
    views: Views,
    stopping: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Running {
    /// Starts the thread, which reads through `reader` and is told of commits by `subscription`.
    pub(crate) fn start(
        reader: Reader,
        subscription: Subscription,
        tuning: Tuning,
    ) -> Result<Self, StoreError> {
        #[cfg(feature = "testing")]
        let ran = reader.count_statements();
        let (requests, queued) = mpsc::sync_channel(VIEWS_QUEUE);
        let (ready, woken) = mpsc::sync_channel(1);
        let stopping = Arc::new(AtomicBool::new(false));
        let thread = Builder::new()
            .name(VIEWS_THREAD.to_owned())
            .spawn({
                let told = Arc::clone(&stopping);
                move || thread::run(reader, &queued, subscription, &ready, &told, tuning)
            })
            .map_err(|error| StoreError::of_io(&error))?;
        let waker = woken.recv().map_err(|_ended| StoreError::Closed)?;
        Ok(Self {
            views: Views {
                requests,
                waker,
                register: Arc::default(),
                #[cfg(feature = "testing")]
                ran,
            },
            stopping,
            thread,
        })
    }

    /// A handle on the views.
    pub(crate) fn views(&self) -> Views {
        self.views.clone()
    }

    /// Stops the thread and waits for it. The thread reads the flag between two requests, two
    /// views and two rounds of offers, so neither a full queue nor a sink with no room holds it.
    /// Its end drops the queue, which frees every caller that waits for room there.
    pub(crate) fn stop(self) {
        // Set under the register's lock, so an opening either entered its identifier before
        // this, and finds the queue gone, or reads the flag.
        self.views.registered().closed = true;
        self.stopping.store(true, Ordering::SeqCst);
        self.views.waker.nudge();
        self.thread
            .join()
            .expect("a panic on the views thread ends the program, so the thread returns");
    }
}

#[cfg(test)]
mod tests {
    use std::{iter, mem};

    use zganda_domain::entity::{Account, AccountParts, MailboxParts, Subscription as Subscribed};
    use zganda_domain::kind::Kind;
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::SortOrder;
    use zganda_domain::server_ref::ServerRef;
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::{AccountName, MailboxName};
    use zganda_domain::view::{MailboxFilter, MailboxSort};

    use super::*;
    use crate::assign::AssignList;
    use crate::batch::{Batch, Operation};
    use crate::db::Db;
    use crate::file::FILE_NAME;
    use crate::row::fixture::id;
    use crate::store::Store;
    use crate::views::sent::{RowFault, ViewFault};

    /// A sink that keeps everything.
    struct Keeping<T>(Arc<Mutex<Vec<T>>>);

    impl<T: Send> Sink<T> for Keeping<T> {
        fn offer(&mut self, item: T) -> Result<(), T> {
            self.0.lock().unwrap().push(item);
            Ok(())
        }

        fn ended(&mut self, fault: ViewFault) {
            panic!("the view ended: {fault:?}");
        }
    }

    fn mailbox(raw: u64, account: Id<Account>) -> Mailbox {
        Mailbox::new(MailboxParts {
            id: id(raw),
            account,
            parent: None,
            name: MailboxName::typed("m").unwrap(),
            role: None,
            sort_order: SortOrder::new(0),
            rights: MailboxRights::empty(),
            subscription: Subscribed::Unsubscribed,
        })
        .unwrap()
    }

    #[test]
    fn an_unreadable_row_fails_alone() {
        shuttle::check_random(
            || {
                let directory = tempfile::tempdir().unwrap();
                let (store, _opened) = Store::open(directory.path()).unwrap();
                let writer = store.writer();
                let account = writer.assign_account().unwrap();
                let named = Account::new(AccountParts {
                    id: account,
                    name: AccountName::typed("a").unwrap(),
                    services: Services::only(Service::MailStore),
                })
                .unwrap();
                let references =
                    ["1", "2", "3"].map(|text| ServerRef::from_bytes(text.as_bytes()).unwrap());
                let ids: Vec<Id<Mailbox>> = writer
                    .assign(account, &AssignList::new(references.to_vec()).unwrap())
                    .unwrap();
                let numbers: Vec<u64> = ids.iter().map(|id| id.get().get()).collect();
                assert_eq!(numbers, [1, 2, 3], "the script below names the second");
                let puts = iter::once(Operation::PutAccount(named))
                    .chain(
                        numbers
                            .iter()
                            .map(|&raw| Operation::PutMailbox(mailbox(raw, account))),
                    )
                    .collect();
                let stored = writer
                    .commit(Batch::new(puts, Vec::new()).unwrap())
                    .unwrap()
                    .seq;
                let by_hand = Db::open_writer(&directory.path().join(FILE_NAME)).unwrap();
                by_hand
                    .run_script("UPDATE mailbox SET role = hex(zeroblob(150)) WHERE id = 2")
                    .unwrap();
                drop(by_hand);

                let views = store.views().unwrap();
                let list = Arc::new(Mutex::new(Vec::new()));
                let view = ListView::new(
                    MailboxFilter::new(account),
                    MailboxSort::ServerOrderThenName,
                );
                views
                    .open_mailboxes(id(1), view, Box::new(Keeping(Arc::clone(&list))))
                    .unwrap();
                let record = Arc::new(Mutex::new(Vec::new()));
                views
                    .open_mailbox(id(2), id(2), Box::new(Keeping(Arc::clone(&record))))
                    .unwrap();
                views.settle(stored).unwrap();

                let fault = RowFault {
                    kind: Kind::Mailbox,
                    id: 2,
                };
                let sent: Vec<EagerSent<Mailbox>> = mem::take(&mut *list.lock().unwrap());
                let rows: Vec<_> = sent.into_iter().flat_map(|diff| diff.rows).collect();
                assert_eq!(
                    rows,
                    [
                        (id(1), Ok(mailbox(1, account))),
                        (id(2), Err(fault)),
                        (id(3), Ok(mailbox(3, account))),
                    ],
                    "the list goes on round the damaged row"
                );
                let alone: Vec<RecordSent<Mailbox>> = mem::take(&mut *record.lock().unwrap());
                let entities: Vec<_> = alone.into_iter().map(|told| told.entity).collect();
                assert_eq!(entities, [Some(Err(fault))], "the record tells its fault");
                store.close().unwrap();
            },
            1,
        );
    }
}
