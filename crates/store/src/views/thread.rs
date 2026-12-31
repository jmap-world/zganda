// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The views thread's loop: it opens and closes views, takes what the writer published and brings
//! every open view up to date, and answers requests for rows.
//!
//! The loop knows nothing of SQL. What it reads is given to it as a [`Source`], so that tests run
//! the loop and its callers under many orders of their threads over a model.
//!
//! One thread does everything, so what a view sends leaves in the order it was made. Two rules
//! keep that true while a sink has no room:
//!
//! - No snapshot is open while the thread waits for a sink. Items are offered inside the
//!   snapshot without waiting; what a sink has no room for is kept, the snapshot ends, and only
//!   then does the thread offer again, with a short sleep between rounds.
//! - Nothing is begun while something is kept: no request is done and nothing is taken from the
//!   slot until every kept item has been taken or its view dropped. So no item passes a kept one,
//!   and a view keeps the items of one piece of work at most.

use core::fmt;
use core::ops::ControlFlow;
use core::time::Duration;

use zganda_domain::diff::AggregateDiff;
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::view::{
    AggregateDefinition, ListDefinition, ListView, RecordDefinition, ViewDefinition,
};

use crate::bounds::{SINK_RETRY_MS, VIEWS_QUEUE};
use crate::error::StoreError;
use crate::publish::{Changed, Subscription, Waker, Woken};
use crate::reader::IdList;
use crate::seq::Seq;
use crate::sync::atomic::{AtomicBool, Ordering};
use crate::sync::{mpsc, pause};
use crate::views::kept::{
    Counted, List, Live, Mark, Port, Record, Room, Tuning, concerns, fault_of, rows_most,
};
use crate::views::sent::{EagerSent, ListSent, RecordSent, ViewFault};
use crate::views::sink::Sink;
use crate::views::source::{Frame as _, Source};

/// What a view is opened on, with the sink it sends to.
pub(crate) enum Opening {
    /// The rows of a mailbox, lazily.
    Messages(ListView<Message>, Box<dyn Sink<ListSent<Message>>>),
    /// The mailboxes of an account, whole.
    Mailboxes(ListView<Mailbox>, Box<dyn Sink<EagerSent<Mailbox>>>),
    /// One mailbox.
    Mailbox(Id<Mailbox>, Box<dyn Sink<RecordSent<Mailbox>>>),
    /// One message.
    Message(Id<Message>, Box<dyn Sink<RecordSent<Message>>>),
    /// A number of messages.
    Count(AggregateDefinition, Box<dyn Sink<AggregateDiff>>),
}

/// Written by hand so that it shows the kind of view and no more.
impl fmt::Debug for Opening {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Messages(..) => "Opening::Messages",
            Self::Mailboxes(..) => "Opening::Mailboxes",
            Self::Mailbox(..) => "Opening::Mailbox",
            Self::Message(..) => "Opening::Message",
            Self::Count(..) => "Opening::Count",
        })
    }
}

/// What a caller asks of the views thread.
pub(crate) enum Request {
    /// Opens a view under an identifier. The mark is set by the view's owner when it closes it.
    Open(Id<ViewDefinition>, Opening, Mark),
    /// Asks for the rows of some identifiers of a view.
    Rows(Id<ViewDefinition>, IdList<Message>),
    /// Answers once every view has been brought up to the commit `Seq` or a later one and
    /// everything made has been taken.
    #[cfg(any(test, feature = "testing"))]
    Settle(Seq, mpsc::SyncSender<()>),
    /// Answers through `entered`, then holds the thread until the sender of `release` is dropped,
    /// so that commits coalesce in the slot.
    #[cfg(any(test, feature = "testing"))]
    Stall {
        /// Told that the thread is held.
        entered: mpsc::SyncSender<()>,
        /// Ends the hold when its sender is dropped.
        release: mpsc::Receiver<()>,
    },
}

/// Written by hand so that it shows the request's kind and the view it names, never identifiers
/// asked for or a sink.
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(id, opening, _mark) => {
                f.debug_tuple("Open").field(id).field(opening).finish()
            }
            Self::Rows(id, ids) => f
                .debug_struct("Rows")
                .field("view", id)
                .field("count", &ids.as_slice().len())
                .finish(),
            #[cfg(any(test, feature = "testing"))]
            Self::Settle(seq, _reply) => f.debug_tuple("Settle").field(seq).finish(),
            #[cfg(any(test, feature = "testing"))]
            Self::Stall {
                entered: _,
                release: _,
            } => f.write_str("Stall"),
        }
    }
}

/// What the loop reports about itself, so that a test sees what no sink shows. Every method does
/// nothing unless a test gives its own.
pub(crate) trait Probe {
    /// The views were brought up to date: they were true at `applied` (none when no view was
    /// open), the snapshot saw `frame`, and `changed` was taken from the slot.
    fn brought_up(&mut self, _applied: Option<Seq>, _frame: Seq, _changed: &Changed) {}

    /// No view keeps more than `longest` items.
    fn kept(&mut self, _longest: usize) {}

    /// The thread woke and began a turn.
    fn turn(&mut self) {}

    /// The thread did one request.
    fn served(&mut self) {}
}

/// The probe that sees nothing.
struct Blind;

impl Probe for Blind {}

/// An open view.
struct View {
    id: Id<ViewDefinition>,
    mark: Mark,
    /// What the view shows, as the domain says it, for deciding what a change asks of it.
    definition: ViewDefinition,
    live: Live,
}

impl View {
    /// The view `opening` asks for, which holds nothing until it is first read.
    fn new(id: Id<ViewDefinition>, opening: Opening, mark: Mark) -> Self {
        let (definition, live) = match opening {
            Opening::Messages(view, sink) => {
                let list = ListDefinition::Messages(view.clone());
                let live = Live::Messages(List::new(view, rows_most(&list), port(sink, &mark)));
                (ViewDefinition::List(list), live)
            }
            Opening::Mailboxes(view, sink) => {
                let list = ListDefinition::Mailboxes(view.clone());
                let live = Live::Mailboxes(List::new(view, rows_most(&list), port(sink, &mark)));
                (ViewDefinition::List(list), live)
            }
            Opening::Mailbox(entity, sink) => (
                ViewDefinition::Record(RecordDefinition::Mailbox(entity)),
                Live::Mailbox(Record::new(entity, port(sink, &mark))),
            ),
            Opening::Message(entity, sink) => (
                ViewDefinition::Record(RecordDefinition::Message(entity)),
                Live::Message(Record::new(entity, port(sink, &mark))),
            ),
            Opening::Count(aggregate, sink) => (
                ViewDefinition::Aggregate(aggregate.clone()),
                Live::Count(Counted::new(aggregate, port(sink, &mark))),
            ),
        };
        Self {
            id,
            mark,
            definition,
            live,
        }
    }

    fn marked(&self) -> bool {
        self.mark.load(Ordering::SeqCst)
    }

    /// Tells the sink the view ended, unless its owner closed it.
    fn end(mut self, fault: ViewFault) {
        if !self.marked() {
            self.live.port_mut().ended(fault);
        }
    }
}

/// The port to `sink` of the view `mark` closes.
fn port<T>(sink: Box<dyn Sink<T>>, mark: &Mark) -> Port<T> {
    Port::new(sink, Mark::clone(mark))
}

/// What a turn found in the queue.
enum Drained {
    /// Nothing is left.
    Empty,
    /// The turn stopped with requests possibly left.
    More,
    /// Every sender is gone.
    Gone,
}

/// The loop's state.
struct Turns<'a, S, P> {
    source: S,
    subscription: Subscription,
    waker: Waker,
    stopping: &'a AtomicBool,
    tuning: Tuning,
    probe: &'a mut P,
    views: Vec<View>,
    /// The commit the open views are true at, while there is one.
    applied: Option<Seq>,
    #[cfg(any(test, feature = "testing"))]
    settles: Vec<(Seq, mpsc::SyncSender<()>)>,
}

impl<S: Source, P: Probe> Turns<'_, S, P> {
    fn stopping(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }

    fn any_kept(&self) -> bool {
        self.views
            .iter()
            .any(|view| view.live.port().kept_len() > 0)
    }

    fn report_kept(&mut self) {
        let longest = self
            .views
            .iter()
            .map(|view| view.live.port().kept_len())
            .max()
            .unwrap_or(0);
        self.probe.kept(longest);
    }

    fn serve(&mut self, requests: &mpsc::Receiver<Request>) {
        loop {
            if self.stopping() {
                return;
            }
            match self.subscription.wait_any() {
                Woken::Closed => return,
                Woken::Published | Woken::Nudged => {}
            }
            self.probe.turn();
            self.views.retain(|view| !view.marked());
            match self.requests(requests) {
                ControlFlow::Break(()) | ControlFlow::Continue(Drained::Gone) => return,
                ControlFlow::Continue(Drained::More) => self.waker.nudge(),
                ControlFlow::Continue(Drained::Empty) => {}
            }
            self.report_kept();
            // What a request left kept is taken before the publication is looked at, in this
            // turn and not the next: a turn that left the publication for later would read
            // another request first, and requests that keep coming, each with an answer its
            // sink refuses once, would hold every commit back.
            if !self.hand_over() {
                return;
            }
            let caught_up = if self.views.is_empty() {
                self.subscription.discard();
                self.applied = None;
                ControlFlow::Continue(())
            } else if self.subscription.has_news() {
                self.advance(None)
            } else {
                ControlFlow::Continue(())
            };
            if caught_up.is_break() {
                return;
            }
            self.report_kept();
            if !self.hand_over() {
                return;
            }
            #[cfg(any(test, feature = "testing"))]
            self.answer_settles();
        }
    }

    /// Does requests until one leaves an item kept, the turn's share is done or the queue is
    /// empty.
    fn requests(&mut self, requests: &mpsc::Receiver<Request>) -> ControlFlow<(), Drained> {
        for _ in 0..VIEWS_QUEUE {
            if self.stopping() {
                return ControlFlow::Break(());
            }
            match requests.try_recv() {
                Ok(request) => {
                    self.request(request)?;
                    self.probe.served();
                    if self.any_kept() {
                        return ControlFlow::Continue(Drained::More);
                    }
                }
                Err(mpsc::TryRecvError::Empty) => return ControlFlow::Continue(Drained::Empty),
                Err(mpsc::TryRecvError::Disconnected) => {
                    return ControlFlow::Continue(Drained::Gone);
                }
            }
        }
        ControlFlow::Continue(Drained::More)
    }

    fn request(&mut self, request: Request) -> ControlFlow<()> {
        match request {
            Request::Open(id, opening, mark) => self.open(id, opening, mark),
            Request::Rows(id, ids) => {
                self.rows(id, &ids);
                ControlFlow::Continue(())
            }
            #[cfg(any(test, feature = "testing"))]
            Request::Settle(seq, reply) => {
                self.settles.push((seq, reply));
                ControlFlow::Continue(())
            }
            #[cfg(any(test, feature = "testing"))]
            Request::Stall { entered, release } => {
                // A caller that does not wait to be told has dropped its receiver.
                let _unheard = entered.send(());
                // The test lets go by dropping its sender, which ends the wait with an error.
                let _released = release.recv();
                ControlFlow::Continue(())
            }
        }
    }

    /// Answers the waiting `Settle`s whose commit every view has reached.
    #[cfg(any(test, feature = "testing"))]
    fn answer_settles(&mut self) {
        let applied = self.applied;
        let idle = self.views.is_empty();
        self.settles.retain(|(seq, reply)| {
            let reached = idle || applied.is_some_and(|at| at >= *seq);
            if reached {
                // A caller that stopped waiting has dropped its receiver.
                let _unheard = reply.send(());
            }
            !reached
        });
    }

    // Not inlined, so that the instruction-count benchmark finds the function by its symbol and
    // counts from its entry to its return, as it does for the writer's `apply`.
    #[inline(never)]
    fn open(&mut self, id: Id<ViewDefinition>, opening: Opening, mark: Mark) -> ControlFlow<()> {
        // The mark is read before the views held are looked at: a view closed before its opening
        // is read may come after a later opening of the same identifier, and must not touch it.
        if mark.load(Ordering::SeqCst) {
            return ControlFlow::Continue(());
        }
        self.views.retain(|view| !view.marked());
        assert!(
            self.views.iter().all(|view| view.id != id),
            "a view is held unmarked under an identifier that is opened again"
        );
        self.advance(Some(View::new(id, opening, mark)))
    }

    /// Answers a request for rows from a snapshot of its own, which ends before anything is
    /// offered. A view that is closed, or that answers no such request, does nothing.
    fn rows(&mut self, id: Id<ViewDefinition>, ids: &IdList<Message>) {
        let Some(index) = self
            .views
            .iter()
            .position(|view| view.id == id && !view.marked())
        else {
            return;
        };
        let Some(port) = self
            .views
            .get_mut(index)
            .and_then(|view| view.live.rows_port())
        else {
            return;
        };
        let read = self.source.begin().and_then(|frame| {
            let rows = frame.get_many(ids);
            drop(frame);
            rows
        });
        match read {
            Ok(rows) => port.offer(ListSent::Rows(rows)),
            Err(error) => self.views.remove(index).end(fault_of(&error)),
        }
    }

    /// Takes what the writer published in a snapshot that sees exactly the commit taken up to,
    /// and has each view the changes concern read and offer what it will send, with `new` read
    /// for the first time in the same snapshot. The snapshot ends before this returns.
    ///
    /// The stop is read before each view, so that a store that closes waits for one view's read
    /// at most.
    fn advance(&mut self, new: Option<View>) -> ControlFlow<()> {
        let source = &mut self.source;
        let attempt = self.subscription.take_at(move || {
            let frame = source.begin()?;
            let seq = frame.seq();
            Ok((frame, seq))
        });
        let (frame, changed) = match attempt {
            Ok(pair) => pair,
            Err(StoreError::Closed) => return ControlFlow::Break(()),
            Err(error) => {
                let fault = fault_of(&error);
                self.applied = None;
                for view in self.views.drain(..).chain(new) {
                    view.end(fault);
                }
                return ControlFlow::Continue(());
            }
        };
        let seq = frame.seq();
        let applied = if self.views.is_empty() {
            None
        } else {
            self.applied
        };
        self.probe.brought_up(applied, seq, &changed);
        // The identifiers every list holds: a view that is dropped gives its own back.
        let mut held = self
            .views
            .iter()
            .map(|view| view.live.ids_held())
            .fold(0_usize, usize::saturating_add);
        let mut doomed = Vec::new();
        let open = core::mem::take(&mut self.views)
            .into_iter()
            .map(|view| (view, Some(&changed)));
        for (mut view, told) in open.chain(new.map(|view| (view, None))) {
            if self.stopping.load(Ordering::SeqCst) {
                return ControlFlow::Break(());
            }
            let others = held.saturating_sub(view.live.ids_held());
            if view.marked() {
                held = others;
                continue;
            }
            let read = if told.is_none_or(|changes| concerns(&view.definition, changes)) {
                let room = Room {
                    tuning: self.tuning,
                    others,
                };
                view.live.read(&frame, told, room)
            } else {
                Ok(())
            };
            match read {
                Ok(()) => {
                    held = others.saturating_add(view.live.ids_held());
                    self.views.push(view);
                }
                Err(fault) => {
                    held = others;
                    doomed.push((view, fault));
                }
            }
        }
        self.applied = Some(seq);
        drop(frame);
        for (view, fault) in doomed {
            view.end(fault);
        }
        ControlFlow::Continue(())
    }

    /// Offers what was kept, view by view, until every item is taken or its view dropped.
    /// Gives false when the store is stopping.
    fn hand_over(&mut self) -> bool {
        loop {
            self.views.retain(|view| !view.marked());
            let mut left = false;
            for view in &mut self.views {
                if view.live.port().kept_len() > 0 && !view.live.port_mut().hand_over() {
                    left = true;
                }
            }
            if !left {
                return true;
            }
            if self.stopping() {
                return false;
            }
            pause(Duration::from_millis(SINK_RETRY_MS));
        }
    }
}

/// Runs the views loop. Sends its waker through `ready` before its first wait.
///
/// It returns when `stopping` is set, which it reads before each wait, between two requests and
/// between two rounds of offers to sinks; when the writer has ended; or when a turn finds the
/// queue empty and every sender gone. Dropping the last sender does not wake a thread that is
/// parked, so whoever owns the loop sets `stopping` and then nudges the waker.
///
/// While the loop waits for a sink with no room it takes no request and no publication, and
/// only a mark set by a view's owner or `stopping` ends the wait.
pub(crate) fn run<S: Source>(
    source: S,
    requests: &mpsc::Receiver<Request>,
    subscription: Subscription,
    ready: &mpsc::SyncSender<Waker>,
    stopping: &AtomicBool,
    tuning: Tuning,
) {
    run_probed(
        source,
        requests,
        subscription,
        ready,
        stopping,
        tuning,
        &mut Blind,
    );
}

/// [`run`], reporting to `probe` as well.
pub(crate) fn run_probed<S: Source, P: Probe>(
    source: S,
    requests: &mpsc::Receiver<Request>,
    subscription: Subscription,
    ready: &mpsc::SyncSender<Waker>,
    stopping: &AtomicBool,
    tuning: Tuning,
    probe: &mut P,
) {
    assert!(
        tuning.placed > 0 && tuning.diffs > 0 && tuning.ids > 0,
        "a bound of zero lets no view work"
    );
    let waker = subscription.attend();
    if ready.send(waker.clone()).is_err() {
        return;
    }
    let mut turns = Turns {
        source,
        subscription,
        waker,
        stopping,
        tuning,
        probe,
        views: Vec::new(),
        applied: None,
        #[cfg(any(test, feature = "testing"))]
        settles: Vec::new(),
    };
    turns.serve(requests);
}

#[cfg(test)]
mod tests;
