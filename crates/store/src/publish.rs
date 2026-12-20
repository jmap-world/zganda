// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The publication slot: where the writer leaves each commit's change set for the subscriber.
//!
//! The slot holds at most one value. A commit that finds a value there not yet taken merges into
//! it, so the writer never waits for the subscriber and the slot never grows past one change set
//! of bounded size; past the bound the value becomes a reset, which tells the subscriber to read
//! everything again.
//!
//! The writer waits only for the slot's lock, which the subscriber holds for a merge and while
//! it begins one snapshot, so the lock is held across the caller's `begin` too. While the
//! subscriber waits for one commit its snapshot has seen, a second value exists: what is
//! published after that commit is kept apart, merged and bounded as the first is, and becomes
//! the slot's value when the first is taken.

use zganda_domain::change::{ChangeSet, Changes};

use crate::bounds::PUBLISHED_IDS_MOST;
use crate::error::StoreError;
use crate::seq::Seq;
use crate::sync::atomic::{AtomicBool, Ordering};
use crate::sync::thread::{self, Thread};
use crate::sync::{Arc, Mutex, MutexGuard};

/// Why a poisoned lock stops the program: the slot's lock is held only for a merge or while the
/// subscriber's `begin` runs, and neither panics unless `ChangeSet::then` refused or a commit
/// came out of order, which is already a bug.
const POISONED: &str = "the slot's lock is held only for a merge or a begin, which do not panic";

/// What the subscriber is told about the commits since it last took a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Published {
    /// The commits numbered `from` to `to`, both included, changed what `changes` names. `from`
    /// is one more than the last number the subscriber took, so the ranges a subscriber takes
    /// follow each other with no gap.
    Changes {
        /// The first commit the value covers.
        from: Seq,
        /// The last commit the value covers.
        to: Seq,
        /// What the commits changed, combined in their order. It is boxed because a change set
        /// is several times the size of the rest of the value.
        changes: Box<ChangeSet>,
    },
    /// The commits up to `at` changed more than a change set is allowed to name, or the
    /// subscriber had not yet taken such a value: it reads everything again.
    Reset {
        /// The last commit the value covers.
        at: Seq,
    },
}

/// What the subscriber takes for one snapshot: the commits after the last it took, up to the one
/// the snapshot sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Changed {
    /// The commits changed no entity.
    Nothing,
    /// What the commits changed, combined in their order. It is boxed because a change set is
    /// several times the size of the rest of the value.
    Changes(Box<ChangeSet>),
    /// The commits changed more than a change set is allowed to name: read everything again.
    Everything,
}

/// Why a wait on the slot ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Woken {
    /// A commit was published that the subscriber has not taken.
    Published,
    /// A [`Waker`] was nudged.
    Nudged,
    /// The writer has ended.
    Closed,
}

/// Wakes the subscriber's thread. It takes no lock, so a caller that must not wait may use it.
#[derive(Debug, Clone)]
pub(crate) struct Waker {
    /// Raised before the thread is unparked, and lowered by the subscriber's wait.
    flag: Arc<AtomicBool>,
    /// The thread that waits.
    thread: Thread,
}

impl Waker {
    /// Raises the flag, then unparks the thread. The thread reads the flag before it parks, so
    /// a nudge that comes first is seen, and one that comes later finds the unpark token set or
    /// the thread parked.
    pub(crate) fn nudge(&self) {
        self.flag.store(true, Ordering::SeqCst);
        self.thread.unpark();
    }
}

/// The slot's contents, behind its lock.
#[derive(Debug)]
struct State {
    /// The last commit the subscriber has been told of: the last `to` or `at` it took, or the
    /// store's commit number when the slot was made.
    taken: Seq,
    /// The newest commit published, whether or not it changed anything.
    newest: Seq,
    /// The value not yet taken.
    value: Option<Published>,
    /// Whether the writer has ended, after which nothing more is published.
    closed: bool,
    /// While the subscriber waits for one commit it has seen in a snapshot but the slot has not
    /// heard of, that commit: what is published after it goes to `apart`.
    hold: Option<Seq>,
    /// What was published after the commit in `hold`; it becomes `value` when that is taken.
    apart: Option<Published>,
    /// The subscriber's thread, once it has said which it is.
    waiter: Option<Thread>,
}

/// A slot of one value, shared by the writer, which fills it, and the subscriber, which empties
/// it.
#[derive(Debug)]
pub(crate) struct Slot {
    state: Mutex<State>,
    /// The most identifiers a value names before it becomes a reset.
    ids_most: usize,
}

impl Slot {
    /// An empty slot for a store whose last commit is `start`.
    pub(crate) const fn new(start: Seq) -> Self {
        Self {
            state: Mutex::new(State {
                taken: start,
                newest: start,
                value: None,
                closed: false,
                hold: None,
                apart: None,
                waiter: None,
            }),
            ids_most: PUBLISHED_IDS_MOST,
        }
    }

    /// The slot, whose every value is a reset, so that a test sees what its subscriber then does.
    #[cfg(feature = "testing")]
    pub(crate) const fn resetting(mut self) -> Self {
        self.ids_most = 0;
        self
    }

    /// Records that the commit `seq` changed what `changes` names, and wakes the subscriber.
    ///
    /// An empty change set is not stored: its number falls inside the next range published. It
    /// wakes the subscriber all the same, which may be waiting for exactly that number.
    ///
    /// # Panics
    ///
    /// When `seq` is not newer than the last commit published, or when `changes` does not
    /// combine with the value not yet taken. Either shows a bug in the writer.
    pub(crate) fn publish(&self, seq: Seq, changes: ChangeSet) {
        let mut state = self.locked();
        assert!(
            seq > state.newest,
            "a commit is published after a newer one"
        );
        state.newest = seq;
        if named(&changes) != 0 {
            match state.hold {
                Some(hold) if seq > hold => {
                    let merged = merge(state.apart.take(), hold, seq, changes);
                    state.apart = Some(bounded(merged, self.ids_most));
                }
                Some(_) | None => {
                    let merged = merge(state.value.take(), state.taken, seq, changes);
                    state.value = Some(bounded(merged, self.ids_most));
                }
            }
        }
        let waiter = state.waiter.clone();
        drop(state);
        if let Some(thread) = waiter {
            thread.unpark();
        }
    }

    /// The slot's state, locked.
    fn locked(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect(POISONED)
    }

    /// Keeps what is published after the commit `seen` apart, and waits, with the lock let go,
    /// until `seen` is published or the writer has ended. The commit `seen` is one the slot has
    /// not heard of, and it must be the next one.
    ///
    /// # Panics
    ///
    /// When `seen` is not the commit after the newest published, or the calling thread is not
    /// the one named, so that nothing would wake the wait. Either shows a bug.
    fn hold_for<'slot>(
        &'slot self,
        mut state: MutexGuard<'slot, State>,
        seen: Seq,
    ) -> MutexGuard<'slot, State> {
        assert!(
            state.newest.next() == Some(seen),
            "the snapshot sees a commit more than one past the slot's newest"
        );
        assert!(
            state.waiter.as_ref().map(Thread::id) == Some(thread::current().id()),
            "a wait for a commit needs the calling thread to be the one named"
        );
        state.hold = Some(seen);
        while state.newest < seen && !state.closed {
            drop(state);
            thread::park();
            state = self.locked();
        }
        state
    }

    /// Records that the writer has ended, and wakes the subscriber.
    pub(crate) fn close(&self) {
        let mut state = self.locked();
        state.closed = true;
        let waiter = state.waiter.clone();
        drop(state);
        if let Some(thread) = waiter {
            thread.unpark();
        }
    }
}

/// The subscriber's handle on the publication slot.
#[derive(Debug)]
pub(crate) struct Subscription {
    slot: Arc<Slot>,
    /// Raised by a [`Waker`], lowered by `wait_any`.
    nudged: Arc<AtomicBool>,
}

impl Subscription {
    /// A handle on `slot`.
    pub(crate) fn new(slot: Arc<Slot>) -> Self {
        Self {
            slot,
            nudged: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Names the calling thread as the one that waits, and gives its waker. Called once, by the
    /// subscriber's thread, before its first wait.
    ///
    /// # Panics
    ///
    /// When called a second time.
    #[must_use]
    pub(crate) fn attend(&self) -> Waker {
        let thread = thread::current();
        let mut state = self.slot.locked();
        assert!(
            state.waiter.is_none(),
            "the subscriber's thread is named once"
        );
        state.waiter = Some(thread.clone());
        drop(state);
        Waker {
            flag: Arc::clone(&self.nudged),
            thread,
        }
    }

    /// Parks until a commit is published that was not taken, the waker was nudged, or the writer
    /// has ended. Lowers the flag. Takes nothing.
    ///
    /// The flag is read, then the slot, and only then does the thread park. Two things make that
    /// order necessary:
    ///
    /// - A nudge or a commit that comes after those reads unparks a thread that has not parked
    ///   yet, so `park` returns at once and no wake is lost.
    /// - The unpark token is not the flag's: `take_at` parks too, while it waits for a commit,
    ///   and a nudge that lands then has its token used up there. Only the flag, read before
    ///   the next park, still shows it.
    ///
    /// The token holds one wake however many came, so a caller does the work that waits for
    /// it and never counts wakes.
    #[must_use]
    pub(crate) fn wait_any(&self) -> Woken {
        loop {
            if self.nudged.swap(false, Ordering::SeqCst) {
                return Woken::Nudged;
            }
            {
                let state = self.slot.locked();
                if state.newest > state.taken {
                    return Woken::Published;
                }
                if state.closed {
                    return Woken::Closed;
                }
            }
            thread::park();
        }
    }

    /// Calls `begin` while nothing can be published, and takes exactly the commits up to the one
    /// `begin` saw.
    ///
    /// The writer commits, then publishes, one commit at a time, so the commit `begin` saw is
    /// the newest one published or the one after it. In the second case the commits published
    /// after it are kept apart while this call waits for it, so the value taken ends there.
    ///
    /// # Errors
    ///
    /// `begin`'s own, with nothing taken; [`StoreError::Closed`] when the writer ended before it
    /// published the commit `begin` saw.
    ///
    /// # Panics
    ///
    /// When `begin` saw a commit that is neither the newest published nor the one after it, or
    /// when a wait is needed and the calling thread is not the one [`Subscription::attend`]
    /// named, which includes the case that none was named. Either shows a bug.
    pub(crate) fn take_at<F>(
        &self,
        begin: impl FnOnce() -> Result<(F, Seq), StoreError>,
    ) -> Result<(F, Changed), StoreError> {
        let mut state = self.slot.locked();
        let (snapshot, seen) = begin()?;
        if seen != state.newest {
            state = self.slot.hold_for(state, seen);
            if state.newest < seen {
                state.hold = None;
                return Err(StoreError::Closed);
            }
        }
        let changed = take_up_to(&mut state, seen);
        drop(state);
        Ok((snapshot, changed))
    }

    /// Whether a commit was published after the last one taken, so that taking would find a
    /// commit to read. It takes the slot's lock for the moment of the read.
    #[must_use]
    pub(crate) fn has_news(&self) -> bool {
        let state = self.slot.locked();
        state.newest > state.taken
    }

    /// Takes and drops what the slot holds, so that nothing published so far wakes a wait.
    pub(crate) fn discard(&self) {
        let mut state = self.slot.locked();
        state.value = None;
        state.taken = state.newest;
    }
}

/// Takes the value, which ends at the commit `seen`, and moves what was kept apart into its
/// place.
fn take_up_to(state: &mut State, seen: Seq) -> Changed {
    state.hold = None;
    state.taken = seen;
    let apart = state.apart.take();
    match std::mem::replace(&mut state.value, apart) {
        None => Changed::Nothing,
        Some(Published::Changes {
            from: _,
            to: _,
            changes,
        }) => Changed::Changes(changes),
        Some(Published::Reset { at: _ }) => Changed::Everything,
    }
}

/// `earlier` with the commit `seq`, which changed `changes`, joined to it. Where nothing is
/// held, the range starts after `after`, the last commit not in it.
fn merge(earlier: Option<Published>, after: Seq, seq: Seq, changes: ChangeSet) -> Published {
    match earlier {
        None => Published::Changes {
            from: after
                .next()
                .expect("a newer commit exists, so the last one taken has a next"),
            to: seq,
            changes: Box::new(changes),
        },
        Some(Published::Changes {
            from,
            to: _,
            changes: before,
        }) => Published::Changes {
            from,
            to: seq,
            changes: Box::new(
                before
                    .then(&changes)
                    .expect("an identifier is never used again, so commits in order combine"),
            ),
        },
        Some(Published::Reset { at: _ }) => Published::Reset { at: seq },
    }
}

/// `published`, or a reset at its last commit when its change set names more than `ids_most`
/// identifiers, which a subscriber is better served by than by the change set.
fn bounded(published: Published, ids_most: usize) -> Published {
    match published {
        Published::Changes { from, to, changes } => {
            if named(&changes) > ids_most {
                Published::Reset { at: to }
            } else {
                Published::Changes { from, to, changes }
            }
        }
        Published::Reset { at } => Published::Reset { at },
    }
}

/// How many identifiers a change set names, over every kind and all three sets.
fn named(changes: &ChangeSet) -> usize {
    fn of<K>(changes: &Changes<K>) -> usize {
        [
            changes.created().len(),
            changes.updated().len(),
            changes.destroyed().len(),
        ]
        .into_iter()
        .sum()
    }
    [
        of(changes.accounts()),
        of(changes.mailboxes()),
        of(changes.messages()),
        of(changes.threads()),
        of(changes.identities()),
    ]
    .into_iter()
    .sum()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::ops::RangeInclusive;

    use zganda_domain::change::ChangeSetParts;
    use zganda_domain::id::Id;

    use super::*;
    use crate::error::DatabaseClass;
    use crate::sync::{atomic, mpsc};

    /// Runs `body` once under `shuttle`: in this build the slot's lock is `shuttle`'s, which
    /// works only inside a `shuttle` check.
    fn once(body: impl Fn() + Send + Sync + 'static) {
        shuttle::check_random(body, 1);
    }

    fn seq(number: u64) -> Seq {
        Seq::new(number)
    }

    /// A change set that creates the messages numbered `numbers`.
    fn created(numbers: RangeInclusive<u64>) -> ChangeSet {
        let ids: BTreeSet<_> = numbers
            .map(|number| Id::from_raw(number).unwrap())
            .collect();
        ChangeSet::new(ChangeSetParts {
            messages: Changes::new(ids, BTreeSet::new(), BTreeSet::new()).unwrap(),
            ..ChangeSetParts::default()
        })
    }

    /// A change set that updates the messages numbered `numbers`.
    fn updated(numbers: RangeInclusive<u64>) -> ChangeSet {
        let ids: BTreeSet<_> = numbers
            .map(|number| Id::from_raw(number).unwrap())
            .collect();
        ChangeSet::new(ChangeSetParts {
            messages: Changes::new(BTreeSet::new(), ids, BTreeSet::new()).unwrap(),
            ..ChangeSetParts::default()
        })
    }

    fn subscribed() -> (Arc<Slot>, Subscription) {
        let slot = Arc::new(Slot::new(seq(0)));
        let subscription = Subscription::new(Arc::clone(&slot));
        (slot, subscription)
    }

    /// What the subscriber takes in a snapshot that sees the commit `at`, the newest published.
    fn taken(subscription: &Subscription, at: u64) -> Changed {
        let ((), changed) = subscription.take_at(|| Ok(((), seq(at)))).unwrap();
        changed
    }

    /// The change set `changes`, as the subscriber takes it.
    fn changed(changes: ChangeSet) -> Changed {
        Changed::Changes(Box::new(changes))
    }

    /// The commits the value not yet taken covers, the first and the last.
    fn range(slot: &Slot) -> Option<(u64, u64)> {
        match &slot.locked().value {
            Some(Published::Changes {
                from,
                to,
                changes: _,
            }) => Some((from.get(), to.get())),
            Some(Published::Reset { at: _ }) | None => None,
        }
    }

    #[test]
    fn an_empty_slot_gives_nothing() {
        once(|| {
            let (_slot, subscription) = subscribed();
            assert_eq!(
                taken(&subscription, 0),
                Changed::Nothing,
                "nothing was published"
            );
        });
    }

    #[test]
    fn one_commit_is_one_range() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=1));
            assert_eq!(range(&slot), Some((1, 1)), "the one commit");
            assert_eq!(
                taken(&subscription, 1),
                changed(created(1..=1)),
                "what it changed"
            );
            assert_eq!(
                taken(&subscription, 1),
                Changed::Nothing,
                "the value was taken"
            );
        });
    }

    #[test]
    fn commits_coalesce() {
        once(|| {
            let (slot, subscription) = subscribed();
            let (a, b, c) = (created(1..=2), updated(1..=1), created(3..=3));
            slot.publish(seq(1), a.clone());
            slot.publish(seq(2), b.clone());
            slot.publish(seq(3), c.clone());
            assert_eq!(range(&slot), Some((1, 3)), "three commits in one value");
            assert_eq!(
                taken(&subscription, 3),
                changed(a.then(&b).unwrap().then(&c).unwrap()),
                "combined in their order"
            );
            assert_eq!(taken(&subscription, 3), Changed::Nothing, "one value only");
        });
    }

    #[test]
    fn an_empty_commit_is_inside_the_next_range() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=1));
            slot.publish(seq(2), ChangeSet::default());
            assert_eq!(range(&slot), Some((1, 1)), "an empty commit is not stored");
            slot.publish(seq(3), created(2..=2));
            assert_eq!(range(&slot), Some((1, 3)), "its number is inside the range");
            assert_eq!(
                taken(&subscription, 3),
                changed(created(1..=2)),
                "what the three changed"
            );
            slot.publish(seq(4), ChangeSet::default());
            assert_eq!(
                taken(&subscription, 4),
                Changed::Nothing,
                "an empty commit alone changes nothing"
            );
            slot.publish(seq(5), created(3..=3));
            assert_eq!(
                range(&slot),
                Some((5, 5)),
                "and the next range starts after it"
            );
        });
    }

    #[test]
    fn too_many_identifiers_become_a_reset() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=4096));
            slot.publish(seq(2), created(4097..=8192));
            assert_eq!(
                taken(&subscription, 2),
                changed(created(1..=8192)),
                "8,192 identifiers are still a change set"
            );

            slot.publish(seq(3), created(10_001..=14_096));
            slot.publish(seq(4), created(14_097..=18_192));
            slot.publish(seq(5), created(18_193..=18_193));
            assert_eq!(
                slot.locked().value,
                Some(Published::Reset { at: seq(5) }),
                "8,193 identifiers are a reset at the commit that crossed the bound"
            );
            assert_eq!(
                taken(&subscription, 5),
                Changed::Everything,
                "the subscriber reads everything"
            );

            slot.publish(seq(6), created(18_194..=18_194));
            slot.publish(seq(7), ChangeSet::default());
            slot.publish(seq(8), created(18_195..=18_195));
            assert_eq!(
                range(&slot),
                Some((6, 8)),
                "after a reset the ranges go on from it"
            );
            assert_eq!(
                taken(&subscription, 8),
                changed(created(18_194..=18_195)),
                "as change sets"
            );
        });
    }

    #[test]
    fn one_commit_over_the_bound_is_a_reset() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=8193));
            assert_eq!(
                taken(&subscription, 1),
                Changed::Everything,
                "the commit alone names too many"
            );
        });
    }

    #[test]
    fn a_reset_stays_a_reset_until_taken() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=8193));
            slot.publish(seq(2), created(8194..=8194));
            slot.publish(seq(3), ChangeSet::default());
            assert_eq!(
                slot.locked().value,
                Some(Published::Reset { at: seq(2) }),
                "the reset moves to the newest commit that changed something"
            );
            assert_eq!(
                taken(&subscription, 3),
                Changed::Everything,
                "and is taken as one"
            );
        });
    }

    #[cfg(feature = "testing")]
    #[test]
    fn a_resetting_slot_turns_every_value_into_a_reset() {
        once(|| {
            let slot = Arc::new(Slot::new(seq(0)).resetting());
            let subscription = Subscription::new(Arc::clone(&slot));
            slot.publish(seq(1), created(1..=1));
            assert_eq!(
                taken(&subscription, 1),
                Changed::Everything,
                "one identifier is too many"
            );
            slot.publish(seq(2), ChangeSet::default());
            assert_eq!(
                taken(&subscription, 2),
                Changed::Nothing,
                "a commit that changed nothing is not a value"
            );
        });
    }

    #[test]
    fn a_wait_ends_at_the_close_once_the_last_value_is_taken() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=1));
            slot.close();
            assert_eq!(
                subscription.wait_any(),
                Woken::Published,
                "the value left before the close"
            );
            assert_eq!(
                taken(&subscription, 1),
                changed(created(1..=1)),
                "it can still be taken"
            );
            assert_eq!(subscription.wait_any(), Woken::Closed, "then closed");
        });
    }

    /// Runs `body` under many orders of its threads.
    fn many(body: impl Fn() + Send + Sync + 'static) {
        shuttle::check_random(body, 300);
    }

    fn busy() -> StoreError {
        StoreError::Database {
            class: DatabaseClass::Busy,
            code: 0_i32,
        }
    }

    #[test]
    fn an_empty_commit_wakes_the_subscriber() {
        many(|| {
            let (slot, subscription) = subscribed();
            let _waker = subscription.attend();
            let writer = thread::spawn(move || slot.publish(seq(1), ChangeSet::default()));
            assert_eq!(
                subscription.wait_any(),
                Woken::Published,
                "a commit that changed nothing still has a number to take"
            );
            writer.join().unwrap();
        });
    }

    #[test]
    fn take_at_takes_what_is_held_when_the_snapshot_sees_the_newest() {
        once(|| {
            let (slot, subscription) = subscribed();
            let _waker = subscription.attend();
            slot.publish(seq(1), created(1..=1));
            slot.publish(seq(2), updated(1..=1));
            let (snapshot, changed) = subscription.take_at(|| Ok(("snapshot", seq(2)))).unwrap();
            assert_eq!(snapshot, "snapshot", "the snapshot is handed back");
            assert_eq!(
                changed,
                Changed::Changes(Box::new(created(1..=1).then(&updated(1..=1)).unwrap())),
                "both commits"
            );
            assert_eq!(taken(&subscription, 2), Changed::Nothing, "nothing is left");
        });
    }

    #[test]
    fn take_at_waits_for_the_one_commit_not_yet_published() {
        many(|| {
            let (slot, subscription) = subscribed();
            let _waker = subscription.attend();
            let writer = thread::spawn(move || slot.publish(seq(1), created(1..=1)));
            let ((), changed) = subscription.take_at(|| Ok(((), seq(1)))).unwrap();
            assert_eq!(
                changed,
                Changed::Changes(Box::new(created(1..=1))),
                "the commit the snapshot sees"
            );
            writer.join().unwrap();
        });
    }

    #[test]
    fn what_is_published_after_the_awaited_commit_is_kept_apart() {
        many(|| {
            let (slot, subscription) = subscribed();
            let _waker = subscription.attend();
            let committed = Arc::new(atomic::AtomicU64::new(1));
            let writer = {
                let raised = Arc::clone(&committed);
                thread::spawn(move || {
                    slot.publish(seq(1), created(1..=1));
                    raised.store(2, Ordering::SeqCst);
                    slot.publish(seq(2), created(2..=2));
                })
            };
            let (seen, first) = subscription
                .take_at(|| {
                    let at = committed.load(Ordering::SeqCst);
                    Ok((at, seq(at)))
                })
                .unwrap();
            let expected_first = if seen == 1 {
                created(1..=1)
            } else {
                created(1..=2)
            };
            assert_eq!(
                first,
                Changed::Changes(Box::new(expected_first)),
                "the commits up to the one the snapshot saw, and no more"
            );
            writer.join().unwrap();
            let ((), second) = subscription.take_at(|| Ok(((), seq(2)))).unwrap();
            let expected_second = if seen == 1 {
                Changed::Changes(Box::new(created(2..=2)))
            } else {
                Changed::Nothing
            };
            assert_eq!(second, expected_second, "the rest");
        });
    }

    #[test]
    fn a_commit_that_changed_nothing_is_awaited_too() {
        many(|| {
            let (slot, subscription) = subscribed();
            let _waker = subscription.attend();
            let writer = thread::spawn(move || slot.publish(seq(1), ChangeSet::default()));
            let ((), changed) = subscription.take_at(|| Ok(((), seq(1)))).unwrap();
            assert_eq!(changed, Changed::Nothing, "it names nothing");
            assert_eq!(
                taken(&subscription, 1),
                Changed::Nothing,
                "and left nothing"
            );
            writer.join().unwrap();
        });
    }

    #[test]
    #[should_panic(expected = "the snapshot sees a commit")]
    fn a_snapshot_two_past_the_slot_is_a_bug() {
        once(|| {
            let (_slot, subscription) = subscribed();
            let _waker = subscription.attend();
            drop(subscription.take_at(|| Ok(((), seq(2)))));
        });
    }

    #[test]
    #[should_panic(expected = "the calling thread to be the one named")]
    fn a_wait_on_a_thread_other_than_the_attending_one_is_a_bug() {
        once(|| {
            let (_slot, made) = subscribed();
            let attending = thread::spawn(move || {
                let _waker = made.attend();
                made
            });
            let attended = attending.join().unwrap();
            drop(attended.take_at(|| Ok(((), seq(1)))));
        });
    }

    /// A slot whose subscriber's snapshot has seen the commit 1, which is not yet published:
    /// what is published after it is kept apart.
    fn held_at_one() -> (Arc<Slot>, Subscription) {
        let (slot, subscription) = subscribed();
        slot.locked().hold = Some(seq(1));
        (slot, subscription)
    }

    #[test]
    fn what_is_kept_apart_starts_after_the_awaited_commit() {
        once(|| {
            let (slot, subscription) = held_at_one();
            slot.publish(seq(1), created(1..=1));
            slot.publish(seq(2), created(2..=2));
            slot.publish(seq(3), created(3..=3));
            let first = take_up_to(&mut slot.locked(), seq(1));
            assert_eq!(first, changed(created(1..=1)), "the awaited commit alone");
            assert_eq!(range(&slot), Some((2, 3)), "the commits after it");
            assert_eq!(
                taken(&subscription, 3),
                changed(created(2..=3)),
                "and what they changed"
            );
        });
    }

    #[test]
    fn what_is_kept_apart_is_bounded() {
        once(|| {
            let (slot, subscription) = held_at_one();
            slot.publish(seq(1), created(1..=1));
            slot.publish(seq(2), created(2..=4097));
            slot.publish(seq(3), created(4098..=8194));
            drop(take_up_to(&mut slot.locked(), seq(1)));
            let ((), changed) = subscription.take_at(|| Ok(((), seq(3)))).unwrap();
            assert_eq!(
                changed,
                Changed::Everything,
                "8,193 identifiers after the awaited commit are a reset"
            );
        });
    }

    #[test]
    fn take_at_is_closed_when_the_writer_ended_first() {
        many(|| {
            let (slot, subscription) = subscribed();
            let _waker = subscription.attend();
            slot.publish(seq(1), created(1..=1));
            let writer = {
                let closing = Arc::clone(&slot);
                thread::spawn(move || closing.close())
            };
            assert_eq!(
                subscription
                    .take_at(|| Ok(((), seq(2))))
                    .map(|((), changed)| changed),
                Err(StoreError::Closed),
                "the commit was never published"
            );
            writer.join().unwrap();
            assert_eq!(slot.locked().hold, None, "nothing is held any more");
            assert_eq!(
                taken(&subscription, 1),
                changed(created(1..=1)),
                "the value from before survives"
            );
        });
    }

    #[test]
    fn a_failed_begin_takes_nothing() {
        once(|| {
            let (slot, subscription) = subscribed();
            let _waker = subscription.attend();
            slot.publish(seq(1), created(1..=1));
            assert_eq!(
                subscription
                    .take_at(|| Err::<((), Seq), _>(busy()))
                    .map(|((), changed)| changed),
                Err(busy()),
                "begin's own error"
            );
            assert_eq!(
                taken(&subscription, 1),
                changed(created(1..=1)),
                "the value is still there"
            );
        });
    }

    #[test]
    fn a_nudge_ends_a_wait_and_is_lowered() {
        many(|| {
            let (slot, subscription) = subscribed();
            let waker = subscription.attend();
            waker.nudge();
            assert_eq!(subscription.wait_any(), Woken::Nudged, "the nudge");
            let writer = thread::spawn(move || slot.publish(seq(1), created(1..=1)));
            assert_eq!(
                subscription.wait_any(),
                Woken::Published,
                "the flag was lowered, so only a commit ends this wait"
            );
            writer.join().unwrap();
        });
    }

    #[test]
    fn a_nudge_before_the_wait_is_not_lost() {
        many(|| {
            let (_slot, subscription) = subscribed();
            let waker = subscription.attend();
            let nudger = thread::spawn(move || waker.nudge());
            assert_eq!(subscription.wait_any(), Woken::Nudged, "the nudge");
            nudger.join().unwrap();
        });
    }

    #[test]
    fn a_nudge_returns_while_the_slots_lock_is_held() {
        once(|| {
            let (slot, subscription) = subscribed();
            let waker = subscription.attend();
            let held = slot.locked();
            waker.nudge();
            drop(held);
            assert_eq!(subscription.wait_any(), Woken::Nudged, "the nudge");
        });
    }

    #[test]
    fn news_is_a_commit_published_and_not_taken() {
        once(|| {
            let (slot, subscription) = subscribed();
            assert!(!subscription.has_news(), "nothing published");
            slot.publish(seq(1), created(1..=1));
            assert!(subscription.has_news(), "a commit waits");
            drop(taken(&subscription, 1));
            assert!(!subscription.has_news(), "it was taken");
            slot.publish(seq(2), ChangeSet::default());
            assert!(
                subscription.has_news(),
                "a commit that changed nothing is news too"
            );
            subscription.discard();
            assert!(!subscription.has_news(), "it was dropped");
        });
    }

    #[test]
    fn discard_leaves_nothing_to_wake_for() {
        once(|| {
            let (slot, subscription) = subscribed();
            let waker = subscription.attend();
            slot.publish(seq(1), created(1..=1));
            subscription.discard();
            assert_eq!(
                taken(&subscription, 1),
                Changed::Nothing,
                "the value was dropped"
            );
            waker.nudge();
            assert_eq!(
                subscription.wait_any(),
                Woken::Nudged,
                "the commit no longer wakes a wait"
            );
            slot.publish(seq(2), created(2..=2));
            assert_eq!(
                subscription.wait_any(),
                Woken::Published,
                "a new commit does"
            );
            assert_eq!(
                range(&slot),
                Some((2, 2)),
                "and its range starts after the discarded one"
            );
        });
    }

    #[test]
    fn a_nudge_while_take_at_waits_is_not_lost() {
        shuttle::check_random(
            || {
                let (slot, subscription) = subscribed();
                let waker = subscription.attend();
                let (sender, receiver) = mpsc::channel();
                let publisher = thread::spawn(move || slot.publish(seq(1), created(1..=1)));
                let requester = thread::spawn(move || {
                    sender.send(1_u64).unwrap();
                    waker.nudge();
                });
                let ((), changed) = subscription.take_at(|| Ok(((), seq(1)))).unwrap();
                assert_eq!(
                    changed,
                    Changed::Changes(Box::new(created(1..=1))),
                    "the commit awaited"
                );
                // Nothing is left that could wake the thread but the nudge, which may have used up
                // its unpark token while `take_at` waited.
                assert_eq!(subscription.wait_any(), Woken::Nudged, "the nudge");
                assert_eq!(receiver.try_recv(), Ok(1_u64), "sent before the nudge");
                publisher.join().unwrap();
                requester.join().unwrap();
            },
            3000,
        );
    }

    #[test]
    fn a_nudge_after_the_last_commit_is_not_lost() {
        many(|| {
            let (slot, subscription) = subscribed();
            let waker = subscription.attend();
            let (sender, receiver) = mpsc::channel();
            let publisher = thread::spawn(move || slot.publish(seq(1), created(1..=1)));
            // The requester starts when the last commit is published, so no publication's unpark
            // can wake the subscriber for it, and `shuttle` wakes a parked thread on its own only
            // while some other thread can run.
            let requester = thread::spawn(move || {
                publisher.join().unwrap();
                sender.send(1_u64).unwrap();
                waker.nudge();
            });
            let mut read = false;
            while !read || subscription.has_news() {
                assert_ne!(
                    subscription.wait_any(),
                    Woken::Closed,
                    "the writer is there"
                );
                read |= receiver.try_recv().is_ok();
                subscription.discard();
            }
            requester.join().unwrap();
        });
    }

    #[test]
    fn no_wake_is_lost() {
        shuttle::check_random(
            || {
                const COMMITS: u64 = 5;
                let (slot, subscription) = subscribed();
                let waker = subscription.attend();
                let (sender, receiver) = mpsc::channel();
                let publisher = thread::spawn(move || {
                    for number in 1..=COMMITS {
                        slot.publish(seq(number), created(number..=number));
                    }
                });
                let requester = thread::spawn(move || {
                    for number in 0..COMMITS {
                        sender.send(number).unwrap();
                        waker.nudge();
                    }
                });
                let mut read = 0_u64;
                let mut taken_to = seq(0);
                while read < COMMITS || taken_to < seq(COMMITS) {
                    assert_ne!(
                        subscription.wait_any(),
                        Woken::Closed,
                        "the writer is still there"
                    );
                    while receiver.try_recv().is_ok() {
                        read += 1;
                    }
                    subscription.discard();
                    taken_to = subscription.slot.locked().taken;
                }
                publisher.join().unwrap();
                requester.join().unwrap();
            },
            1000,
        );
    }

    #[test]
    fn a_change_set_names_every_identifier_once() {
        assert_eq!(named(&ChangeSet::default()), 0, "none");
        assert_eq!(named(&created(1..=3)), 3, "three created");
        assert_eq!(
            named(&created(1..=3).then(&updated(4..=5)).unwrap()),
            5,
            "three created and two updated"
        );
    }
}
