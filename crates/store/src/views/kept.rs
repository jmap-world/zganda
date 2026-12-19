// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! How a view is kept current, and what is kept for a sink that has no room.

use core::fmt;
use std::collections::VecDeque;

use strum::IntoEnumIterator as _;
use zganda_domain::change::{ChangeSet, Changes};
use zganda_domain::id::Id;
use zganda_domain::kind::Kind;
use zganda_domain::view::{AggregateDefinition, ListDefinition, RecordDefinition, ViewDefinition};

use crate::publish::Changed;
use crate::sync::Arc;
use crate::sync::atomic::{AtomicBool, Ordering};
use crate::views::sent::ViewFault;
use crate::views::sink::Sink;

/// What a change to one kind of entity asks of a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Upkeep {
    /// The view does not depend on that kind.
    Nothing,
    /// The view asks about the changed rows only.
    AskChanged,
    /// The view reads its state again.
    RunAgain,
}

/// What a change to entities of `kind` asks of a view of `definition`.
///
/// This is the one place that decides how a definition is kept current. Each arm names every
/// kind, so a kind or a definition added to the domain stops the build here.
#[must_use]
pub const fn upkeep(definition: &ViewDefinition, kind: Kind) -> Upkeep {
    match definition {
        ViewDefinition::List(ListDefinition::Messages(_)) => match kind {
            Kind::Message => Upkeep::AskChanged,
            Kind::Account | Kind::Mailbox | Kind::Thread | Kind::Identity => Upkeep::Nothing,
        },
        ViewDefinition::List(ListDefinition::Mailboxes(_))
        | ViewDefinition::Record(RecordDefinition::Mailbox(_)) => match kind {
            Kind::Mailbox => Upkeep::RunAgain,
            Kind::Account | Kind::Message | Kind::Thread | Kind::Identity => Upkeep::Nothing,
        },
        ViewDefinition::Record(RecordDefinition::Message(_))
        | ViewDefinition::Aggregate(AggregateDefinition::MessageCount(_)) => match kind {
            Kind::Message => Upkeep::RunAgain,
            Kind::Account | Kind::Mailbox | Kind::Thread | Kind::Identity => Upkeep::Nothing,
        },
    }
}

/// Whether the change set names any entity of `kind`.
fn names_any(set: &ChangeSet, kind: Kind) -> bool {
    match kind {
        Kind::Account => !set.accounts().is_empty(),
        Kind::Mailbox => !set.mailboxes().is_empty(),
        Kind::Message => !set.messages().is_empty(),
        Kind::Thread => !set.threads().is_empty(),
        Kind::Identity => !set.identities().is_empty(),
    }
}

/// Whether `changes` names `id`, whether it is created, updated or destroyed.
fn names<K>(changes: &Changes<K>, id: Id<K>) -> bool {
    changes.created().contains(&id)
        || changes.updated().contains(&id)
        || changes.destroyed().contains(&id)
}

/// Whether a record's own identifier is in the change set. Any other view is moved by the
/// kind alone.
fn names_own(definition: &ViewDefinition, set: &ChangeSet) -> bool {
    match definition {
        ViewDefinition::Record(RecordDefinition::Mailbox(id)) => names(set.mailboxes(), *id),
        ViewDefinition::Record(RecordDefinition::Message(id)) => names(set.messages(), *id),
        ViewDefinition::List(_) | ViewDefinition::Aggregate(_) => true,
    }
}

/// Whether what a snapshot took from the slot asks anything of a view of `definition`.
#[must_use]
pub fn concerns(definition: &ViewDefinition, changed: &Changed) -> bool {
    match changed {
        Changed::Nothing => false,
        Changed::Everything => {
            Kind::iter().any(|kind| !matches!(upkeep(definition, kind), Upkeep::Nothing))
        }
        Changed::Changes(set) => Kind::iter().any(|kind| {
            names_any(set, kind)
                && match upkeep(definition, kind) {
                    Upkeep::Nothing => false,
                    Upkeep::AskChanged => true,
                    Upkeep::RunAgain => names_own(definition, set),
                }
        }),
    }
}

/// Set by a view's owner when it closes the view, and read before every offer.
pub type Mark = Arc<AtomicBool>;

/// A view's sink, with what the sink had no room for.
///
/// From the first item the sink gives back, every later item waits behind it, so that the sink
/// sees the items in the order they were made.
pub struct Port<T> {
    sink: Box<dyn Sink<T>>,
    kept: VecDeque<T>,
    mark: Mark,
}

impl<T> Port<T> {
    /// A port to `sink`, whose view is closed when `mark` is set.
    #[must_use]
    pub fn new(sink: Box<dyn Sink<T>>, mark: Mark) -> Self {
        Self {
            sink,
            kept: VecDeque::new(),
            mark,
        }
    }

    /// Offers `item` at once, or keeps it. A view that is marked closed is offered nothing.
    pub fn offer(&mut self, item: T) {
        if self.mark.load(Ordering::SeqCst) {
            return;
        }
        if self.kept.is_empty() {
            if let Err(back) = self.sink.offer(item) {
                self.kept.push_back(back);
            }
        } else {
            self.kept.push_back(item);
        }
    }
}

/// Written by hand so that it shows the number of items kept and no content.
impl<T> fmt::Debug for Port<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Port")
            .field("kept", &self.kept.len())
            .finish_non_exhaustive()
    }
}

/// What the loop asks of a port whatever the type it carries.
pub trait Held {
    /// How many items wait for room.
    fn kept_len(&self) -> usize;

    /// Offers the kept items in order until one comes back. Gives whether none remains. A
    /// marked view's items are dropped.
    fn hand_over(&mut self) -> bool;

    /// Tells the sink that the view ended with `fault`.
    fn ended(&mut self, fault: ViewFault);
}

impl<T> Held for Port<T> {
    fn kept_len(&self) -> usize {
        self.kept.len()
    }

    fn hand_over(&mut self) -> bool {
        while let Some(item) = self.kept.pop_front() {
            if self.mark.load(Ordering::SeqCst) {
                self.kept.clear();
                return true;
            }
            if let Err(back) = self.sink.offer(item) {
                self.kept.push_front(back);
                return false;
            }
        }
        true
    }

    fn ended(&mut self, fault: ViewFault) {
        self.kept.clear();
        self.sink.ended(fault);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use zganda_domain::change::ChangeSetParts;
    use zganda_domain::entity::{Mailbox, Message};
    use zganda_domain::view::{
        Direction, ListView, MailboxFilter, MailboxSort, MessageFilter, MessageSort, MessageSortKey,
    };

    use super::*;
    use crate::sync::{Mutex, MutexGuard};

    fn id<K>(number: u64) -> Id<K> {
        Id::from_raw(number).expect("a test identifier is not zero")
    }

    fn definitions() -> [(ViewDefinition, [Upkeep; 5]); 5] {
        // The columns follow `Kind`'s order: account, mailbox, message, thread, identity.
        let [n, a, r] = [Upkeep::Nothing, Upkeep::AskChanged, Upkeep::RunAgain];
        [
            (
                ViewDefinition::List(ListDefinition::Messages(ListView::new(
                    MessageFilter::new(id(1), None),
                    MessageSort::new(MessageSortKey::ReceivedAt, Direction::Ascending),
                ))),
                [n, n, a, n, n],
            ),
            (
                ViewDefinition::List(ListDefinition::Mailboxes(ListView::new(
                    MailboxFilter::new(id(1)),
                    MailboxSort::ServerOrderThenName,
                ))),
                [n, r, n, n, n],
            ),
            (
                ViewDefinition::Record(RecordDefinition::Mailbox(id(1))),
                [n, r, n, n, n],
            ),
            (
                ViewDefinition::Record(RecordDefinition::Message(id(1))),
                [n, n, r, n, n],
            ),
            (
                ViewDefinition::Aggregate(AggregateDefinition::MessageCount(MessageFilter::new(
                    id(1),
                    None,
                ))),
                [n, n, r, n, n],
            ),
        ]
    }

    #[test]
    fn what_a_change_asks_of_each_view() {
        for (definition, expected) in definitions() {
            let asked: Vec<_> = Kind::iter().map(|kind| upkeep(&definition, kind)).collect();
            assert_eq!(asked, expected, "{definition:?}");
        }
    }

    fn messages(created: &[u64], updated: &[u64]) -> Changed {
        let ids = |numbers: &[u64]| -> BTreeSet<Id<Message>> {
            numbers.iter().map(|&number| id(number)).collect()
        };
        Changed::Changes(Box::new(ChangeSet::new(ChangeSetParts {
            messages: Changes::new(ids(created), ids(updated), BTreeSet::new()).unwrap(),
            ..ChangeSetParts::default()
        })))
    }

    fn mailboxes(updated: u64) -> Changed {
        Changed::Changes(Box::new(ChangeSet::new(ChangeSetParts {
            mailboxes: Changes::new(
                BTreeSet::new(),
                [id::<Mailbox>(updated)].into(),
                BTreeSet::new(),
            )
            .unwrap(),
            ..ChangeSetParts::default()
        })))
    }

    #[test]
    fn a_record_reads_again_only_when_its_own_identifier_is_named() {
        let record = ViewDefinition::Record(RecordDefinition::Message(id(2)));
        assert!(concerns(&record, &messages(&[], &[2])), "named");
        assert!(
            !concerns(&record, &messages(&[3], &[4])),
            "others are named"
        );
        assert!(!concerns(&record, &mailboxes(2)), "another kind");
        assert!(!concerns(&record, &Changed::Nothing), "no change");
        assert!(concerns(&record, &Changed::Everything), "everything");
    }

    #[test]
    fn a_count_reads_again_for_any_message_and_for_nothing_else() {
        let count = ViewDefinition::Aggregate(AggregateDefinition::MessageCount(
            MessageFilter::new(id(1), None),
        ));
        assert!(concerns(&count, &messages(&[9], &[])), "any message");
        assert!(!concerns(&count, &mailboxes(1)), "a mailbox");
        assert!(concerns(&count, &Changed::Everything), "everything");
    }

    fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
        mutex.lock().expect("no thread of the test panicked")
    }

    /// Takes an item only when `room` is true, and notes what it took.
    struct Door {
        room: Arc<Mutex<bool>>,
        taken: Arc<Mutex<Vec<u8>>>,
    }

    impl Sink<u8> for Door {
        fn offer(&mut self, item: u8) -> Result<(), u8> {
            if *locked(&self.room) {
                locked(&self.taken).push(item);
                Ok(())
            } else {
                Err(item)
            }
        }

        fn ended(&mut self, _fault: ViewFault) {}
    }

    #[test]
    fn a_port_keeps_items_in_order_from_the_first_refusal() {
        shuttle::check_random(
            || {
                let room = Arc::new(Mutex::new(false));
                let taken = Arc::new(Mutex::new(Vec::new()));
                let mut port = Port::new(
                    Box::new(Door {
                        room: Arc::clone(&room),
                        taken: Arc::clone(&taken),
                    }),
                    Mark::default(),
                );
                port.offer(1);
                *room.lock().unwrap() = true;
                port.offer(2);
                assert_eq!(port.kept_len(), 2, "the second waits behind the first");
                assert!(taken.lock().unwrap().is_empty(), "nothing passed the first");
                assert!(port.hand_over(), "all taken now");
                assert_eq!(*taken.lock().unwrap(), [1, 2], "in the order made");
            },
            1,
        );
    }

    #[test]
    fn a_marked_port_offers_and_keeps_nothing() {
        shuttle::check_random(
            || {
                let taken = Arc::new(Mutex::new(Vec::new()));
                let mark = Mark::default();
                let mut port = Port::new(
                    Box::new(Door {
                        room: Arc::new(Mutex::new(false)),
                        taken: Arc::clone(&taken),
                    }),
                    Mark::clone(&mark),
                );
                port.offer(1);
                mark.store(true, Ordering::SeqCst);
                port.offer(2);
                assert_eq!(port.kept_len(), 1, "an item is not kept for a closed view");
                assert!(port.hand_over(), "what was kept is dropped");
                assert_eq!(port.kept_len(), 0, "and nothing is left");
                assert!(taken.lock().unwrap().is_empty(), "nothing was offered");
            },
            1,
        );
    }
}
