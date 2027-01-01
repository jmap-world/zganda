// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The source's thread: it holds the list of message identifiers and the mailbox forest, answers
//! the list's requests for rows, and, while playing, sends a fixed cycle of changes.
//!
//! The thread is owned by [`Source`], which stops it and joins it when dropped. Whatever the
//! thread is doing, it sees the stop within a few milliseconds: it waits for work with a bounded
//! wait, and on a full channel it retries rather than blocks, checking the stop between tries.
//! So dropping the source never waits on the GUI thread, which may be the one dropping it.

use core::fmt;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use core::time::Duration;
use std::collections::{BTreeSet, VecDeque};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Weak};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use zganda_domain::diff::{
    AggregateDiff, Changed, Inserted, ListDiff, Moved, Presence, RecordDiff, Removed, Reset,
};
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::number::{Count, ROW_MAX, Row, RowCount};
use zganda_models::delivery::{DELIVERY_BOUND, Deliverer};
use zganda_models::eager::EAGER_MOST;
use zganda_models::port::{Request, RequestSink};
use zganda_runtime::view::{EagerSent, ListSent, RecordSent};

use super::rows;

/// The most changes a second the source plays: more than a person can follow, and few enough
/// that a mistaken call cannot flood the GUI thread.
pub const MOST_PER_SECOND: u32 = 1_000;

/// The most rows the source holds.
///
/// Four times the million rows the views are measured on, so that larger lists can be tried,
/// while a mistaken call cannot make it hold [`ROW_MAX`] identifiers, 16 GiB of memory.
pub const MOST_ROWS: u32 = 4_000_000;

/// The rows from the top where the cycle's changes fall, so that a view opened at the top sees
/// each of them.
const WINDOW: usize = 40;

/// How long the thread waits for a request while paused before it looks at the stop again. A stop
/// also sends a word that ends the wait at once, unless the channel is full, when the thread has
/// work and looks at the stop after each item.
const IDLE_WAIT: Duration = Duration::from_millis(100);

/// How long the thread waits before it tries a full channel again: about what one drain of the
/// GUI thread takes to free room.
const FULL_WAIT: Duration = Duration::from_millis(1);

/// How many changes of the cycle pass between two times the record is shown absent.
const ABSENT_EVERY: u64 = 16;

/// What reaches the thread over its one channel.
enum Command {
    /// Rows the list asks for.
    Request(Request<Message>),
    /// Look at the stop and the rate again.
    Nudge,
}

/// Where the message list's requests go: the source's channel of [`DELIVERY_BOUND`] commands,
/// sent to without waiting.
pub struct SyntheticRequests {
    sender: SyncSender<Command>,
    /// How many requests the channel has taken.
    offered: Arc<AtomicU64>,
}

impl RequestSink<Message> for SyntheticRequests {
    fn offer(&self, request: Request<Message>) -> Result<(), Request<Message>> {
        match self.sender.try_send(Command::Request(request)) {
            Ok(()) => {
                let _: u64 = self.offered.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            Err(
                TrySendError::Full(Command::Request(back))
                | TrySendError::Disconnected(Command::Request(back)),
            ) => Err(back),
            Err(
                TrySendError::Full(Command::Nudge) | TrySendError::Disconnected(Command::Nudge),
            ) => {
                unreachable!("a request goes in, so a request comes back")
            }
        }
    }
}

/// Written by hand, as the channel's items have no place in it.
impl fmt::Debug for SyntheticRequests {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyntheticRequests")
            .field("offered", &self.offered.load(Ordering::Relaxed))
            .finish_non_exhaustive()
    }
}

/// One delivery's sending end, with what queues a drain of its inbox.
pub struct Outlet<T> {
    deliverer: Deliverer<T>,
    wake: Box<dyn Fn() + Send>,
}

impl<T> Outlet<T> {
    /// The end `deliverer`, whose sends call `wake` to queue a drain.
    #[must_use]
    pub fn new(deliverer: Deliverer<T>, wake: Box<dyn Fn() + Send>) -> Self {
        Self { deliverer, wake }
    }

    /// Sends `item` into a channel that is new, so that it has room.
    ///
    /// # Panics
    ///
    /// When the channel is full, which a new one never is.
    fn send_first(&self, item: T) {
        let sent = self.deliverer.try_send(item, || (self.wake)()).is_ok();
        assert!(sent, "a new channel has room for its first item");
    }

    /// Sends `item`, retrying while the channel is full, until it is taken or `stop` is set.
    /// Returns whether it was taken: an inbox that is gone takes every item quietly.
    fn send(&self, mut item: T, stop: &AtomicBool) -> bool {
        loop {
            match self.deliverer.try_send(item, || (self.wake)()) {
                Ok(()) => return true,
                Err(back) => {
                    if stop.load(Ordering::Acquire) {
                        return false;
                    }
                    item = back;
                    thread::sleep(FULL_WAIT);
                }
            }
        }
    }
}

/// Written by hand, as neither the items nor the wake can be shown.
impl<T> fmt::Debug for Outlet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Outlet").finish_non_exhaustive()
    }
}

/// The four deliveries the source sends into, one for each view.
#[derive(Debug)]
pub struct Outlets {
    /// The message list's changes and the rows it asked for, in one ordered stream.
    pub list: Outlet<ListSent<Message>>,
    /// The mailbox tree's changes, each with its rows.
    pub tree: Outlet<EagerSent<Mailbox>>,
    /// The message the record shows.
    pub record: Outlet<RecordSent<Message>>,
    /// The number of rows in the list.
    pub count: Outlet<AggregateDiff>,
}

/// What the owner and the thread share.
#[derive(Debug, Default)]
struct Control {
    /// Set once, when the owner wants the thread to end.
    stop: AtomicBool,
    /// The changes a second to play; 0 while paused.
    per_second: AtomicU32,
}

/// The source's thread and the means to steer it. Dropping it stops the thread and joins it.
pub struct Source {
    control: Arc<Control>,
    /// The thread's channel, through which a stop or a change of rate ends its wait.
    commands: SyncSender<Command>,
    offered: Arc<AtomicU64>,
    /// Alive exactly as long as the thread runs: the thread holds the only strong reference.
    running: Weak<()>,
    thread: Option<JoinHandle<()>>,
}

impl Source {
    /// Sends the first state of each view, a list of `rows` messages and a forest of `mailboxes`
    /// mailboxes, then starts the thread that answers requests and plays changes. Returns the
    /// source and the sink for the list's requests.
    ///
    /// The first state goes into the new channels before the thread starts, so that the views
    /// show it as soon as they are connected. `rows` is capped at [`MOST_ROWS`] and `mailboxes` at
    /// [`EAGER_MOST`].
    ///
    /// # Panics
    ///
    /// When the system cannot start a thread.
    #[must_use]
    pub fn start(rows: u32, mailboxes: usize, outlets: Outlets) -> (Self, SyntheticRequests) {
        let state = State::new(rows.min(MOST_ROWS));
        outlets.list.send_first(ListSent::Diff(ListDiff::Reset(
            Reset::new(state.ids.iter().copied().collect()).expect("at most ROW_MAX rows"),
        )));
        outlets.tree.send_first(forest(mailboxes.min(EAGER_MOST)));
        outlets.count.send_first(state.count());
        outlets.record.send_first(state.record());

        let (commands, receiver) = sync_channel(DELIVERY_BOUND);
        let offered = Arc::new(AtomicU64::new(0));
        let control = Arc::new(Control::default());
        let token = Arc::new(());
        let running = Arc::downgrade(&token);
        let thread_control = Arc::clone(&control);
        let thread = thread::Builder::new()
            .name("zganda-synthetic".to_owned())
            .spawn(move || {
                run(state, &outlets, &receiver, &thread_control);
                drop(token);
            })
            .expect("the system starts a thread");
        let requests = SyntheticRequests {
            sender: commands.clone(),
            offered: Arc::clone(&offered),
        };
        (
            Self {
                control,
                commands,
                offered,
                running,
                thread: Some(thread),
            },
            requests,
        )
    }

    /// Plays `per_second` changes a second, at least one and at most [`MOST_PER_SECOND`].
    pub fn play(&self, per_second: u32) {
        let rate = per_second.clamp(1, MOST_PER_SECOND);
        self.control.per_second.store(rate, Ordering::Release);
        self.nudge();
    }

    /// Stops playing changes; requests are still answered.
    pub fn pause(&self) {
        self.control.per_second.store(0, Ordering::Release);
        self.nudge();
    }

    /// Ends the thread's wait, if it waits. A full channel refuses the word, but then the thread
    /// has work and reads the control after each item.
    fn nudge(&self) {
        drop(self.commands.try_send(Command::Nudge));
    }

    /// How many requests the list has offered and the source has taken.
    #[must_use]
    pub fn requests_offered(&self) -> u64 {
        self.offered.load(Ordering::Relaxed)
    }

    /// A reference that can be upgraded exactly while the thread runs.
    #[must_use]
    pub fn running(&self) -> Weak<()> {
        Weak::clone(&self.running)
    }
}

/// Written by hand, as the channel's items have no place in it.
impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Source")
            .field("control", &self.control)
            .field("running", &(self.running.strong_count() > 0))
            .finish_non_exhaustive()
    }
}

impl Drop for Source {
    /// Stops the thread and waits for it to end. A panic of the thread is passed on: it is a bug
    /// in the source.
    fn drop(&mut self) {
        self.control.stop.store(true, Ordering::Release);
        self.nudge();
        if let Some(thread) = self.thread.take()
            && let Err(panic) = thread.join()
        {
            std::panic::resume_unwind(panic);
        }
    }
}

/// The mailbox tree's first state: mailboxes `1..=mailboxes` of the sample forest.
fn forest(mailboxes: usize) -> EagerSent<Mailbox> {
    let ids: Vec<Id<Mailbox>> = (1..=u64::try_from(mailboxes).expect("a count fits in u64"))
        .map(|raw| Id::from_raw(raw).expect("identifiers are numbered from one"))
        .collect();
    let rows = ids
        .iter()
        .map(|&id| (id, Ok(rows::mailbox(id, rows::parent(id)))))
        .collect();
    EagerSent {
        diff: ListDiff::Reset(Reset::new(ids).expect("at most EAGER_MOST rows")),
        rows,
    }
}

/// The list as the thread holds it.
struct State {
    /// The identifiers in row order. A double-ended queue, so that an insertion at the top does
    /// not move a million identifiers.
    ids: VecDeque<Id<Message>>,
    /// The rows whose flag a change has turned over; only rows in the list.
    flipped: BTreeSet<Id<Message>>,
    /// The identifier the next insertion takes.
    next: u64,
    /// How many changes have been played: the cycle's position.
    played: u64,
}

impl State {
    /// The list of messages `1..=rows`.
    fn new(rows: u32) -> Self {
        let ids = (1..=u64::from(rows))
            .map(|raw| Id::from_raw(raw).expect("identifiers are numbered from one"))
            .collect();
        Self {
            ids,
            flipped: BTreeSet::new(),
            next: u64::from(rows).saturating_add(1),
            played: 0,
        }
    }

    /// The content of row `id` as it now is.
    fn row(&self, id: Id<Message>) -> Message {
        rows::message_with(id, self.flipped.contains(&id))
    }

    /// The list's length, as the aggregate shows it.
    fn count(&self) -> AggregateDiff {
        AggregateDiff::Reset(Count::new(
            u64::try_from(self.ids.len()).expect("a length fits in u64"),
        ))
    }

    /// What the record shows: the message at the top, and at times nothing.
    fn record(&self) -> RecordSent<Message> {
        let absent = self.played.checked_rem(ABSENT_EVERY) == Some(ABSENT_EVERY.saturating_sub(1));
        match self.ids.front() {
            Some(&top) if !absent => RecordSent {
                diff: RecordDiff::Reset(Presence::Present),
                entity: Some(Ok(self.row(top))),
            },
            Some(_) | None => RecordSent {
                diff: RecordDiff::Reset(Presence::Absent),
                entity: None,
            },
        }
    }

    /// The row of the window that `turn` falls on, or `None` when the list is empty.
    fn in_window(&self, turn: u64) -> Option<usize> {
        let window = u64::try_from(self.ids.len().min(WINDOW)).expect("a window fits in u64");
        let place = turn.checked_rem(window)?;
        usize::try_from(place).ok()
    }

    /// The next change of the cycle, applied to the list: an insertion at the top, a removal, a
    /// move and a change, in turn. A step that does not fit the list, such as a move in a list of
    /// one row, is skipped.
    fn step(&mut self) -> Option<ListDiff<Message>> {
        let turn = self.played;
        self.played = self.played.saturating_add(1);
        let quarter = turn.div_euclid(4);
        match turn.checked_rem(4) {
            Some(0) => self.insert(),
            Some(1) => self.remove(self.in_window(quarter)?),
            Some(2) => {
                let from = self.in_window(quarter)?;
                let to = self.in_window(quarter.saturating_mul(7).saturating_add(3))?;
                self.shift(from, to)
            }
            Some(_) | None => self.change(self.in_window(quarter)?),
        }
    }

    /// Inserts a new identifier at the top.
    fn insert(&mut self) -> Option<ListDiff<Message>> {
        if !u32::try_from(self.ids.len()).is_ok_and(|len| len < ROW_MAX) {
            return None;
        }
        let id = Id::from_raw(self.next).expect("a raw identifier past the first is not zero");
        self.next = self.next.saturating_add(1);
        self.ids.push_front(id);
        let inserted = Inserted::new(row(0), (id, Vec::new()).into()).expect("row 0 fits");
        Some(ListDiff::Inserted(inserted))
    }

    /// Removes row `at`.
    fn remove(&mut self, at: usize) -> Option<ListDiff<Message>> {
        let id = self.ids.remove(at)?;
        let _: bool = self.flipped.remove(&id);
        let removed = Removed::new(row(at), one()).expect("a row of the list");
        Some(ListDiff::Removed(removed))
    }

    /// Moves row `from` to row `to`; nothing when they are one row.
    fn shift(&mut self, from: usize, to: usize) -> Option<ListDiff<Message>> {
        if from == to {
            return None;
        }
        let id = self.ids.remove(from)?;
        self.ids.insert(to, id);
        let moved = Moved::new(row(from), one(), row(to)).expect("two rows of the list");
        Some(ListDiff::Moved(moved))
    }

    /// Turns over the flag of row `at`.
    fn change(&mut self, at: usize) -> Option<ListDiff<Message>> {
        let id = *self.ids.get(at)?;
        if !self.flipped.remove(&id) {
            let _: bool = self.flipped.insert(id);
        }
        let changed = Changed::new(row(at), one()).expect("a row of the list");
        Some(ListDiff::Changed(changed))
    }
}

/// Row `at` of the window, which is a few rows from the top.
fn row(at: usize) -> Row {
    Row::new(u32::try_from(at).expect("a row of the window fits in u32"))
        .expect("a row of the window")
}

/// A run of one row.
fn one() -> RowCount {
    RowCount::new(1).expect("one is a count")
}

/// The time between two changes at `per_second` changes a second, which is not zero.
const fn interval(per_second: u32) -> Duration {
    Duration::from_secs(1)
        .checked_div(per_second)
        .expect("a rate that is not zero")
}

/// The thread's body: answers requests at once and, while playing, plays one change each
/// interval, until the stop is set or the channel is gone.
fn run(mut state: State, outlets: &Outlets, receiver: &Receiver<Command>, control: &Control) {
    // When the next change is due; `None` while paused.
    let mut due: Option<Instant> = None;
    // The rate `due` was computed at. A new rate starts at once, rather than after the wait the
    // old rate left, which at one change a second is most of a second.
    let mut rate = 0_u32;
    while !control.stop.load(Ordering::Acquire) {
        let per_second = control.per_second.load(Ordering::Acquire);
        if per_second != rate {
            rate = per_second;
            due = None;
        }
        let now = Instant::now();
        due = (per_second != 0).then(|| due.unwrap_or(now));
        let wait = due.map_or(IDLE_WAIT, |at| at.saturating_duration_since(now));
        let carried_on = match receiver.recv_timeout(wait) {
            Ok(Command::Request(request)) => answer(&state, outlets, &request, &control.stop),
            Ok(Command::Nudge) | Err(RecvTimeoutError::Timeout) => match due {
                Some(at) if at <= Instant::now() => {
                    // A source that fell behind goes on from now rather than playing a burst.
                    due = at
                        .checked_add(interval(per_second))
                        .map(|next| next.max(Instant::now()));
                    play(&mut state, outlets, &control.stop)
                }
                Some(_) | None => true,
            },
            Err(RecvTimeoutError::Disconnected) => false,
        };
        if !carried_on {
            break;
        }
    }
}

/// Sends the rows `request` asks for, as they now are, after every change already sent.
fn answer(state: &State, outlets: &Outlets, request: &Request<Message>, stop: &AtomicBool) -> bool {
    let rows = request
        .ids()
        .iter()
        .map(|&id| (id, Ok(state.row(id))))
        .collect();
    outlets.list.send(ListSent::Rows(rows), stop)
}

/// Plays the next change of the cycle, then shows the count and the record it leaves.
fn play(state: &mut State, outlets: &Outlets, stop: &AtomicBool) -> bool {
    let Some(diff) = state.step() else {
        return true;
    };
    let resized = matches!(diff, ListDiff::Inserted(_) | ListDiff::Removed(_));
    if !outlets.list.send(ListSent::Diff(diff), stop) {
        return false;
    }
    if resized && !outlets.count.send(state.count(), stop) {
        return false;
    }
    outlets.record.send(state.record(), stop)
}
