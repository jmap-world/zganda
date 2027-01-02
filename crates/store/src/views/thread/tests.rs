// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The views loop under many orders of its threads, over a model of the store.
//!
//! The real writer loop and slot run beside the views thread. What a commit does is a model,
//! changed under a lock and logged with its change set, and a snapshot is a copy of the model.
//! A record is "present" when the model holds it, and the fake reads it as a row that cannot be
//! decoded, which the loop treats as a present entity: no test needs to build an entity.

use std::collections::{BTreeMap, BTreeSet};

use zganda_domain::change::{ChangeSet, ChangeSetParts, Changes};
use zganda_domain::diff::{ListDiff, Presence, RecordDiff, apply, apply_aggregate, apply_record};
use zganda_domain::kind::Kind;
use zganda_domain::number::Count;
use zganda_domain::view::{
    Direction, MailboxFilter, MailboxSort, MessageFilter, MessageSort, MessageSortKey,
};

use super::*;
use crate::batch::Batch;
use crate::bounds::WRITER_QUEUE;
use crate::error::DatabaseClass;
use crate::kinds::Stored;
use crate::publish::Slot;
use crate::sync::atomic::{AtomicU64, AtomicUsize};
use crate::sync::{Arc, Mutex, MutexGuard, thread};
use crate::views::sent::RowFault;
use crate::views::source::{Frame, Rows};
use crate::views::{OpenError, Views};
use crate::writer::{self, Apply, Committed, Reply, Request as Write};

/// The schedules each test runs. Each takes well under a millisecond.
const SCHEDULES: usize = 1000;

/// The schedules of the tests that make a hundred commits or more: each schedule passes through
/// the same few orders of the threads many times over.
const LONG_SCHEDULES: usize = 250;

/// The schedules of the tests that open several views, or make twenty commits and wait for each
/// of them: a schedule of these takes about twice as long as a plain one, so the count keeps them
/// clear of the fast group's limit. The orders that matter most to them have directed tests.
const BUSY_SCHEDULES: usize = 500;

/// The schedules of the tests that make a hundred commits while a view is open, and of each
/// schedule kind of the alignment test. A schedule of these takes four times as long as a plain
/// one, so a count below `LONG_SCHEDULES` keeps each of them about as long as a plain test.
const RUN_SCHEDULES: usize = 190;

/// The schedules of the test that makes two hundred commits with a view open, and settles
/// every tenth. Each schedule is about thirteen times as long as a plain one.
const NO_PAUSE_SCHEDULES: usize = 75;

/// The schedules of a test whose steps hold the order it looks for, so that it fails under any
/// schedule the defect can be reached by and needs few of them.
const DIRECTED_SCHEDULES: usize = 20;

/// The schedules of the test that floods the slot. The flood turns what is published into a reset
/// under every schedule, so a few are enough; and the flood names thousands of identifiers, which
/// each snapshot copies, so one schedule takes as long as a hundred of the others.
const FLOOD_SCHEDULES: usize = 10;

/// The most identifiers the lists of one test hold together: more than a flood creates.
const IDS_MOST: usize = 10_000;

/// The tuning the loop is run with.
const TUNING: Tuning = Tuning {
    placed: 256,
    diffs: 256,
    ids: IDS_MOST,
};

/// What the fake store holds: the last commit, the number of each count, and which records exist.
#[derive(Clone, Default)]
struct Model {
    commit: u64,
    counts: BTreeMap<u64, u64>,
    messages: BTreeSet<u64>,
    mailboxes: BTreeSet<u64>,
}

impl Model {
    fn count(&self, mailbox: u64) -> u64 {
        self.counts.get(&mailbox).copied().unwrap_or(0)
    }

    /// The messages of `mailbox`, by their number. A flood's messages are all counted in mailbox
    /// 1 and listed in none, so that a list stays short.
    fn listed(&self, mailbox: u64) -> impl Iterator<Item = u64> {
        self.messages
            .range(..FLOOD_FIRST)
            .copied()
            .filter(move |&message| mailbox_of(message) == mailbox)
    }

    fn presence_of_message(&self, id: u64) -> Presence {
        if self.messages.contains(&id) {
            Presence::Present
        } else {
            Presence::Absent
        }
    }
}

/// The messages 10,000 and up that a flood commit creates, one more than a change set may name.
const FLOOD_FIRST: u64 = 10_000;

/// Everything the threads of one test share.
struct Shared {
    model: Mutex<Model>,
    /// The change set of commit `n` is at position `n - 1`.
    log: Mutex<Vec<ChangeSet>>,
    /// Snapshots open now.
    open: AtomicUsize,
    /// Snapshots begun, ever.
    begun: AtomicUsize,
    /// The mailbox whose count cannot be read, or 0.
    failing: AtomicU64,
    /// The commit that creates more messages than a change set may name, or 0.
    flood: AtomicU64,
    /// Whether beginning a snapshot fails.
    begin_fails: AtomicBool,
    /// Counts read, ever.
    counts_read: AtomicUsize,
    /// A mark set when a count cannot be read, as a view's owner closing it at that moment.
    mark_on_failure: Mutex<Option<Mark>>,
}

fn id<K>(number: u64) -> Id<K> {
    Id::from_raw(number).expect("a test identifier is not zero")
}

/// What commit `n` does.
enum Plan {
    /// Changes nothing.
    Quiet,
    /// Creates more messages than a change set may name.
    Flood,
    /// Creates a message.
    Create(u64),
    /// Creates a message in each mailbox.
    Pair,
    /// Destroys a message.
    Destroy(u64),
    /// Updates a message that is left, if any.
    Touch,
}

/// An identifier is never used again, so each message is created once, updated while it lasts
/// and destroyed once: messages 1 to 3 are created by commits 1 to 3 and destroyed by commits 8,
/// 12 and 13; commit 9 creates messages 20 and 21, one in each mailbox. Every fifth commit
/// changes nothing.
fn plan(n: u64, flood: u64) -> Plan {
    if n.is_multiple_of(5) {
        Plan::Quiet
    } else if n == flood {
        Plan::Flood
    } else {
        match n {
            1..=3 => Plan::Create(n),
            8 => Plan::Destroy(1),
            12 => Plan::Destroy(2),
            13 => Plan::Destroy(3),
            9 => Plan::Pair,
            _ => Plan::Touch,
        }
    }
}

fn succ(number: u64) -> u64 {
    number
        .checked_add(1)
        .expect("a test number does not overflow")
}

/// One more than `most`: what a listing reads so that a list that is too long is found out.
fn succ_of(most: usize) -> usize {
    most.checked_add(1).expect("a bound does not overflow")
}

/// The mailbox message `message` belongs to.
fn mailbox_of(message: u64) -> u64 {
    if message.is_multiple_of(2) { 1 } else { 2 }
}

/// Changes the number of messages in `mailbox` by `by`, up or down.
fn adjust(model: &mut Model, mailbox: u64, by: u64, up: bool) {
    let held = model.counts.entry(mailbox).or_insert(0);
    *held = if up {
        held.checked_add(by)
    } else {
        held.checked_sub(by)
    }
    .expect("a count stays within its bounds");
}

/// Makes the commit after `model.commit` as `plan` says. Mailbox 1 is also created by commit 4
/// and destroyed by commit 11.
fn step(model: &mut Model, flood: u64) -> ChangeSet {
    model.commit = succ(model.commit);
    let n = model.commit;
    let mut created = BTreeSet::new();
    let mut updated = BTreeSet::new();
    let mut destroyed = BTreeSet::new();
    match plan(n, flood) {
        Plan::Quiet => {}
        Plan::Flood => {
            for number in FLOOD_FIRST..=FLOOD_FIRST + 8192 {
                let _: bool = model.messages.insert(number);
                let _: bool = created.insert(id::<Message>(number));
            }
            adjust(model, 1, 8193, true);
        }
        Plan::Create(message) => {
            let _: bool = model.messages.insert(message);
            adjust(model, mailbox_of(message), 1, true);
            let _: bool = created.insert(id::<Message>(message));
        }
        Plan::Pair => {
            for message in [20, 21] {
                let _: bool = model.messages.insert(message);
                adjust(model, mailbox_of(message), 1, true);
                let _: bool = created.insert(id::<Message>(message));
            }
        }
        Plan::Destroy(message) => {
            if model.messages.remove(&message) {
                adjust(model, mailbox_of(message), 1, false);
                let _: bool = destroyed.insert(id::<Message>(message));
            }
        }
        Plan::Touch => {
            if let Some(&message) = model.messages.range(succ(n % 3)..).next() {
                let _: bool = updated.insert(id::<Message>(message));
            }
        }
    }
    let mailboxes = match n {
        4 => {
            let _: bool = model.mailboxes.insert(1);
            Changes::new([id::<Mailbox>(1)].into(), BTreeSet::new(), BTreeSet::new())
        }
        11 => {
            let _: bool = model.mailboxes.remove(&1);
            Changes::new(BTreeSet::new(), BTreeSet::new(), [id::<Mailbox>(1)].into())
        }
        _ => Ok(Changes::default()),
    }
    .expect("disjoint sets");
    ChangeSet::new(ChangeSetParts {
        messages: Changes::new(created, updated, destroyed).expect("disjoint sets"),
        mailboxes,
        ..ChangeSetParts::default()
    })
}

/// The lock, held. A poisoned lock means another thread of the test panicked.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().expect("no thread of the test panicked")
}

/// What the writer applies: a commit changes the model and logs its change set, both under the
/// model's lock, so that a snapshot sees a commit and its log together.
struct Applier(Arc<Shared>);

impl Apply for Applier {
    fn apply(&mut self, request: Write) -> Reply {
        match request {
            Write::Commit(_batch) => {
                let mut model = self.0.model.lock().unwrap();
                let changes = step(&mut model, self.0.flood.load(Ordering::SeqCst));
                self.0.log.lock().unwrap().push(changes.clone());
                Reply::Committed(Ok(Box::new(Committed {
                    seq: Seq::new(model.commit),
                    changes,
                })))
            }
            Write::Assign(_) => panic!("a test assigns nothing"),
            Write::Close => Reply::Closed(Ok(())),
        }
    }
}

/// The fake's source of snapshots.
struct Fake(Arc<Shared>);

/// A copy of the model. Dropping it counts one snapshot fewer open.
struct Shot {
    model: Model,
    shared: Arc<Shared>,
}

impl Drop for Shot {
    fn drop(&mut self) {
        let _: usize = self.shared.open.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Source for Fake {
    type Frame<'a> = Shot;

    fn begin(&mut self) -> Result<Shot, StoreError> {
        if self.0.begin_fails.load(Ordering::SeqCst) {
            return Err(StoreError::Database {
                class: DatabaseClass::Io,
                code: 0_i32,
            });
        }
        let _: usize = self.0.begun.fetch_add(1, Ordering::SeqCst);
        let _: usize = self.0.open.fetch_add(1, Ordering::SeqCst);
        Ok(Shot {
            model: locked(&self.0.model).clone(),
            shared: Arc::clone(&self.0),
        })
    }
}

impl Frame for Shot {
    fn seq(&self) -> Seq {
        Seq::new(self.model.commit)
    }

    fn get<K: Stored>(&self, id: Id<K>) -> Result<Option<K>, StoreError> {
        let raw = id.get().get();
        let present = match K::KIND {
            Kind::Message => self.model.messages.contains(&raw),
            Kind::Mailbox => self.model.mailboxes.contains(&raw),
            Kind::Account | Kind::Thread | Kind::Identity => false,
        };
        if present {
            Err(StoreError::Unreadable {
                kind: K::KIND,
                id: raw,
            })
        } else {
            Ok(None)
        }
    }

    fn get_many<K: Stored>(&self, ids: &IdList<K>) -> Result<Rows<K>, StoreError> {
        let mut rows = Vec::new();
        for &asked in ids.as_slice() {
            match self.get(asked) {
                Ok(Some(entity)) => rows.push((asked, Ok(entity))),
                Ok(None) => {}
                Err(StoreError::Unreadable { kind, id }) => {
                    rows.push((asked, Err(RowFault { kind, id })));
                }
                Err(error) => return Err(error),
            }
        }
        Ok(rows)
    }

    fn count(&self, count: &AggregateDefinition) -> Result<Count, StoreError> {
        match count {
            AggregateDefinition::MessageCount(filter) => {
                let mailbox = filter.mailbox().get().get();
                let _: usize = self.shared.counts_read.fetch_add(1, Ordering::SeqCst);
                if self.shared.failing.load(Ordering::SeqCst) == mailbox {
                    if let Some(mark) = &*locked(&self.shared.mark_on_failure) {
                        mark.store(true, Ordering::SeqCst);
                    }
                    return Err(StoreError::Database {
                        class: DatabaseClass::Io,
                        code: 0,
                    });
                }
                Ok(Count::new(self.model.count(mailbox)))
            }
        }
    }

    fn messages(
        &self,
        view: &ListView<Message>,
        most: usize,
    ) -> Result<Vec<Id<Message>>, StoreError> {
        let mailbox = view.filter().mailbox().get().get();
        Ok(self
            .model
            .listed(mailbox)
            .take(succ_of(most))
            .map(id)
            .collect())
    }

    fn matching(
        &self,
        view: &ListView<Message>,
        candidates: &[Id<Message>],
    ) -> Result<Vec<Id<Message>>, StoreError> {
        let mailbox = view.filter().mailbox().get().get();
        Ok(self
            .model
            .listed(mailbox)
            .map(id)
            .filter(|message| candidates.contains(message))
            .collect())
    }

    fn precedes(
        &self,
        view: &ListView<Message>,
        a: Id<Message>,
        b: Id<Message>,
    ) -> Result<Option<bool>, StoreError> {
        let mailbox = view.filter().mailbox().get().get();
        let filed = |message: Id<Message>| {
            self.model
                .listed(mailbox)
                .any(|raw| raw == message.get().get())
        };
        Ok((filed(a) && filed(b)).then_some(a < b))
    }

    fn mailboxes(
        &self,
        _view: &ListView<Mailbox>,
        most: usize,
    ) -> Result<Vec<Id<Mailbox>>, StoreError> {
        Ok(self
            .model
            .mailboxes
            .iter()
            .take(succ_of(most))
            .map(|&raw| id(raw))
            .collect())
    }
}

/// What the loop reported about itself.
#[derive(Default)]
struct Tally {
    turns: AtomicUsize,
    brought: AtomicUsize,
    longest: AtomicUsize,
    everything: AtomicUsize,
}

/// Checks, at every bringing up to date, that what was taken is exactly what the model says
/// happened between the commit the views were true at and the one the snapshot sees.
struct Audit {
    shared: Arc<Shared>,
    tally: Arc<Tally>,
    /// Requests done in the turn now running.
    served: usize,
}

impl Probe for Audit {
    fn brought_up(&mut self, applied: Option<Seq>, frame: Seq, changed: &Changed) {
        let _: usize = self.tally.brought.fetch_add(1, Ordering::SeqCst);
        if matches!(changed, Changed::Everything) {
            let _: usize = self.tally.everything.fetch_add(1, Ordering::SeqCst);
        }
        let Some(before) = applied else { return };
        let log = locked(&self.shared.log);
        let from = usize::try_from(before.get()).unwrap();
        let to = usize::try_from(frame.get()).unwrap();
        assert!(
            from <= to,
            "a view is true at a commit the snapshot has passed"
        );
        let expected = log
            .get(from..to)
            .expect("the log holds every commit the snapshot sees")
            .iter()
            .try_fold(ChangeSet::default(), |so_far, changes| so_far.then(changes))
            .unwrap();
        drop(log);
        match changed {
            Changed::Nothing => assert_eq!(expected, ChangeSet::default(), "nothing was taken"),
            Changed::Changes(taken) => {
                assert_eq!(
                    **taken, expected,
                    "the commits after {before} up to {frame}"
                );
            }
            Changed::Everything => {}
        }
    }

    fn kept(&mut self, longest: usize) {
        if longest > self.tally.longest.load(Ordering::SeqCst) {
            self.tally.longest.store(longest, Ordering::SeqCst);
        }
    }

    fn turn(&mut self) {
        let _: usize = self.tally.turns.fetch_add(1, Ordering::SeqCst);
        self.served = 0;
    }

    fn served(&mut self) {
        self.served = self.served.saturating_add(1);
        assert!(
            self.served <= VIEWS_QUEUE,
            "a turn did more requests than the queue holds"
        );
    }
}

/// How a sink behaves and what it was offered.
struct Dial {
    /// How many more offers are refused.
    refusals: AtomicUsize,
    /// Whether every offer is refused.
    never: AtomicBool,
    /// Whether every other offer is refused, the first one first.
    halting: bool,
    refused: AtomicUsize,
    /// Offers made, whether taken or not.
    tries: AtomicUsize,
    taken: AtomicUsize,
    faults: Mutex<Vec<ViewFault>>,
    /// Called with the number of refusals so far, at each refusal.
    on_refusal: Option<Box<dyn Fn(usize) + Send + Sync>>,
}

impl Dial {
    fn built(
        refusals: usize,
        never: bool,
        on_refusal: Option<Box<dyn Fn(usize) + Send + Sync>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            refusals: AtomicUsize::new(refusals),
            never: AtomicBool::new(never),
            halting: false,
            refused: AtomicUsize::new(0),
            tries: AtomicUsize::new(0),
            taken: AtomicUsize::new(0),
            faults: Mutex::new(Vec::new()),
            on_refusal,
        })
    }

    /// A sink with room for everything.
    fn roomy() -> Arc<Self> {
        Self::built(0, false, None)
    }

    /// A sink with no room, until `open` is called.
    fn shut() -> Arc<Self> {
        Self::built(0, true, None)
    }

    /// A sink that refuses the first offer of every item and takes the second: an item is
    /// offered again until it is taken, and no other is offered meanwhile.
    fn halting() -> Arc<Self> {
        Arc::new(Self {
            refusals: AtomicUsize::new(0),
            never: AtomicBool::new(false),
            halting: true,
            refused: AtomicUsize::new(0),
            tries: AtomicUsize::new(0),
            taken: AtomicUsize::new(0),
            faults: Mutex::new(Vec::new()),
            on_refusal: None,
        })
    }

    /// A sink that refuses its first `refusals` offers and calls `on_refusal` at each.
    fn watched(refusals: usize, on_refusal: impl Fn(usize) + Send + Sync + 'static) -> Arc<Self> {
        Self::built(refusals, false, Some(Box::new(on_refusal)))
    }

    fn open(&self) {
        self.never.store(false, Ordering::SeqCst);
    }

    /// Takes the room away.
    fn shut_now(&self) {
        self.never.store(true, Ordering::SeqCst);
    }

    fn refused(&self) -> usize {
        self.refused.load(Ordering::SeqCst)
    }

    fn tries(&self) -> usize {
        self.tries.load(Ordering::SeqCst)
    }

    fn taken(&self) -> usize {
        self.taken.load(Ordering::SeqCst)
    }

    fn faults(&self) -> Vec<ViewFault> {
        self.faults.lock().unwrap().clone()
    }

    /// Whether this offer is refused. Only the views thread offers.
    fn refuses(&self) -> bool {
        let tried = self.tries.fetch_add(1, Ordering::SeqCst);
        let left = self.refusals.load(Ordering::SeqCst);
        let refuse = if self.never.load(Ordering::SeqCst) {
            true
        } else if self.halting {
            tried.is_multiple_of(2)
        } else if left > 0 {
            self.refusals
                .store(left.saturating_sub(1), Ordering::SeqCst);
            true
        } else {
            false
        };
        if refuse {
            let refused = self
                .refused
                .fetch_add(1, Ordering::SeqCst)
                .saturating_add(1);
            if let Some(hook) = &self.on_refusal {
                hook(refused);
            }
        }
        refuse
    }
}

/// How a sink folds an offered item into its state.
type Absorb<T, S> = Box<dyn FnMut(&mut S, T) + Send>;

/// A sink that keeps what it is offered as state, as a consumer would.
struct Recording<T, S> {
    dial: Arc<Dial>,
    state: Arc<Mutex<S>>,
    absorb: Absorb<T, S>,
}

impl<T: Send, S: Send> Sink<T> for Recording<T, S> {
    fn offer(&mut self, item: T) -> Result<(), T> {
        if self.dial.refuses() {
            return Err(item);
        }
        (self.absorb)(&mut locked(&self.state), item);
        let _: usize = self.dial.taken.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn ended(&mut self, fault: ViewFault) {
        locked(&self.dial.faults).push(fault);
    }
}

/// What a view's owner holds: how to close it, what its sink saw and how it behaved.
struct Watch<S> {
    id: Id<ViewDefinition>,
    mark: Mark,
    dial: Arc<Dial>,
    state: Arc<Mutex<S>>,
}

fn recording<T: Send + 'static, S: Send + 'static>(
    dial: &Arc<Dial>,
    start: S,
    absorb: impl FnMut(&mut S, T) + Send + 'static,
) -> (Box<dyn Sink<T>>, Arc<Mutex<S>>) {
    let state = Arc::new(Mutex::new(start));
    let sink = Recording {
        dial: Arc::clone(dial),
        state: Arc::clone(&state),
        absorb: Box::new(absorb),
    };
    (Box::new(sink), state)
}

fn take_count(state: &mut Count, diff: AggregateDiff) {
    apply_aggregate(state, diff);
}

fn take_record<K>(state: &mut Presence, sent: RecordSent<K>) {
    let RecordSent { diff, entity } = sent;
    drop(entity);
    apply_record(state, diff).expect("a diff of a record fits its state");
}

/// What the sink of a list that stays empty saw.
#[derive(Debug, PartialEq, Eq)]
enum Event {
    Reset,
    Rows(usize),
}

fn take_rows(state: &mut Vec<Event>, sent: ListSent<Message>) {
    state.push(match sent {
        ListSent::Diff(ListDiff::Reset(_)) => Event::Reset,
        ListSent::Diff(_) => panic!("a list of a mailbox with no message sends only a reset"),
        ListSent::Rows(rows) => Event::Rows(rows.len()),
    });
}

/// The messages of `mailbox`.
fn list_of(mailbox: u64) -> ListView<Message> {
    ListView::new(
        MessageFilter::new(id(mailbox), None),
        MessageSort::new(MessageSortKey::ReceivedAt, Direction::Ascending),
    )
}

/// The list of a mailbox that no message is ever in.
fn empty_list(sink: Box<dyn Sink<ListSent<Message>>>) -> Opening {
    Opening::Messages(list_of(99), sink)
}

fn take_list(state: &mut Vec<Id<Message>>, sent: ListSent<Message>) {
    match sent {
        ListSent::Diff(diff) => apply(state, &diff).expect("a diff of a list fits its state"),
        ListSent::Rows(_) => panic!("no row was asked for"),
    }
}

/// Applies an eager diff, and checks that it carries the row of each identifier it names.
fn take_eager(state: &mut Vec<Id<Mailbox>>, sent: EagerSent<Mailbox>) {
    let EagerSent { diff, rows } = sent;
    let named = match &diff {
        ListDiff::Inserted(inserted) => inserted.ids().len().get(),
        ListDiff::Changed(run) => usize::try_from(run.count().get()).unwrap(),
        ListDiff::Reset(reset) => reset.ids().len(),
        ListDiff::Removed(_) | ListDiff::Moved(_) => 0,
    };
    assert_eq!(rows.len(), named, "a row for each identifier named");
    apply(state, &diff).expect("a diff of a list fits its state");
}

/// Sends commits to the writer.
#[derive(Clone)]
struct Writing {
    sender: mpsc::SyncSender<(Write, mpsc::SyncSender<Reply>)>,
}

impl Writing {
    /// Commits and waits for the answer.
    fn commit(&self) -> Seq {
        let (reply_to, reply) = mpsc::sync_channel(1);
        let batch = Batch::new(Vec::new(), Vec::new()).unwrap();
        self.sender.send((Write::Commit(batch), reply_to)).unwrap();
        match reply.recv().unwrap() {
            Reply::Committed(committed) => committed.unwrap().seq,
            other @ (Reply::Assigned(_) | Reply::AccountAssigned(_) | Reply::Closed(_)) => {
                panic!("a commit was answered with {other:?}")
            }
        }
    }

    fn commits(&self, times: u64) -> Seq {
        let mut last = Seq::new(0);
        for _ in 0..times {
            last = self.commit();
        }
        last
    }
}

/// Sends requests to the views thread, as the store's handle does.
#[derive(Clone)]
struct Asker {
    asks: mpsc::SyncSender<Request>,
    waker: Waker,
    ids: Arc<AtomicU64>,
}

impl Asker {
    fn fresh_id(&self) -> Id<ViewDefinition> {
        id(succ(self.ids.fetch_add(1, Ordering::SeqCst)))
    }

    /// Puts the request in the queue, waiting for room, and wakes the thread.
    fn ask(&self, request: Request) {
        self.asks.send(request).unwrap();
        self.waker.nudge();
    }

    /// Puts the request in the queue, waiting for room, and does not wake the thread.
    fn put(&self, request: Request) {
        self.asks.send(request).unwrap();
    }

    /// Puts the request in the queue when there is room, and wakes the thread.
    fn try_ask(&self, request: Request) -> bool {
        let sent = self.asks.try_send(request).is_ok();
        self.waker.nudge();
        sent
    }

    /// Sets the view's mark and wakes the thread. It waits for nothing.
    fn close<S>(&self, watch: &Watch<S>) {
        watch.mark.store(true, Ordering::SeqCst);
        self.waker.nudge();
    }

    fn open_as<T: Send + 'static, S: Send + 'static>(
        &self,
        id: Id<ViewDefinition>,
        dial: &Arc<Dial>,
        start: S,
        absorb: impl FnMut(&mut S, T) + Send + 'static,
        opening: impl FnOnce(Box<dyn Sink<T>>) -> Opening,
    ) -> Watch<S> {
        let mark = Mark::default();
        let (sink, state) = recording(dial, start, absorb);
        self.ask(Request::Open(id, opening(sink), Mark::clone(&mark)));
        Watch {
            id,
            mark,
            dial: Arc::clone(dial),
            state,
        }
    }

    fn count_as(&self, id: Id<ViewDefinition>, mailbox: u64, dial: &Arc<Dial>) -> Watch<Count> {
        self.open_as(id, dial, Count::new(0), take_count, |sink| {
            Opening::Count(
                AggregateDefinition::MessageCount(MessageFilter::new(self::id(mailbox), None)),
                sink,
            )
        })
    }

    fn count(&self, mailbox: u64, dial: &Arc<Dial>) -> Watch<Count> {
        self.count_as(self.fresh_id(), mailbox, dial)
    }

    fn message(&self, message: u64, dial: &Arc<Dial>) -> Watch<Presence> {
        self.open_as(
            self.fresh_id(),
            dial,
            Presence::Absent,
            take_record,
            |sink| Opening::Message(id(message), sink),
        )
    }

    fn mailbox(&self, mailbox: u64, dial: &Arc<Dial>) -> Watch<Presence> {
        self.open_as(
            self.fresh_id(),
            dial,
            Presence::Absent,
            take_record,
            |sink| Opening::Mailbox(id(mailbox), sink),
        )
    }

    /// A list that stays empty and answers requests for rows.
    fn rows_view(&self, dial: &Arc<Dial>) -> Watch<Vec<Event>> {
        self.open_as(self.fresh_id(), dial, Vec::new(), take_rows, empty_list)
    }

    /// A list of the messages of `mailbox`.
    fn list(&self, mailbox: u64, dial: &Arc<Dial>) -> Watch<Vec<Id<Message>>> {
        self.open_as(self.fresh_id(), dial, Vec::new(), take_list, move |sink| {
            Opening::Messages(list_of(mailbox), sink)
        })
    }

    /// The list of the mailboxes of account 1.
    fn mailboxes(&self, dial: &Arc<Dial>) -> Watch<Vec<Id<Mailbox>>> {
        self.open_as(self.fresh_id(), dial, Vec::new(), take_eager, |sink| {
            Opening::Mailboxes(
                ListView::new(MailboxFilter::new(id(1)), MailboxSort::ServerOrderThenName),
                sink,
            )
        })
    }

    /// Asks for message 1's row.
    fn rows(&self, view: Id<ViewDefinition>) {
        self.ask(Request::Rows(view, rows_asked()));
    }

    /// Asks to be told when every view is true at `seq` or later and everything made was taken.
    /// Nothing wakes the thread again after this call but the commits themselves.
    fn settling(&self, seq: Seq) -> mpsc::Receiver<()> {
        let (reply_to, reply) = mpsc::sync_channel(1);
        self.ask(Request::Settle(seq, reply_to));
        reply
    }

    /// Waits until every view is true at `seq` or later and everything made was taken.
    fn settle(&self, seq: Seq) {
        let (reply_to, reply) = mpsc::sync_channel(1);
        self.ask(Request::Settle(seq, reply_to));
        reply.recv().unwrap();
    }

    /// Holds the thread until the sender is dropped.
    fn stall(&self) -> mpsc::SyncSender<()> {
        let (held, release) = mpsc::sync_channel(1);
        // Nobody waits to be told that the thread is held, so commits cross the request.
        let (entered, _told) = mpsc::sync_channel(1);
        self.ask(Request::Stall { entered, release });
        held
    }
}

fn rows_asked() -> IdList<Message> {
    IdList::new(vec![id(1), id(2)]).unwrap()
}

/// A writer and a views thread over one model, with the means to talk to both.
struct Rig {
    write: Writing,
    ask: Asker,
    shared: Arc<Shared>,
    tally: Arc<Tally>,
    stopping: Arc<AtomicBool>,
    writer: thread::JoinHandle<()>,
    views: Option<thread::JoinHandle<()>>,
}

impl Rig {
    fn start() -> Self {
        Self::start_with(true)
    }

    /// Starts the threads; the views thread reports to an audit when `audited` and calls plain
    /// `run` when not.
    fn start_with(audited: bool) -> Self {
        let shared = Arc::new(Shared {
            model: Mutex::new(Model::default()),
            log: Mutex::new(Vec::new()),
            open: AtomicUsize::new(0),
            begun: AtomicUsize::new(0),
            failing: AtomicU64::new(0),
            flood: AtomicU64::new(0),
            counts_read: AtomicUsize::new(0),
            begin_fails: AtomicBool::new(false),
            mark_on_failure: Mutex::new(None),
        });
        let tally = Arc::new(Tally::default());
        let slot = Arc::new(Slot::new(Seq::new(0)));
        let subscription = Subscription::new(Arc::clone(&slot));
        let (writes, queued) = mpsc::sync_channel(WRITER_QUEUE);
        let applier = Applier(Arc::clone(&shared));
        let write_thread = thread::spawn(move || writer::run(queued, applier, &slot));
        let (asks, requests) = mpsc::sync_channel(VIEWS_QUEUE);
        let (ready, woken) = mpsc::sync_channel(1);
        let stopping = Arc::new(AtomicBool::new(false));
        let views = {
            let mut audit = Audit {
                shared: Arc::clone(&shared),
                tally: Arc::clone(&tally),
                served: 0,
            };
            let source = Fake(Arc::clone(&shared));
            let told = Arc::clone(&stopping);
            thread::spawn(move || {
                if audited {
                    run_probed(
                        source,
                        &requests,
                        subscription,
                        &ready,
                        &told,
                        TUNING,
                        &mut audit,
                    );
                } else {
                    run(source, &requests, subscription, &ready, &told, TUNING);
                }
            })
        };
        let waker = woken.recv().unwrap();
        Self {
            write: Writing { sender: writes },
            ask: Asker {
                asks,
                waker,
                ids: Arc::new(AtomicU64::new(0)),
            },
            shared,
            tally,
            stopping,
            writer: write_thread,
            views: Some(views),
        }
    }

    fn model(&self) -> Model {
        locked(&self.shared.model).clone()
    }

    /// Waits for the views thread to return, setting nothing.
    fn join_views(&mut self) {
        if let Some(views) = self.views.take() {
            views.join().unwrap();
        }
    }

    /// Sets `stopping`, wakes the thread and waits for it, as the store does before it closes
    /// the writer.
    fn stop_views(&mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        self.ask.waker.nudge();
        self.join_views();
    }

    /// Stops the views thread, then ends the writer and waits for it.
    fn finish(mut self) {
        self.stop_views();
        drop(self.write);
        self.writer.join().unwrap();
        drop(self.ask);
    }

    /// Ends the writer first, which stops the views thread with no stop set.
    fn finish_writer_first(mut self) {
        let taken = self.views.take();
        drop(self.write);
        self.writer.join().unwrap();
        if let Some(views) = taken {
            views.join().unwrap();
        }
        drop(self.ask);
    }
}

/// Waits, yielding to the other threads, until `condition` holds.
fn until(condition: impl Fn() -> bool) {
    while !condition() {
        pause(Duration::from_millis(1));
    }
}

/// Asserts what a count's sink holds is what the model holds.
fn assert_count(watch: &Watch<Count>, model: &Model, mailbox: u64) {
    assert_eq!(
        *watch.state.lock().unwrap(),
        Count::new(model.count(mailbox)),
        "the count of mailbox {mailbox}"
    );
}

fn assert_list(watch: &Watch<Vec<Id<Message>>>, model: &Model, mailbox: u64) {
    let expected: Vec<Id<Message>> = model.listed(mailbox).map(id).collect();
    assert_eq!(
        *watch.state.lock().unwrap(),
        expected,
        "the list of mailbox {mailbox}"
    );
}

fn assert_message(watch: &Watch<Presence>, model: &Model, message: u64) {
    assert_eq!(
        *watch.state.lock().unwrap(),
        model.presence_of_message(message),
        "message {message}"
    );
}

fn assert_mailbox(watch: &Watch<Presence>, model: &Model, mailbox: u64) {
    let expected = if model.mailboxes.contains(&mailbox) {
        Presence::Present
    } else {
        Presence::Absent
    };
    assert_eq!(*watch.state.lock().unwrap(), expected, "mailbox {mailbox}");
}

fn every_view_ends_at_the_model_body() {
    let rig = Rig::start();
    let write = rig.write.clone();
    let committer = thread::spawn(move || write.commits(20));
    let roomy = Dial::roomy();
    let count = rig.ask.count(1, &roomy);
    let message = rig.ask.message(2, &roomy);
    let dropped = rig.ask.count(2, &roomy);
    rig.ask.close(&dropped);
    let mailbox = rig.ask.mailbox(1, &roomy);
    let other = rig.ask.count(2, &roomy);
    let messages = rig.ask.list(1, &roomy);
    let mailboxes = rig.ask.mailboxes(&roomy);
    let closed_later = rig.ask.message(1, &roomy);
    rig.ask.close(&closed_later);
    let last = committer.join().unwrap();
    assert_eq!(last, Seq::new(20), "twenty commits");
    rig.ask.settle(last);
    let model = rig.model();
    assert_count(&count, &model, 1);
    assert_count(&other, &model, 2);
    assert_message(&message, &model, 2);
    assert_mailbox(&mailbox, &model, 1);
    assert_list(&messages, &model, 1);
    let held: Vec<Id<Mailbox>> = model.mailboxes.iter().map(|&raw| id(raw)).collect();
    assert_eq!(*mailboxes.state.lock().unwrap(), held, "the mailboxes");
    rig.finish();
}

#[test]
fn every_view_ends_at_the_model() {
    shuttle::check_random(every_view_ends_at_the_model_body, BUSY_SCHEDULES);
}

/// An opening reads in the snapshot that takes the slot's changes, and those changes concern the
/// views already open too. The thread is held, so that the commits and the opening reach it
/// together; no other order of the threads is needed.
#[test]
fn an_opening_tells_the_views_already_open_what_it_took() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let first = rig.ask.count(1, &roomy);
            rig.ask.settle(Seq::new(0));
            let release = rig.ask.stall();
            let last = rig.write.commits(4);
            let second = rig.ask.count(2, &roomy);
            drop(release);
            rig.ask.settle(last);
            let model = rig.model();
            assert_count(&first, &model, 1);
            assert_count(&second, &model, 2);
            rig.finish();
        },
        DIRECTED_SCHEDULES,
    );
}

/// The body of the alignment test: commits are made while views open, wait and read.
fn aligned_with_the_commit_taken() {
    let rig = Rig::start();
    let write = rig.write.clone();
    let committer = thread::spawn(move || write.commits(40));
    let roomy = Dial::roomy();
    let count = rig.ask.count(1, &roomy);
    // Commits made while the thread is held reach it as one range.
    let release = rig.ask.stall();
    let message = rig.ask.message(3, &roomy);
    drop(release);
    let last = committer.join().unwrap();
    let held = rig.write.commits(6);
    assert_eq!(held.get(), last.get().saturating_add(6), "six more");
    rig.ask.settle(held);
    let model = rig.model();
    assert_count(&count, &model, 1);
    assert_message(&message, &model, 3);
    assert!(
        rig.tally.brought.load(Ordering::SeqCst) >= 2,
        "the audit saw the views brought up to date"
    );
    rig.finish();
}

/// Random schedules rarely let the writer publish two commits while the views thread waits for
/// the first, which is the case that shows a commit merged into the wrong value. A schedule that
/// keeps one thread ahead for long stretches reaches it, so both are run.
#[test]
fn a_view_is_read_at_exactly_the_commit_taken_up_to() {
    shuttle::check_random(aligned_with_the_commit_taken, RUN_SCHEDULES);
    shuttle::check_pct(aligned_with_the_commit_taken, RUN_SCHEDULES, 3);
}

#[test]
fn commits_without_a_pause_do_not_keep_a_view_behind() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let count = rig.ask.count(1, &roomy);
            let write = rig.write.clone();
            let ask = rig.ask.clone();
            let committer = thread::spawn(move || {
                for number in 1..=200_u64 {
                    let seq = write.commit();
                    if number % 10 == 0 {
                        ask.settle(seq);
                    }
                }
            });
            committer.join().unwrap();
            rig.ask.settle(Seq::new(200));
            assert_count(&count, &rig.model(), 1);
            let shared = Arc::clone(&rig.shared);
            let tally = Arc::clone(&rig.tally);
            // The thread may begin one more snapshot after the settle; it is read once it ends.
            rig.finish();
            assert_eq!(
                shared.begun.load(Ordering::SeqCst),
                tally.brought.load(Ordering::SeqCst),
                "one snapshot for each time the views were brought up to date"
            );
        },
        NO_PAUSE_SCHEDULES,
    );
}

#[test]
fn a_commit_that_changes_nothing_leaves_no_view_waiting() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let count = rig.ask.count(1, &roomy);
            // Commit 5 changes nothing. The request to settle is made before the commits, so
            // that no wake but the commits' own can end the thread's wait: a commit that wakes
            // nobody leaves every other thread unable to run, which `shuttle` reports.
            let done = rig.ask.settling(Seq::new(5));
            let _: Seq = rig.write.commits(5);
            done.recv().unwrap();
            assert_count(&count, &rig.model(), 1);
            let then = rig.ask.settling(Seq::new(6));
            let _: Seq = rig.write.commits(1);
            then.recv().unwrap();
            assert_count(&count, &rig.model(), 1);
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn a_full_sink_never_holds_the_writer() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let shut = Dial::shut();
            let _watch = rig.ask.count(1, &shut);
            for number in 1..=100 {
                assert_eq!(rig.write.commit(), Seq::new(number), "every commit replies");
            }
            rig.finish();
        },
        RUN_SCHEDULES,
    );
}

#[test]
fn a_close_ends_a_wait_on_a_sink_with_no_room() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let shut = Dial::shut();
            let stuck = rig.ask.count(1, &shut);
            let roomy = Dial::roomy();
            let second = rig.ask.count(1, &roomy);
            rig.ask.close(&stuck);
            let last = rig.write.commits(4);
            rig.ask.settle(last);
            assert_count(&second, &rig.model(), 1);
            let tries = shut.tries();
            let later = rig.write.commits(3);
            rig.ask.settle(later);
            assert_eq!(
                shut.tries(),
                tries,
                "the closed view is offered nothing more"
            );
            assert_eq!(shut.taken(), 0, "and it never had room");
            rig.finish();
        },
        SCHEDULES,
    );
}

/// Opens two counts with room and brings them to commit 8. Then shuts both sinks and makes
/// commit 9, which creates a message in each mailbox and so moves both counts. Returns when both
/// sinks have refused, so that each view keeps an item.
fn two_counts_each_with_an_item_kept(rig: &Rig) -> (Watch<Count>, Watch<Count>) {
    let first = rig.ask.count(1, &Dial::roomy());
    let second = rig.ask.count(2, &Dial::roomy());
    let eighth = rig.write.commits(8);
    rig.ask.settle(eighth);
    first.dial.shut_now();
    second.dial.shut_now();
    let _: Seq = rig.write.commit();
    until(|| first.dial.refused() >= 1 && second.dial.refused() >= 1);
    (first, second)
}

fn two_full_sinks_are_closed_in_turn_with_the_queue_full_body() {
    let rig = Rig::start();
    let (first, second) = two_counts_each_with_an_item_kept(&rig);
    // The queue is filled with requests for rows of the first view.
    while rig.ask.try_ask(Request::Rows(first.id, rows_asked())) {}
    let closer = {
        let ask = rig.ask.clone();
        let marks = [Mark::clone(&first.mark), Mark::clone(&second.mark)];
        thread::spawn(move || {
            for mark in marks {
                mark.store(true, Ordering::SeqCst);
                ask.waker.nudge();
            }
        })
    };
    closer.join().unwrap();
    let roomy = Dial::roomy();
    let third = rig.ask.count(1, &roomy);
    let last = rig.write.commits(4);
    rig.ask.settle(last);
    assert_count(&third, &rig.model(), 1);
    let tries = (first.dial.tries(), second.dial.tries());
    let later = rig.write.commits(3);
    rig.ask.settle(later);
    assert_eq!(
        (first.dial.tries(), second.dial.tries()),
        tries,
        "neither closed view is offered anything more"
    );
    rig.finish();
}

#[test]
fn two_full_sinks_are_closed_in_turn_with_the_queue_full() {
    shuttle::check_random(
        two_full_sinks_are_closed_in_turn_with_the_queue_full_body,
        BUSY_SCHEDULES,
    );
}

#[test]
fn a_view_whose_sink_refuses_is_offered_again_when_another_takes() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let (first, second) = two_counts_each_with_an_item_kept(&rig);
            let taken = (first.dial.taken(), second.dial.taken());
            second.dial.open();
            until(|| second.dial.taken() > taken.1);
            // Nothing wakes the thread now but its own wait for the first sink.
            first.dial.open();
            until(|| first.dial.taken() > taken.0);
            let model = rig.model();
            assert_count(&first, &model, 1);
            assert_count(&second, &model, 2);
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn nothing_is_begun_while_an_item_is_kept() {
    shuttle::check_random(
        || {
            let begun_at_refusal = Arc::new(AtomicUsize::new(0));
            let begun_at_taking = Arc::new(AtomicUsize::new(0));
            let rig = Rig::start();
            // A view that keeps nothing comes first, so that looking at it alone is not enough.
            let roomy = rig.ask.count(1, &Dial::roomy());
            let dial = {
                let shared = Arc::clone(&rig.shared);
                let noted = Arc::clone(&begun_at_refusal);
                Dial::watched(3, move |refused| {
                    if refused == 1 {
                        noted.store(shared.begun.load(Ordering::SeqCst), Ordering::SeqCst);
                    }
                })
            };
            let watch = {
                let shared = Arc::clone(&rig.shared);
                let noted = Arc::clone(&begun_at_taking);
                let id = rig.ask.fresh_id();
                rig.ask.open_as(
                    id,
                    &dial,
                    Vec::new(),
                    move |state: &mut Vec<Event>, sent: ListSent<Message>| {
                        if state.is_empty() {
                            noted.store(shared.begun.load(Ordering::SeqCst), Ordering::SeqCst);
                        }
                        take_rows(state, sent);
                    },
                    empty_list,
                )
            };
            rig.ask.rows(watch.id);
            rig.ask.rows(watch.id);
            let later = rig.write.commits(3);
            rig.ask.settle(later);
            assert_eq!(
                begun_at_refusal.load(Ordering::SeqCst),
                begun_at_taking.load(Ordering::SeqCst),
                "no snapshot was begun between the first refusal and the taking"
            );
            let events = watch.state.lock().unwrap();
            assert_eq!(events.first(), Some(&Event::Reset), "the reset comes first");
            assert_eq!(events.len(), 3, "and a row answer for each request follows");
            assert_count(&roomy, &rig.model(), 1);
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn a_view_opened_again_under_its_identifier_is_the_new_one() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let shut = Dial::shut();
            let old = rig.ask.count(1, &shut);
            rig.ask.close(&old);
            let roomy = Dial::roomy();
            let new = rig.ask.count_as(old.id, 1, &roomy);
            let last = rig.write.commits(4);
            rig.ask.settle(last);
            assert_count(&new, &rig.model(), 1);
            let tries = shut.tries();
            let later = rig.write.commits(3);
            rig.ask.settle(later);
            assert_count(&new, &rig.model(), 1);
            assert_eq!(shut.tries(), tries, "the old view is offered nothing more");
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn stopping_returns_with_the_queue_full_and_a_sink_full() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let shut = Dial::shut();
            let watch = rig.ask.count(1, &shut);
            while rig.ask.try_ask(Request::Rows(watch.id, rows_asked())) {}
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn no_frame_is_open_while_the_thread_waits_for_a_sink() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let dial = {
                let shared = Arc::clone(&rig.shared);
                Dial::watched(3, move |refused| {
                    if refused > 1 {
                        assert_eq!(
                            shared.open.load(Ordering::SeqCst),
                            0,
                            "a snapshot is open while the thread waits for a sink"
                        );
                    }
                })
            };
            let watch = rig.ask.count(1, &dial);
            let last = rig.write.commits(4);
            rig.ask.settle(last);
            assert_eq!(dial.refused.load(Ordering::SeqCst), 3, "three refusals");
            assert_count(&watch, &rig.model(), 1);
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn what_is_kept_for_a_view_is_one_change() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let shut = Dial::shut();
            let watch = rig.ask.count(1, &shut);
            let last = rig.write.commits(100);
            shut.open();
            rig.ask.settle(last);
            assert_count(&watch, &rig.model(), 1);
            assert_eq!(
                rig.tally.longest.load(Ordering::SeqCst),
                1,
                "a view keeps the item of one change"
            );
            rig.finish();
        },
        RUN_SCHEDULES,
    );
}

#[test]
fn requests_and_commits_are_both_served() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let watch = rig.ask.rows_view(&roomy);
            let count = rig.ask.count(1, &roomy);
            let asking = {
                let ask = rig.ask.clone();
                let view = watch.id;
                thread::spawn(move || {
                    for _ in 0_u8..30 {
                        ask.rows(view);
                    }
                })
            };
            let write = rig.write.clone();
            let committing = thread::spawn(move || write.commits(30));
            asking.join().unwrap();
            let last = committing.join().unwrap();
            rig.ask.settle(last);
            assert_count(&count, &rig.model(), 1);
            let events = watch.state.lock().unwrap().len();
            assert_eq!(events, 31, "the reset and a row answer for every request");
            rig.finish();
        },
        LONG_SCHEDULES,
    );
}

/// Each answer to a request for rows is refused once. A loop that reads the next request as soon
/// as the answer is taken, before it looks for a commit, leaves the count behind for as long as
/// requests keep coming.
#[test]
fn a_commit_is_taken_between_requests_whose_answers_are_refused_once() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let halting = Dial::halting();
            let watch = rig.ask.rows_view(&halting);
            let answered_at_change = Arc::new(Mutex::new(Vec::new()));
            let count = {
                let answers = Arc::clone(&halting);
                let noted = Arc::clone(&answered_at_change);
                rig.ask.open_as(
                    rig.ask.fresh_id(),
                    &Dial::roomy(),
                    Count::new(0),
                    move |state: &mut Count, diff: AggregateDiff| {
                        locked(&noted).push(answers.taken());
                        take_count(state, diff);
                    },
                    |sink| {
                        Opening::Count(
                            AggregateDefinition::MessageCount(MessageFilter::new(id(2), None)),
                            sink,
                        )
                    },
                )
            };
            rig.ask.settle(Seq::new(0));
            let before = halting.taken();
            // The requests and the commit all wait behind the stall, so the loop finds them
            // together.
            let stalled = rig.ask.stall();
            for _ in 0_u8..8 {
                rig.ask.rows(watch.id);
            }
            let last = rig.write.commit();
            drop(stalled);
            rig.ask.settle(last);
            assert_count(&count, &rig.model(), 2);
            assert_eq!(
                *locked(&answered_at_change),
                [before, succ_of(before)],
                "the count's change came after one answer, not after all eight"
            );
            let events = watch.state.lock().unwrap().len();
            assert_eq!(events, 9, "the reset and a row answer for every request");
            rig.finish();
        },
        DIRECTED_SCHEDULES,
    );
}

#[test]
fn more_requests_than_one_turn_does_are_all_read() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let watch = rig.ask.rows_view(&roomy);
            let mut askers = Vec::new();
            for _ in 0_u8..2 {
                let ask = rig.ask.clone();
                let view = watch.id;
                askers.push(thread::spawn(move || {
                    for _ in 0..VIEWS_QUEUE + 6 {
                        ask.rows(view);
                    }
                }));
            }
            for asker in askers {
                asker.join().unwrap();
            }
            rig.ask.settle(Seq::new(0));
            let events = watch.state.lock().unwrap().len();
            assert_eq!(
                events,
                1 + 2 * (VIEWS_QUEUE + 6),
                "the reset and an answer for each request"
            );
            rig.finish();
        },
        LONG_SCHEDULES,
    );
}

#[test]
fn nothing_is_offered_after_the_mark_is_seen() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let mark = Mark::default();
            let id = rig.ask.fresh_id();
            let (sink, _state) = recording(&roomy, Count::new(0), {
                let owner_mark = Mark::clone(&mark);
                move |state: &mut Count, diff: AggregateDiff| {
                    take_count(state, diff);
                    owner_mark.store(true, Ordering::SeqCst);
                }
            });
            rig.ask.ask(Request::Open(
                id,
                Opening::Count(
                    AggregateDefinition::MessageCount(MessageFilter::new(self::id(1), None)),
                    sink,
                ),
                mark,
            ));
            let last = rig.write.commits(6);
            rig.ask.settle(last);
            assert_eq!(
                roomy.tries(),
                1,
                "the sink set the mark while taking the first item"
            );
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn with_no_view_open_nothing_is_begun() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let last = rig.write.commits(20);
            assert_eq!(last, Seq::new(20), "twenty commits");
            let shared = Arc::clone(&rig.shared);
            let tally = Arc::clone(&rig.tally);
            rig.finish();
            assert_eq!(
                shared.begun.load(Ordering::SeqCst),
                0,
                "no snapshot was begun"
            );
            assert!(
                tally.turns.load(Ordering::SeqCst) <= 21,
                "no more turns than commits and the wake that stops the thread"
            );
        },
        BUSY_SCHEDULES,
    );
}

#[test]
fn a_record_absent_before_and_after_everything_sends_nothing() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            rig.shared.flood.store(3, Ordering::SeqCst);
            let roomy = Dial::roomy();
            let quiet = Dial::roomy();
            let absent = rig.ask.message(99, &quiet);
            let present = rig.ask.message(2, &roomy);
            let last = rig.write.commits(4);
            rig.ask.settle(last);
            assert_eq!(absent.dial.taken(), 1, "only its first state");
            assert!(
                rig.tally.everything.load(Ordering::SeqCst) > 0,
                "the views were told to read everything again"
            );
            assert_message(&absent, &rig.model(), 99);
            assert_message(&present, &rig.model(), 2);
            rig.finish();
        },
        FLOOD_SCHEDULES,
    );
}

#[test]
fn a_failing_read_ends_the_view_once() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let failing = Dial::roomy();
            let first = rig.ask.count(1, &roomy);
            let doomed = rig.ask.count(2, &failing);
            let record = rig.ask.message(2, &roomy);
            rig.ask.settle(Seq::new(0));
            rig.shared.failing.store(2, Ordering::SeqCst);
            // Commit 1 creates message 1, which belongs to mailbox 2.
            let last = rig.write.commits(4);
            rig.ask.settle(last);
            let model = rig.model();
            assert_count(&first, &model, 1);
            assert_message(&record, &model, 2);
            assert_eq!(
                failing.faults(),
                [ViewFault::Database {
                    class: DatabaseClass::Io,
                    code: 0_i32
                }],
                "told once"
            );
            let tries = failing.tries();
            let later = rig.write.commits(3);
            rig.ask.settle(later);
            assert_eq!(failing.tries(), tries, "nothing is offered after");
            assert_eq!(doomed.dial.faults().len(), 1, "and it is not told again");
            rig.finish();
        },
        BUSY_SCHEDULES,
    );
}

#[test]
fn a_view_that_cannot_be_read_at_its_opening_ends_at_once() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            rig.shared.failing.store(2, Ordering::SeqCst);
            let failing = Dial::roomy();
            let _doomed = rig.ask.count(2, &failing);
            let roomy = Dial::roomy();
            let other = rig.ask.count(1, &roomy);
            let later = rig.write.commits(3);
            rig.ask.settle(later);
            assert_eq!(failing.faults().len(), 1, "told once");
            assert_eq!(failing.tries(), 0, "never offered anything");
            assert_count(&other, &rig.model(), 1);
            rig.finish();
        },
        SCHEDULES,
    );
}

/// The handle of a store over the rig's thread.
fn handle(rig: &Rig) -> Views {
    Views {
        requests: rig.ask.asks.clone(),
        waker: rig.ask.waker.clone(),
        register: Arc::default(),
        #[cfg(feature = "testing")]
        ran: Arc::default(),
    }
}

/// Opens the count of mailbox 1 under `name`.
fn open_count(
    views: &Views,
    name: Id<ViewDefinition>,
) -> (Result<(), OpenError>, Arc<Mutex<Count>>) {
    let (sink, state) = recording(&Dial::roomy(), Count::new(0), take_count);
    let count = AggregateDefinition::MessageCount(MessageFilter::new(id(1), None));
    (views.open_count(name, count, sink), state)
}

/// Commits, and checks that the count `state` follows.
fn assert_follows(rig: &Rig, views: &Views, state: &Arc<Mutex<Count>>) {
    let last = rig.write.commits(4);
    views.settle(last).unwrap();
    assert_eq!(
        *state.lock().unwrap(),
        Count::new(rig.model().count(1)),
        "the view follows the commits"
    );
}

/// A caller may be stopped between entering an identifier and queueing its opening, while
/// another closes the identifier and opens it again: the earlier opening then comes last.
#[test]
fn an_opening_closed_before_it_is_read_leaves_the_later_view_alone() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let views = handle(&rig);
            let name = rig.ask.fresh_id();
            let (outcome, state) = open_count(&views, name);
            assert_eq!(outcome, Ok(()), "the later opening is queued first");
            let closed = Mark::default();
            closed.store(true, Ordering::SeqCst);
            let (sink, untouched) = recording(&Dial::roomy(), Count::new(0), take_count);
            let count = AggregateDefinition::MessageCount(MessageFilter::new(id(1), None));
            rig.ask
                .ask(Request::Open(name, Opening::Count(count, sink), closed));
            assert_follows(&rig, &views, &state);
            assert_eq!(
                *untouched.lock().unwrap(),
                Count::new(0),
                "nothing is sent to the earlier one"
            );
            rig.finish();
        },
        DIRECTED_SCHEDULES,
    );
}

/// An identifier that can be entered again belongs to a view whose mark is set, whatever the
/// order of the close, the next opening and the views thread.
#[test]
fn an_identifier_is_free_only_once_its_view_is_marked() {
    let body = || {
        let rig = Rig::start();
        let views = handle(&rig);
        let name = rig.ask.fresh_id();
        let (first, _state) = open_count(&views, name);
        assert_eq!(first, Ok(()), "a free identifier");
        views.settle(Seq::new(0)).unwrap();
        let closer = {
            let shared = views.clone();
            thread::spawn(move || shared.close(name))
        };
        let (crossing, crossed) = open_count(&views, name);
        match crossing {
            Ok(()) => assert_follows(&rig, &views, &crossed),
            Err(error) => assert_eq!(error, OpenError::AlreadyOpen, "not closed yet"),
        }
        closer.join().unwrap();
        rig.finish();
    };
    shuttle::check_random(body, SCHEDULES);
    shuttle::check_pct(body, SCHEDULES, 3);
}

#[test]
fn a_stalled_thread_takes_at_once_what_was_committed_meanwhile() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let views = handle(&rig);
            let count = rig.ask.count(1, &Dial::roomy());
            rig.ask.settle(Seq::new(0));
            let stalled = views.stall();
            let before = rig.tally.brought.load(Ordering::SeqCst);
            let last = rig.write.commits(4);
            drop(stalled);
            views.settle(last).unwrap();
            assert_count(&count, &rig.model(), 1);
            assert_eq!(
                rig.tally.brought.load(Ordering::SeqCst),
                before + 1,
                "four commits in one bringing up to date"
            );
            rig.finish();
        },
        SCHEDULES,
    );
}

/// A caller may wait for room in the queue while a sink holds the thread. Closing that sink's
/// view is what makes room, so the close must not wait for the caller.
#[test]
fn a_close_frees_a_caller_that_waits_for_room() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let views = handle(&rig);
            let (held, waiting) = (rig.ask.fresh_id(), rig.ask.fresh_id());
            let (sink, _state) = recording(&Dial::shut(), Presence::Absent, take_record);
            views.open_message(held, id(1), sink).unwrap();
            let none = IdList::new(Vec::new()).unwrap();
            while views.rows(waiting, none.clone()).is_ok() {}
            let opener = {
                let shared = views.clone();
                thread::spawn(move || open_count(&shared, waiting).0)
            };
            views.close(held);
            assert_eq!(opener.join().unwrap(), Ok(()), "there is room again");
            views.settle(Seq::new(0)).unwrap();
            rig.finish();
        },
        LONG_SCHEDULES,
    );
}

/// Openers that wait for room are let go when the thread ends.
#[test]
fn the_end_of_the_thread_frees_the_callers_that_wait_for_room() {
    shuttle::check_random(
        || {
            let mut rig = Rig::start();
            let views = handle(&rig);
            let _watch = rig.ask.count(1, &Dial::shut());
            let opener = {
                let shared = views.clone();
                thread::spawn(move || {
                    for raw in 100..200 {
                        let (sink, _state) =
                            recording(&Dial::roomy(), Presence::Absent, take_record);
                        match shared.open_message(id(raw), id(raw), sink) {
                            Ok(()) => {}
                            Err(error) => return Some((error, raw)),
                        }
                    }
                    None
                })
            };
            rig.stop_views();
            let (error, raw) = opener
                .join()
                .unwrap()
                .expect("the queue holds fewer requests than were sent");
            assert_eq!(error, OpenError::Closed, "the caller is told");
            let (sink, _state) = recording(&Dial::roomy(), Presence::Absent, take_record);
            assert_eq!(
                views.open_message(id(raw), id(raw), sink),
                Err(OpenError::Closed),
                "a refused opening leaves its identifier free"
            );
            assert_eq!(views.settle(Seq::new(0)), Err(StoreError::Closed), "settle");
            rig.finish();
        },
        BUSY_SCHEDULES,
    );
}

/// A store that closes waits for the read of one view at most.
#[test]
fn a_stop_ends_the_upkeep_between_two_views() {
    shuttle::check_random(
        || {
            let mut rig = Rig::start();
            let stop = Arc::clone(&rig.stopping);
            let name = rig.ask.fresh_id();
            let _first = rig.ask.open_as(
                name,
                &Dial::roomy(),
                Count::new(0),
                move |state: &mut Count, diff: AggregateDiff| {
                    take_count(state, diff);
                    if *state != Count::new(0) {
                        stop.store(true, Ordering::SeqCst);
                    }
                },
                |sink| {
                    Opening::Count(
                        AggregateDefinition::MessageCount(MessageFilter::new(id(2), None)),
                        sink,
                    )
                },
            );
            let _second = rig.ask.count(1, &Dial::roomy());
            rig.ask.settle(Seq::new(0));
            let before = rig.shared.counts_read.load(Ordering::SeqCst);
            // Commit 1 changes the count of mailbox 2, whose sink stops the store.
            let _: Seq = rig.write.commit();
            rig.join_views();
            assert_eq!(
                rig.shared.counts_read.load(Ordering::SeqCst),
                before + 1,
                "the second view was not read"
            );
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn the_loop_runs_with_no_probe() {
    shuttle::check_random(
        || {
            let rig = Rig::start_with(false);
            let roomy = Dial::roomy();
            let count = rig.ask.count(1, &roomy);
            let last = rig.write.commits(4);
            rig.ask.settle(last);
            assert_count(&count, &rig.model(), 1);
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn a_request_left_in_the_queue_is_read_without_another_wake() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let refusing = Dial::watched(1, |_| {});
            let (sink, _state) = recording(&refusing, Count::new(0), take_count);
            let definition = AggregateDefinition::MessageCount(MessageFilter::new(id(1), None));
            rig.ask.put(Request::Open(
                rig.ask.fresh_id(),
                Opening::Count(definition, sink),
                Mark::default(),
            ));
            let (reply_to, reply) = mpsc::sync_channel(1);
            rig.ask.put(Request::Settle(Seq::new(0), reply_to));
            // One wake for both. The first request leaves an item kept, so the turn stops
            // before the second, and only the thread's own nudge brings it back to read it.
            rig.ask.waker.nudge();
            reply.recv().unwrap();
            assert_eq!(refusing.taken(), 1, "the item was taken in the end");
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn the_loop_returns_when_the_writer_ends_first() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let count = rig.ask.count(1, &roomy);
            let last = rig.write.commits(3);
            rig.ask.settle(last);
            assert_count(&count, &rig.model(), 1);
            rig.finish_writer_first();
        },
        SCHEDULES,
    );
}

#[test]
fn a_stop_set_in_the_middle_of_a_turn_without_a_nudge_ends_the_loop() {
    shuttle::check_random(
        || {
            let mut rig = Rig::start();
            let roomy = Dial::roomy();
            let stop = Arc::clone(&rig.stopping);
            let id = rig.ask.fresh_id();
            let _watch = rig.ask.open_as(
                id,
                &roomy,
                Count::new(0),
                move |state: &mut Count, diff: AggregateDiff| {
                    take_count(state, diff);
                    if *state != Count::new(0) {
                        // The sink takes the first change, and the store is closed at that
                        // moment, by an owner that does not wake the thread.
                        stop.store(true, Ordering::SeqCst);
                    }
                },
                |sink| {
                    Opening::Count(
                        AggregateDefinition::MessageCount(MessageFilter::new(self::id(2), None)),
                        sink,
                    )
                },
            );
            rig.ask.settle(Seq::new(0));
            // Commit 1 puts message 1 in mailbox 2, which the count reads in the snapshot. The
            // turn has read its requests by then, so only the check at the top of the next
            // turn can see the stop before the thread parks.
            let _: Seq = rig.write.commit();
            rig.join_views();
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn a_stop_ends_the_turn_between_requests() {
    shuttle::check_random(
        || {
            let mut rig = Rig::start();
            let roomy = Dial::roomy();
            let stop = Arc::clone(&rig.stopping);
            let id = rig.ask.fresh_id();
            let watch = rig.ask.open_as(
                id,
                &roomy,
                Vec::new(),
                move |state: &mut Vec<Event>, sent: ListSent<Message>| {
                    take_rows(state, sent);
                    if state
                        .last()
                        .is_some_and(|event| matches!(event, Event::Rows(_)))
                    {
                        // The first answer to a request for rows stops the store.
                        stop.store(true, Ordering::SeqCst);
                    }
                },
                empty_list,
            );
            for _ in 0_u8..5 {
                // The thread may have stopped, and then the queue refuses the request.
                drop(rig.ask.asks.send(Request::Rows(watch.id, rows_asked())));
                rig.ask.waker.nudge();
            }
            rig.join_views();
            assert_eq!(
                watch.state.lock().unwrap().len(),
                2,
                "the reset and one answer: the other requests were not read"
            );
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn requests_for_rows_with_nothing_published_begin_no_snapshot_for_upkeep() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let watch = rig.ask.rows_view(&roomy);
            rig.ask.settle(Seq::new(0));
            let before = rig.shared.begun.load(Ordering::SeqCst);
            for _ in 0_u8..10 {
                rig.ask.rows(watch.id);
            }
            rig.ask.settle(Seq::new(0));
            let shared = Arc::clone(&rig.shared);
            let tally = Arc::clone(&rig.tally);
            rig.finish();
            assert_eq!(
                shared.begun.load(Ordering::SeqCst),
                before + 10,
                "one snapshot for each request for rows, none for upkeep"
            );
            assert_eq!(tally.brought.load(Ordering::SeqCst), 1, "only the opening");
        },
        SCHEDULES,
    );
}

#[test]
fn a_snapshot_that_cannot_begin_ends_every_view() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let first = Dial::roomy();
            let second = Dial::roomy();
            let _count = rig.ask.count(1, &first);
            let _message = rig.ask.message(2, &second);
            rig.ask.settle(Seq::new(0));
            rig.shared.begin_fails.store(true, Ordering::SeqCst);
            let opened = Dial::roomy();
            let _late = rig.ask.count(1, &opened);
            let _: Seq = rig.write.commits(1);
            let fault = ViewFault::Database {
                class: DatabaseClass::Io,
                code: 0_i32,
            };
            until(|| {
                [&first, &second, &opened]
                    .iter()
                    .all(|dial| !dial.faults().is_empty())
            });
            rig.shared.begin_fails.store(false, Ordering::SeqCst);
            for dial in [&first, &second, &opened] {
                assert_eq!(dial.faults(), [fault], "told once");
            }
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn a_view_closed_while_its_read_fails_is_not_told() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let closed = Dial::roomy();
            let other = rig.ask.count(1, &roomy);
            let doomed = rig.ask.count(2, &closed);
            rig.ask.settle(Seq::new(0));
            *locked(&rig.shared.mark_on_failure) = Some(Mark::clone(&doomed.mark));
            rig.shared.failing.store(2, Ordering::SeqCst);
            let last = rig.write.commits(1);
            rig.ask.settle(last);
            assert_count(&other, &rig.model(), 1);
            assert!(
                closed.faults().is_empty(),
                "the owner closed the view as its read failed: nothing is told"
            );
            rig.finish();
        },
        SCHEDULES,
    );
}

/// What a record's sink took, item by item.
fn take_diffs(state: &mut Vec<RecordDiff>, sent: RecordSent<Message>) {
    let RecordSent { diff, entity } = sent;
    drop(entity);
    state.push(diff);
}

#[test]
fn a_record_sends_each_change_and_its_presence_changes() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let roomy = Dial::roomy();
            let id = rig.ask.fresh_id();
            let watch = rig.ask.open_as(id, &roomy, Vec::new(), take_diffs, |sink| {
                Opening::Message(self::id(1), sink)
            });
            rig.ask.settle(Seq::new(0));
            // Message 1 is created by commit 1, updated by commit 6 and destroyed by commit 8.
            // Each commit is settled alone, so that none shares an item with another.
            for _ in 0_u8..8 {
                let seq = rig.write.commit();
                rig.ask.settle(seq);
            }
            assert_eq!(
                *watch.state.lock().unwrap(),
                [
                    RecordDiff::Reset(Presence::Absent),
                    RecordDiff::Reset(Presence::Present),
                    RecordDiff::Changed,
                    RecordDiff::Reset(Presence::Absent),
                ],
                "the first state, the creation, the update and the destruction"
            );
            rig.finish();
        },
        SCHEDULES,
    );
}

#[test]
fn a_view_marked_during_the_turn_is_not_read() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let victim = Arc::new(Mutex::new(None::<Mark>));
            let first_dial = Dial::roomy();
            let id = rig.ask.fresh_id();
            // The first view's sink closes the second view as it takes an item.
            let _first = rig.ask.open_as(
                id,
                &first_dial,
                Count::new(0),
                {
                    let closing = Arc::clone(&victim);
                    move |state: &mut Count, diff: AggregateDiff| {
                        take_count(state, diff);
                        if let Some(mark) = &*locked(&closing) {
                            mark.store(true, Ordering::SeqCst);
                        }
                    }
                },
                |sink| {
                    Opening::Count(
                        AggregateDefinition::MessageCount(MessageFilter::new(self::id(2), None)),
                        sink,
                    )
                },
            );
            let second = rig.ask.count(1, &Dial::roomy());
            rig.ask.settle(Seq::new(0));
            *locked(&victim) = Some(Mark::clone(&second.mark));
            let before = rig.shared.counts_read.load(Ordering::SeqCst);
            // Commit 1 changes the count of mailbox 2 only, which the first view reads.
            let last = rig.write.commits(1);
            rig.ask.settle(last);
            assert_eq!(
                rig.shared.counts_read.load(Ordering::SeqCst),
                before + 1,
                "the view closed during the turn was not read"
            );
            rig.finish();
        },
        SCHEDULES,
    );
}

mod slow;
