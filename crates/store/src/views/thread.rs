// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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

use zganda_domain::diff::{AggregateDiff, ListDiff, Presence, RecordDiff, Reset};
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::number::Count;
use zganda_domain::view::{AggregateDefinition, ListView, RecordDefinition, ViewDefinition};

use crate::bounds::{SINK_RETRY_MS, VIEWS_QUEUE};
use crate::error::StoreError;
use crate::kinds::Stored;
use crate::publish::{Changed, Subscription, Waker, Woken};
use crate::reader::IdList;
use crate::seq::Seq;
use crate::sync::atomic::{AtomicBool, Ordering};
use crate::sync::{mpsc, pause};
use crate::views::kept::{Held, Mark, Port, concerns};
use crate::views::sent::{EagerSent, ListSent, RecordSent, RowFault, ViewFault};
use crate::views::sink::Sink;
use crate::views::source::{Frame, Source};

/// What a view is opened on, with the sink it sends to.
pub enum Opening {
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
    /// A lazy list with no rows, which answers requests for rows. It stands in for a list
    /// until lists are read, so that the loop's handling of a request has a view to meet.
    Rows(Box<dyn Sink<ListSent<Message>>>),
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
            Self::Rows(..) => "Opening::Rows",
        })
    }
}

/// What a caller asks of the views thread.
pub enum Request {
    /// Opens a view under an identifier. The mark is set by the view's owner when it closes it.
    Open(Id<ViewDefinition>, Opening, Mark),
    /// Asks for the rows of some identifiers of a view.
    Rows(Id<ViewDefinition>, IdList<Message>),
    /// Answers once every view has been brought up to the commit `Seq` or a later one and
    /// everything made has been taken.
    #[cfg(any(test, feature = "testing"))]
    Settle(Seq, mpsc::SyncSender<()>),
    /// Holds the thread until the sender is dropped, so that commits coalesce in the slot.
    #[cfg(any(test, feature = "testing"))]
    Stall(mpsc::Receiver<()>),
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
            Self::Stall(_held) => f.write_str("Stall"),
        }
    }
}

/// The bounds a view works within.
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    /// The most changed rows a list places one by one.
    pub place_most: usize,
    /// The most diffs a list sends for one change.
    pub diffs_most: usize,
    /// The most identifiers the open lists hold together.
    pub ids_most: usize,
}

/// What the loop reports about itself, so that a test sees what no sink shows. Every method does
/// nothing unless a test gives its own.
pub trait Probe {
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

/// What a view shows, with the port it sends through: a mailbox or a message, a count, or a lazy
/// list that holds no rows and answers requests for them.
enum Live {
    Mailbox(Record<Mailbox>),
    Message(Record<Message>),
    Count(Counted),
    Rows(Port<ListSent<Message>>),
}

/// A view of one entity.
struct Record<K> {
    id: Id<K>,
    presence: Presence,
    port: Port<RecordSent<K>>,
}

impl<K: Stored> Record<K> {
    /// Reads the entity and sends what changed since the last read, or its first state.
    fn read<F: Frame>(&mut self, frame: &F, first: bool) -> Result<(), StoreError> {
        let (now, entity) = match frame.get(self.id) {
            Ok(Some(entity)) => (Presence::Present, Some(Ok(entity))),
            Ok(None) => (Presence::Absent, None),
            Err(StoreError::Unreadable { kind, id }) => {
                (Presence::Present, Some(Err(RowFault { kind, id })))
            }
            Err(error) => return Err(error),
        };
        let sent = if first || now != self.presence {
            Some(RecordDiff::Reset(now))
        } else {
            match now {
                Presence::Present => Some(RecordDiff::Changed),
                Presence::Absent => None,
            }
        };
        self.presence = now;
        if let Some(diff) = sent {
            self.port.offer(RecordSent { diff, entity });
        }
        Ok(())
    }
}

/// A view of a number.
struct Counted {
    aggregate: AggregateDefinition,
    count: Count,
    port: Port<AggregateDiff>,
}

impl Counted {
    /// Reads the number and sends it when it is not the one held, or when it is the first.
    fn read<F: Frame>(&mut self, frame: &F, first: bool) -> Result<(), StoreError> {
        let now = frame.count(&self.aggregate)?;
        if first || now != self.count {
            self.count = now;
            self.port.offer(AggregateDiff::Reset(now));
        }
        Ok(())
    }
}

impl Live {
    fn port(&self) -> &dyn Held {
        match self {
            Self::Mailbox(record) => &record.port,
            Self::Message(record) => &record.port,
            Self::Count(counted) => &counted.port,
            Self::Rows(port) => port,
        }
    }

    fn port_mut(&mut self) -> &mut dyn Held {
        match self {
            Self::Mailbox(record) => &mut record.port,
            Self::Message(record) => &mut record.port,
            Self::Count(counted) => &mut counted.port,
            Self::Rows(port) => port,
        }
    }

    /// The port that takes the answer to a request for rows, if the view answers any.
    const fn rows_port(&mut self) -> Option<&mut Port<ListSent<Message>>> {
        match self {
            Self::Mailbox(_) | Self::Message(_) | Self::Count(_) => None,
            Self::Rows(port) => Some(port),
        }
    }
}

/// An open view.
struct View {
    id: Id<ViewDefinition>,
    mark: Mark,
    /// What the view shows, as the domain says it, for deciding what a change asks of it. A view
    /// that depends on no kind has none.
    definition: Option<ViewDefinition>,
    live: Live,
}

impl View {
    fn marked(&self) -> bool {
        self.mark.load(Ordering::SeqCst)
    }

    fn concerned_by(&self, changed: &Changed) -> bool {
        self.definition
            .as_ref()
            .is_some_and(|definition| concerns(definition, changed))
    }

    /// Reads what the view shows from `frame` and offers what that sends.
    fn read<F: Frame>(&mut self, frame: &F, first: bool) -> Result<(), StoreError> {
        match &mut self.live {
            Live::Mailbox(record) => record.read(frame, first),
            Live::Message(record) => record.read(frame, first),
            Live::Count(counted) => counted.read(frame, first),
            Live::Rows(port) => {
                if first {
                    port.offer(empty_list());
                }
                Ok(())
            }
        }
    }

    /// Tells the sink the view ended, unless its owner closed it.
    fn end(mut self, fault: ViewFault) {
        if !self.marked() {
            self.live.port_mut().ended(fault);
        }
    }
}

/// What a list with no rows sends first.
fn empty_list() -> ListSent<Message> {
    let reset = Reset::new(Vec::new()).expect("a list of no rows is a valid reset");
    ListSent::Diff(ListDiff::Reset(reset))
}

/// How a failure of a read ends a view.
const fn fault_of(error: &StoreError) -> ViewFault {
    match *error {
        StoreError::Database { class, code } => ViewFault::Database { class, code },
        StoreError::NotOurs
        | StoreError::TooNew { found: _, known: _ }
        | StoreError::TooOld {
            found: _,
            oldest: _,
        }
        | StoreError::OtherLayout
        | StoreError::BatchRefused {
            index: _,
            reason: _,
        }
        | StoreError::Unreadable { kind: _, id: _ }
        | StoreError::Closed => ViewFault::Store,
    }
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
            if !self.any_kept() {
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
            }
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
            Request::Stall(held) => {
                // The test lets go by dropping its sender, which ends the wait with an error.
                let _released = held.recv();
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

    fn open(&mut self, id: Id<ViewDefinition>, opening: Opening, mark: Mark) -> ControlFlow<()> {
        if let Some(index) = self.views.iter().position(|view| view.id == id) {
            let held = self.views.remove(index);
            assert!(
                held.marked(),
                "a view is held unmarked under an identifier that is opened again"
            );
        }
        if mark.load(Ordering::SeqCst) {
            return ControlFlow::Continue(());
        }
        let view = match opening {
            Opening::Messages(_, mut sink) => {
                sink.ended(ViewFault::Store);
                return ControlFlow::Continue(());
            }
            Opening::Mailboxes(_, mut sink) => {
                sink.ended(ViewFault::Store);
                return ControlFlow::Continue(());
            }
            Opening::Mailbox(entity, sink) => View {
                id,
                definition: Some(ViewDefinition::Record(RecordDefinition::Mailbox(entity))),
                live: Live::Mailbox(Record {
                    id: entity,
                    presence: Presence::Absent,
                    port: Port::new(sink, Mark::clone(&mark)),
                }),
                mark,
            },
            Opening::Message(entity, sink) => View {
                id,
                definition: Some(ViewDefinition::Record(RecordDefinition::Message(entity))),
                live: Live::Message(Record {
                    id: entity,
                    presence: Presence::Absent,
                    port: Port::new(sink, Mark::clone(&mark)),
                }),
                mark,
            },
            Opening::Count(aggregate, sink) => View {
                id,
                definition: Some(ViewDefinition::Aggregate(aggregate.clone())),
                live: Live::Count(Counted {
                    aggregate,
                    count: Count::new(0),
                    port: Port::new(sink, Mark::clone(&mark)),
                }),
                mark,
            },
            Opening::Rows(sink) => View {
                id,
                definition: None,
                live: Live::Rows(Port::new(sink, Mark::clone(&mark))),
                mark,
            },
        };
        self.advance(Some(view))
    }

    /// Answers a request for rows from a snapshot of its own, which ends before anything is
    /// offered.
    fn rows(&mut self, id: Id<ViewDefinition>, ids: &IdList<Message>) {
        let answers = self
            .views
            .iter_mut()
            .find(|view| view.id == id && !view.marked())
            .is_some_and(|view| view.live.rows_port().is_some());
        if !answers {
            return;
        }
        let read = self.source.begin().and_then(|frame| {
            let rows = frame.get_many(ids);
            drop(frame);
            rows
        });
        let Some(index) = self.views.iter().position(|view| view.id == id) else {
            return;
        };
        match read {
            Ok(rows) => {
                if let Some(port) = self
                    .views
                    .get_mut(index)
                    .and_then(|view| view.live.rows_port())
                {
                    port.offer(ListSent::Rows(rows));
                }
            }
            Err(error) => {
                let view = self.views.remove(index);
                view.end(fault_of(&error));
            }
        }
    }

    /// Takes what the writer published in a snapshot that sees exactly the commit taken up to,
    /// and has each view the changes concern read and offer what it will send, with `new` read
    /// for the first time in the same snapshot. The snapshot ends before this returns.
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
        let mut doomed = Vec::new();
        for mut view in core::mem::take(&mut self.views) {
            if view.marked() {
                continue;
            }
            let step = if view.concerned_by(&changed) {
                view.read(&frame, false)
            } else {
                Ok(())
            };
            match step {
                Ok(()) => self.views.push(view),
                Err(error) => doomed.push((view, fault_of(&error))),
            }
        }
        if let Some(mut view) = new.filter(|view| !view.marked()) {
            match view.read(&frame, true) {
                Ok(()) => self.views.push(view),
                Err(error) => doomed.push((view, fault_of(&error))),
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
pub fn run<S: Source>(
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
pub fn run_probed<S: Source, P: Probe>(
    source: S,
    requests: &mpsc::Receiver<Request>,
    subscription: Subscription,
    ready: &mpsc::SyncSender<Waker>,
    stopping: &AtomicBool,
    tuning: Tuning,
    probe: &mut P,
) {
    assert!(
        tuning.place_most > 0 && tuning.diffs_most > 0 && tuning.ids_most > 0,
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
