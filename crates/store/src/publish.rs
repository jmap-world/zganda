// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The publication slot: where the writer leaves each commit's change set for the subscriber.
//!
//! The slot holds at most one value. A commit that finds a value there not yet taken merges into
//! it, so the writer never waits for the subscriber and the slot never grows past one change set
//! of bounded size; past the bound the value becomes a reset, which tells the subscriber to read
//! everything again.

use zganda_domain::change::{ChangeSet, Changes};

use crate::bounds::PUBLISHED_IDS_MOST;
use crate::error::StoreError;
use crate::seq::Seq;
use crate::sync::{Arc, Condvar, Mutex};

/// Why a poisoned lock stops the program: the slot's lock is held only for a merge, which does
/// not panic unless `ChangeSet::then` refused, and that is already a bug.
const POISONED: &str = "the slot's lock is held only for a merge, which does not panic";

/// What the subscriber is told about the commits since it last took a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Published {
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

impl Published {
    /// The number of the last commit the value covers.
    const fn last(&self) -> Seq {
        match self {
            Self::Changes {
                from: _,
                to,
                changes: _,
            } => *to,
            Self::Reset { at } => *at,
        }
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
}

/// A slot of one value, shared by the writer, which fills it, and the subscriber, which empties
/// it.
#[derive(Debug)]
pub(crate) struct Slot {
    state: Mutex<State>,
    filled: Condvar,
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
            }),
            filled: Condvar::new(),
        }
    }

    /// Records that the commit `seq` changed what `changes` names, and wakes the subscriber.
    ///
    /// An empty change set is not stored: its number falls inside the next range published.
    ///
    /// # Panics
    ///
    /// When `seq` is not newer than the last commit published, or when `changes` does not
    /// combine with the value not yet taken. Either shows a bug in the writer.
    pub(crate) fn publish(&self, seq: Seq, changes: ChangeSet) {
        let mut state = self.state.lock().expect(POISONED);
        assert!(
            seq > state.newest,
            "commit {seq} published after {}",
            state.newest
        );
        state.newest = seq;
        if named(&changes) == 0 {
            return;
        }
        let merged = match state.value.take() {
            None => Published::Changes {
                from: state
                    .taken
                    .next()
                    .expect("a newer commit exists, so the last one taken has a next"),
                to: seq,
                changes: Box::new(changes),
            },
            Some(Published::Changes {
                from,
                to: _,
                changes: earlier,
            }) => Published::Changes {
                from,
                to: seq,
                changes: Box::new(
                    earlier
                        .then(&changes)
                        .expect("an identifier is never used again, so commits in order combine"),
                ),
            },
            Some(Published::Reset { at: _ }) => Published::Reset { at: seq },
        };
        state.value = Some(bounded(merged));
        drop(state);
        self.filled.notify_all();
    }

    /// Records that the writer has ended, and wakes the subscriber.
    pub(crate) fn close(&self) {
        self.state.lock().expect(POISONED).closed = true;
        self.filled.notify_all();
    }
}

/// The subscriber's handle on the publication slot.
#[derive(Debug)]
pub struct Subscription {
    slot: Arc<Slot>,
}

impl Subscription {
    /// A handle on `slot`.
    pub(crate) const fn new(slot: Arc<Slot>) -> Self {
        Self { slot }
    }

    /// The value not yet taken, if there is one, without waiting.
    #[must_use]
    pub fn take(&self) -> Option<Published> {
        let mut state = self.slot.state.lock().expect(POISONED);
        let value = state.value.take();
        if let Some(published) = &value {
            state.taken = published.last();
        }
        value
    }

    /// The value not yet taken, waiting until the writer publishes one.
    ///
    /// # Errors
    ///
    /// [`StoreError::Closed`] once the writer has ended and every value has been taken.
    pub fn wait(&self) -> Result<Published, StoreError> {
        self.next_value().ok_or(StoreError::Closed)
    }

    /// The value not yet taken, waiting until the writer publishes one, or none once the
    /// writer has ended and every value has been taken.
    fn next_value(&self) -> Option<Published> {
        let mut state = self.slot.state.lock().expect(POISONED);
        loop {
            if let Some(published) = state.value.take() {
                state.taken = published.last();
                return Some(published);
            }
            if state.closed {
                return None;
            }
            state = self.slot.filled.wait(state).expect(POISONED);
        }
    }
}

/// `published`, or a reset at its last commit when its change set names more identifiers than a
/// subscriber is better served by than by reading everything again.
fn bounded(published: Published) -> Published {
    match published {
        Published::Changes { from, to, changes } => {
            if named(&changes) > PUBLISHED_IDS_MOST {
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

    #[test]
    fn an_empty_slot_gives_nothing() {
        once(|| {
            let (_slot, subscription) = subscribed();
            assert_eq!(subscription.take(), None, "nothing was published");
        });
    }

    #[test]
    fn one_commit_is_one_range() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=1));
            assert_eq!(
                subscription.take(),
                Some(Published::Changes {
                    from: seq(1),
                    to: seq(1),
                    changes: Box::new(created(1..=1)),
                }),
                "the one commit"
            );
            assert_eq!(subscription.take(), None, "the value was taken");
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
            assert_eq!(
                subscription.take(),
                Some(Published::Changes {
                    from: seq(1),
                    to: seq(3),
                    changes: Box::new(a.then(&b).unwrap().then(&c).unwrap()),
                }),
                "three commits in one value"
            );
            assert_eq!(subscription.take(), None, "one value only");
        });
    }

    #[test]
    fn an_empty_commit_is_inside_the_next_range() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=1));
            assert_eq!(
                subscription.take(),
                Some(Published::Changes {
                    from: seq(1),
                    to: seq(1),
                    changes: Box::new(created(1..=1)),
                }),
                "the first commit"
            );
            slot.publish(seq(2), ChangeSet::default());
            assert_eq!(
                subscription.take(),
                None,
                "an empty commit alone is not published"
            );
            slot.publish(seq(3), created(2..=2));
            assert_eq!(
                subscription.take(),
                Some(Published::Changes {
                    from: seq(2),
                    to: seq(3),
                    changes: Box::new(created(2..=2)),
                }),
                "the empty commit's number opens the next range"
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
                subscription.take(),
                Some(Published::Changes {
                    from: seq(1),
                    to: seq(2),
                    changes: Box::new(created(1..=8192)),
                }),
                "8,192 identifiers are still a change set"
            );

            slot.publish(seq(3), created(10_001..=14_096));
            slot.publish(seq(4), created(14_097..=18_192));
            slot.publish(seq(5), created(18_193..=18_193));
            assert_eq!(
                subscription.take(),
                Some(Published::Reset { at: seq(5) }),
                "8,193 identifiers are a reset at the commit that crossed the bound"
            );

            slot.publish(seq(6), created(18_194..=18_194));
            slot.publish(seq(7), ChangeSet::default());
            slot.publish(seq(8), created(18_195..=18_195));
            assert_eq!(
                subscription.take(),
                Some(Published::Changes {
                    from: seq(6),
                    to: seq(8),
                    changes: Box::new(created(18_194..=18_195)),
                }),
                "after a reset the ranges go on from it"
            );
        });
    }

    #[test]
    fn one_commit_over_the_bound_is_a_reset() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=8193));
            assert_eq!(
                subscription.take(),
                Some(Published::Reset { at: seq(1) }),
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
                subscription.take(),
                Some(Published::Reset { at: seq(2) }),
                "the reset moves to the newest commit that changed something"
            );
        });
    }

    #[test]
    fn wait_returns_closed_after_the_last_value() {
        once(|| {
            let (slot, subscription) = subscribed();
            slot.publish(seq(1), created(1..=1));
            slot.close();
            assert_eq!(
                subscription.wait(),
                Ok(Published::Changes {
                    from: seq(1),
                    to: seq(1),
                    changes: Box::new(created(1..=1)),
                }),
                "the value left before the close"
            );
            assert_eq!(subscription.wait(), Err(StoreError::Closed), "then closed");
            assert_eq!(subscription.take(), None, "and empty");
        });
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
