// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The views loop under many orders of its threads, over a model of the store.
//!
//! The real writer loop and slot run beside the views thread. What a commit does is a model,
//! changed under a lock and logged with its change set, and a snapshot is a copy of the model.
//! A record is "present" when the model holds it, and the fake reads it as a row that cannot be
//! decoded, which the loop treats as a present entity: no test needs to build an entity.

use std::collections::{BTreeMap, BTreeSet};

use zganda_domain::change::{ChangeSet, ChangeSetParts, Changes};
use zganda_domain::diff::{apply_aggregate, apply_record};
use zganda_domain::kind::Kind;
use zganda_domain::view::{Direction, MessageFilter, MessageSort, MessageSortKey};

use super::*;
use crate::batch::Batch;
use crate::bounds::WRITER_QUEUE;
use crate::error::DatabaseClass;
use crate::publish::Slot;
use crate::sync::atomic::{AtomicU64, AtomicUsize};
use crate::sync::{Arc, Mutex, MutexGuard, thread};
use crate::views::source::Rows;
use crate::writer::{self, Apply, Committed, Reply, Request as Write};

/// The schedules each test runs. Each takes well under a millisecond.
const SCHEDULES: usize = 1000;

/// The schedules of the tests that make a hundred commits or more: each schedule passes through
/// the same few orders of the threads many times over.
const LONG_SCHEDULES: usize = 250;

/// The schedules of the test that floods the slot: each commit it makes names thousands of
/// identifiers, and each snapshot copies them, so forty schedules take as long as a thousand
/// of the others.
const FLOOD_SCHEDULES: usize = 40;

/// The tuning the loop is run with. The loop reads none of it yet.
const TUNING: Tuning = Tuning {
    place_most: 256,
    diffs_most: 256,
    ids_most: 1024,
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
    /// Destroys a message.
    Destroy(u64),
    /// Updates a message that is left, if any.
    Touch,
}

/// An identifier is never used again, so each message is created once, updated while it lasts
/// and destroyed once: messages 1 to 3 are created by commits 1 to 3 and destroyed by commits 8,
/// 12 and 13. Every fifth commit changes nothing.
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
            _ => Plan::Touch,
        }
    }
}

fn succ(number: u64) -> u64 {
    number
        .checked_add(1)
        .expect("a test number does not overflow")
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
                if self.shared.failing.load(Ordering::SeqCst) == mailbox {
                    return Err(StoreError::Database {
                        class: DatabaseClass::Io,
                        code: 0,
                    });
                }
                Ok(Count::new(self.model.count(mailbox)))
            }
        }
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
    }
}

/// How a sink behaves and what it was offered.
struct Dial {
    /// How many more offers are refused.
    refusals: AtomicUsize,
    /// Whether every offer is refused.
    never: AtomicBool,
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

    /// A sink that refuses its first `refusals` offers and calls `on_refusal` at each.
    fn watched(refusals: usize, on_refusal: impl Fn(usize) + Send + Sync + 'static) -> Arc<Self> {
        Self::built(refusals, false, Some(Box::new(on_refusal)))
    }

    fn open(&self) {
        self.never.store(false, Ordering::SeqCst);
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
        let _: usize = self.tries.fetch_add(1, Ordering::SeqCst);
        let left = self.refusals.load(Ordering::SeqCst);
        let refuse = if self.never.load(Ordering::SeqCst) {
            true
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
        } else {
            let _: usize = self.taken.fetch_add(1, Ordering::SeqCst);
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

/// What a lazy list's sink saw.
#[derive(Debug, PartialEq, Eq)]
enum Event {
    Reset,
    Rows(usize),
}

fn take_rows(state: &mut Vec<Event>, sent: ListSent<Message>) {
    state.push(match sent {
        ListSent::Diff(ListDiff::Reset(_)) => Event::Reset,
        ListSent::Diff(_) => panic!("a lazy list that holds no rows sends only a reset"),
        ListSent::Rows(rows) => Event::Rows(rows.len()),
    });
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

    fn rows_view(&self, dial: &Arc<Dial>) -> Watch<Vec<Event>> {
        self.open_as(self.fresh_id(), dial, Vec::new(), take_rows, Opening::Rows)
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
        let (release, held) = mpsc::sync_channel(1);
        self.ask(Request::Stall(held));
        release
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
    views: thread::JoinHandle<()>,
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
            views,
        }
    }

    fn model(&self) -> Model {
        locked(&self.shared.model).clone()
    }

    /// Ends the writer, then stops the views thread and waits for both.
    fn finish(self) {
        let Self {
            write,
            ask,
            stopping,
            writer,
            views,
            shared: _,
            tally: _,
        } = self;
        drop(write);
        writer.join().unwrap();
        stopping.store(true, Ordering::SeqCst);
        ask.waker.nudge();
        views.join().unwrap();
        drop(ask);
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

#[test]
fn every_view_ends_at_the_model() {
    shuttle::check_random(
        || {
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
            rig.finish();
        },
        SCHEDULES,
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
    shuttle::check_random(aligned_with_the_commit_taken, LONG_SCHEDULES);
    shuttle::check_pct(aligned_with_the_commit_taken, LONG_SCHEDULES, 3);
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
        LONG_SCHEDULES,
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
        LONG_SCHEDULES,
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

#[test]
fn two_full_sinks_are_closed_in_turn_with_the_queue_full() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let shut = Dial::shut();
            let first = rig.ask.count(1, &shut);
            let second = rig.ask.count(2, &shut);
            // The queue is filled with requests for rows of the first view.
            while rig.ask.try_ask(Request::Rows(first.id, rows_asked())) {}
            rig.ask.close(&first);
            rig.ask.close(&second);
            let roomy = Dial::roomy();
            let third = rig.ask.count(1, &roomy);
            let last = rig.write.commits(4);
            rig.ask.settle(last);
            assert_count(&third, &rig.model(), 1);
            let tries = (shut.tries(), second.dial.tries());
            let later = rig.write.commits(3);
            rig.ask.settle(later);
            assert_eq!(
                (shut.tries(), second.dial.tries()),
                tries,
                "neither closed view is offered anything more"
            );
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
                    Opening::Rows,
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
        LONG_SCHEDULES,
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
                tally.turns.load(Ordering::SeqCst) <= 20,
                "no more turns than commits"
            );
        },
        SCHEDULES,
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
        SCHEDULES,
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

#[test]
fn a_list_ends_with_a_fault_until_lists_are_read() {
    shuttle::check_random(
        || {
            let rig = Rig::start();
            let dial = Dial::roomy();
            let (sink, _state) = recording(&dial, Vec::new(), take_rows);
            let view = ListView::new(
                MessageFilter::new(id(1), None),
                MessageSort::new(MessageSortKey::ReceivedAt, Direction::Ascending),
            );
            rig.ask.ask(Request::Open(
                rig.ask.fresh_id(),
                Opening::Messages(view, sink),
                Mark::default(),
            ));
            rig.ask.settle(Seq::new(0));
            assert_eq!(
                dial.faults(),
                [ViewFault::Store],
                "told once, and nothing was sent"
            );
            assert_eq!(dial.tries(), 0, "nothing offered");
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
