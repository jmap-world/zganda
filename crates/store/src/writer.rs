// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The writer's loop: it takes requests in order, has each applied, answers the caller and
//! publishes what was committed.
//!
//! The loop knows nothing of SQL. What applies a request is given to it, so that tests run the
//! loop and its callers under many orders of their threads with no database.

use core::num::NonZeroU64;

use zganda_domain::change::ChangeSet;

use crate::assign::References;
use crate::batch::Batch;
use crate::error::StoreError;
use crate::kinds::SyncedKind;
use crate::publish::Slot;
use crate::seq::Seq;
use crate::sync::mpsc;

/// A batch the writer committed: its number and what it changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Committed {
    /// The commit's number.
    pub seq: Seq,
    /// The identifiers the commit created, updated and destroyed.
    pub changes: ChangeSet,
}

/// A request for identifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AssignRequest {
    /// The identifier of a new account made on this machine, which has no server reference.
    Account,
    /// The identifier of each server reference of a kind in an account, in order.
    References {
        /// The kind of entity the identifiers are for.
        kind: SyncedKind,
        /// The number of the account the identifiers belong to.
        account: u64,
        /// The server's reference of each identifier asked for, in order.
        references: References,
    },
}

/// What a caller asks of the writer.
#[derive(Debug)]
pub(crate) enum Request {
    /// Commit a batch.
    Commit(Batch),
    /// Assign identifiers.
    Assign(AssignRequest),
    /// End the writer.
    Close,
}

/// The writer's answer to one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Reply {
    /// The answer to a commit. The commit is boxed because its change set is several times the
    /// size of every other answer.
    Committed(Result<Box<Committed>, StoreError>),
    /// The answer to an assignment of references: the identifiers, in the order of the
    /// references.
    Assigned(Result<Vec<NonZeroU64>, StoreError>),
    /// The answer to an assignment of an account: its identifier.
    AccountAssigned(Result<NonZeroU64, StoreError>),
    /// The answer to a close: whether the database was left tidy. The writer ends after it.
    Closed(Result<(), StoreError>),
}

/// What does the work of a request: the database, or a test's stand-in for it.
pub(crate) trait Apply {
    /// Does what `request` asks and gives the answer.
    fn apply(&mut self, request: Request) -> Reply;
}

/// Takes requests from `requests` until a request to close arrives or every sender is gone, and
/// then closes `slot`.
///
/// Each request is applied, a commit is published into `slot`, and only then is the caller
/// answered, so that a caller who has its answer finds the commit published. A caller that no
/// longer waits for its answer does not stop the loop: its request has been applied all the
/// same.
///
/// Every reply channel must have room for one answer, as a `sync_channel` of capacity 1 or more
/// has, so that the writer never waits for a caller to take its answer.
pub(crate) fn run(
    requests: mpsc::Receiver<(Request, mpsc::SyncSender<Reply>)>,
    mut apply: impl Apply,
    slot: &Slot,
) {
    for (request, reply_to) in requests {
        let closing = match &request {
            Request::Close => true,
            Request::Commit(_) | Request::Assign(_) => false,
        };
        let reply = apply.apply(request);
        if let Reply::Committed(Ok(committed)) = &reply {
            slot.publish(committed.seq, committed.changes.clone());
        }
        // A caller that stopped waiting has dropped its receiver, and the send fails. Its
        // request was applied all the same, and nobody is left to tell.
        drop(reply_to.send(reply));
        if closing {
            break;
        }
    }
    slot.close();
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use zganda_domain::change::{ChangeSetParts, Changes};
    use zganda_domain::entity::Mailbox;
    use zganda_domain::id::Id;
    use zganda_domain::server_ref::ServerRef;

    use super::*;
    use crate::assign::AssignList;
    use crate::bounds::WRITER_QUEUE;
    use crate::publish::{Changed, Subscription, Woken};
    use crate::sync::{Arc, Mutex, thread};

    /// The schedules each test runs. Each takes well under a millisecond, so a thousand stay
    /// inside the fast group's limit per test.
    const SCHEDULES: usize = 1000;

    /// The schedules of the test that sends a hundred commits. Fewer suffice: its one caller
    /// waits for each answer before it sends again, so every commit meets the same few orders of
    /// the caller and the writer, and each schedule already passes through them a hundred times.
    const LONG_SCHEDULES: usize = 250;

    type Sender = mpsc::SyncSender<(Request, mpsc::SyncSender<Reply>)>;

    /// The change set of commit `number`: it creates message `number` and updates the message
    /// before it, so that consecutive commits merge in more than one way.
    fn changes_of(number: u64) -> ChangeSet {
        let created: BTreeSet<_> = [Id::from_raw(number).unwrap()].into();
        let updated: BTreeSet<_> = (1..number)
            .last()
            .map(|before| Id::from_raw(before).unwrap())
            .into_iter()
            .collect();
        ChangeSet::new(ChangeSetParts {
            messages: Changes::new(created, updated, BTreeSet::new()).unwrap(),
            ..ChangeSetParts::default()
        })
    }

    /// Numbers each commit one more than the last, gives it `changes_of` its number, and logs it
    /// before answering, as a commit is durable before the writer answers.
    struct Numbering {
        last: Seq,
        log: Arc<Mutex<Vec<Committed>>>,
    }

    impl Apply for Numbering {
        fn apply(&mut self, request: Request) -> Reply {
            match request {
                Request::Commit(_batch) => {
                    self.last = self.last.next().unwrap();
                    let committed = Committed {
                        seq: self.last,
                        changes: changes_of(self.last.get()),
                    };
                    self.log.lock().unwrap().push(committed.clone());
                    Reply::Committed(Ok(Box::new(committed)))
                }
                Request::Assign(AssignRequest::References {
                    kind: _,
                    account: _,
                    references,
                }) => Reply::Assigned(Ok((1..)
                    .filter_map(NonZeroU64::new)
                    .take(references.len())
                    .collect())),
                Request::Assign(AssignRequest::Account) => {
                    Reply::AccountAssigned(Ok(NonZeroU64::MIN))
                }
                Request::Close => Reply::Closed(Ok(())),
            }
        }
    }

    /// A writer thread over a fresh `Numbering`, with its sender, its log, the subscription and
    /// the thread's handle.
    struct Started {
        sender: Sender,
        log: Arc<Mutex<Vec<Committed>>>,
        subscription: Subscription,
        writer: thread::JoinHandle<()>,
    }

    fn start() -> Started {
        let (sender, requests) = mpsc::sync_channel(WRITER_QUEUE);
        let log = Arc::new(Mutex::new(Vec::new()));
        let slot = Arc::new(Slot::new(Seq::new(0)));
        let subscription = Subscription::new(Arc::clone(&slot));
        let apply = Numbering {
            last: Seq::new(0),
            log: Arc::clone(&log),
        };
        let writer = thread::spawn(move || run(requests, apply, &slot));
        Started {
            sender,
            log,
            subscription,
            writer,
        }
    }

    fn batch() -> Batch {
        Batch::new(Vec::new(), Vec::new()).unwrap()
    }

    /// Sends a commit and waits for its answer.
    fn commit(sender: &Sender) -> Committed {
        let (reply_to, reply) = mpsc::sync_channel(1);
        sender.send((Request::Commit(batch()), reply_to)).unwrap();
        match reply.recv().unwrap() {
            Reply::Committed(committed) => *committed.unwrap(),
            other @ (Reply::Assigned(_) | Reply::AccountAssigned(_) | Reply::Closed(_)) => {
                panic!("a commit was answered with {other:?}")
            }
        }
    }

    /// What the subscriber takes in a snapshot begun now. The last commit logged stands for the
    /// last one a snapshot of the database would see.
    fn take(subscription: &Subscription, log: &Mutex<Vec<Committed>>) -> (Seq, Changed) {
        subscription
            .take_at(|| {
                let seen = log
                    .lock()
                    .unwrap()
                    .last()
                    .map_or(Seq::new(0), |committed| committed.seq);
                Ok((seen, seen))
            })
            .unwrap()
    }

    #[test]
    fn the_writer_never_waits_for_the_subscriber() {
        shuttle::check_random(
            || {
                let started = start();
                for number in 1..=100 {
                    assert_eq!(
                        commit(&started.sender).seq,
                        Seq::new(number),
                        "answered in order"
                    );
                }
                drop(started.sender);
                started.writer.join().unwrap();
                assert_eq!(
                    started.log.lock().unwrap().len(),
                    100,
                    "every commit applied"
                );
                drop(started.subscription);
            },
            LONG_SCHEDULES,
        );
    }

    #[test]
    fn what_is_taken_is_what_was_committed() {
        shuttle::check_random(
            || {
                let started = start();
                let log = Arc::clone(&started.log);
                let subscription = started.subscription;
                let subscriber = thread::spawn(move || {
                    let _waker = subscription.attend();
                    let mut last = Seq::new(0);
                    let mut combined = ChangeSet::default();
                    while subscription.wait_any() == Woken::Published {
                        let (seen, changed) = take(&subscription, &log);
                        assert!(seen > last, "each value ends at a newer commit");
                        last = seen;
                        match changed {
                            Changed::Changes(set) => {
                                combined = combined.then(&set).unwrap();
                            }
                            Changed::Nothing | Changed::Everything => {
                                panic!("every commit names an identifier or two: {changed:?}")
                            }
                        }
                        // What was taken is the commits up to the one seen and no others.
                        let so_far = log
                            .lock()
                            .unwrap()
                            .iter()
                            .filter(|committed| committed.seq <= seen)
                            .try_fold(ChangeSet::default(), |before, committed| {
                                before.then(&committed.changes)
                            })
                            .unwrap();
                        assert_eq!(combined, so_far, "the commits up to {seen}");
                    }
                    last
                });
                for _ in 0_u8..5 {
                    drop(commit(&started.sender));
                }
                drop(started.sender);
                started.writer.join().unwrap();
                assert_eq!(
                    subscriber.join().unwrap(),
                    Seq::new(5),
                    "the subscriber was told of every commit before the end"
                );
            },
            SCHEDULES,
        );
    }

    #[test]
    fn the_last_commit_arrives_without_another_write() {
        shuttle::check_random(
            || {
                let started = start();
                drop(commit(&started.sender));
                drop(take(&started.subscription, &started.log));
                drop(commit(&started.sender));
                let last = commit(&started.sender);
                assert_eq!(
                    started.subscription.wait_any(),
                    Woken::Published,
                    "there is something to take"
                );
                let (seen, changed) = take(&started.subscription, &started.log);
                assert_eq!(seen, last.seq, "up to the last commit");
                assert_eq!(
                    changed,
                    Changed::Changes(Box::new(changes_of(2).then(&changes_of(3)).unwrap())),
                    "the two commits not yet taken"
                );
                drop(started.sender);
                started.writer.join().unwrap();
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_dropped_reply_does_not_stop_the_commit() {
        shuttle::check_random(
            || {
                let started = start();
                let (reply_to, reply) = mpsc::sync_channel(1);
                drop(reply);
                started
                    .sender
                    .send((Request::Commit(batch()), reply_to))
                    .unwrap();
                assert_eq!(
                    commit(&started.sender).seq,
                    Seq::new(2),
                    "the dropped caller's batch took the first number"
                );
                assert_eq!(
                    take(&started.subscription, &started.log).1,
                    Changed::Changes(Box::new(changes_of(1).then(&changes_of(2)).unwrap())),
                    "both commits are published"
                );
                drop(started.sender);
                started.writer.join().unwrap();
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_full_queue_makes_the_caller_wait() {
        shuttle::check_random(
            || {
                let started = start();
                // Every caller is started before any is joined, so that more of them wait at
                // once than the queue holds.
                let mut callers = Vec::new();
                for _ in 0..WRITER_QUEUE + 2 {
                    let sender = started.sender.clone();
                    callers.push(thread::spawn(move || commit(&sender).seq));
                }
                let numbers: BTreeSet<_> = callers
                    .into_iter()
                    .map(|caller| caller.join().unwrap().get())
                    .collect();
                let expected: BTreeSet<_> =
                    (1..=u64::try_from(WRITER_QUEUE + 2).unwrap()).collect();
                assert_eq!(
                    numbers, expected,
                    "every caller was answered, each with its own number"
                );
                drop(started.sender);
                started.writer.join().unwrap();
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_close_ends_the_writer_and_the_slot() {
        shuttle::check_random(
            || {
                let started = start();
                drop(commit(&started.sender));
                let (reply_to, reply) = mpsc::sync_channel(1);
                started.sender.send((Request::Close, reply_to)).unwrap();
                assert_eq!(
                    reply.recv().unwrap(),
                    Reply::Closed(Ok(())),
                    "the close is answered"
                );
                started.writer.join().unwrap();
                assert_eq!(
                    take(&started.subscription, &started.log).1,
                    Changed::Changes(Box::new(changes_of(1))),
                    "the commit before the close is still there"
                );
                assert_eq!(
                    started.subscription.wait_any(),
                    Woken::Closed,
                    "and then the slot is closed, though a sender is still held"
                );
                drop(started.sender);
            },
            SCHEDULES,
        );
    }

    #[test]
    fn an_assignment_is_answered_and_publishes_nothing() {
        shuttle::check_random(
            || {
                let started = start();
                let (reply_to, reply) = mpsc::sync_channel(1);
                let references = ["a", "b"]
                    .map(|name| ServerRef::from_bytes(name.as_bytes()).unwrap())
                    .to_vec();
                let request = AssignRequest::References {
                    kind: SyncedKind::Mailbox,
                    account: 1,
                    references: AssignList::<Mailbox>::new(references).unwrap().octets(),
                };
                started
                    .sender
                    .send((Request::Assign(request), reply_to))
                    .unwrap();
                assert_eq!(
                    reply.recv().unwrap(),
                    Reply::Assigned(Ok(vec![NonZeroU64::MIN, NonZeroU64::new(2).unwrap()])),
                    "two numbers"
                );
                drop(started.sender);
                started.writer.join().unwrap();
                assert!(
                    !started.subscription.has_news(),
                    "no commit, nothing published"
                );
            },
            SCHEDULES,
        );
    }
}
