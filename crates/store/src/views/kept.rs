// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! How each kind of view is kept current, and what is kept for a sink that has no room.

use core::fmt;
use std::collections::{BTreeSet, VecDeque};

use strum::IntoEnumIterator as _;
use zganda_domain::change::{ChangeSet, Changes};
use zganda_domain::diff::{AggregateDiff, ListDiff, Presence, RecordDiff, Reset};
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::kind::{Kind, Listed};
use zganda_domain::number::{Count, ROW_MAX};
use zganda_domain::view::{
    AggregateDefinition, EAGER_ROWS_MOST, ListDefinition, ListView, RecordDefinition,
    ViewDefinition,
};

use crate::bounds::READ_MOST;
use crate::error::StoreError;
use crate::kinds::Stored;
use crate::publish::Changed;
use crate::reader::IdList;
use crate::sync::Arc;
use crate::sync::atomic::{AtomicBool, Ordering};
use crate::views::compare::{Stale, compare};
use crate::views::edit::{Edit, Script, script};
use crate::views::place::{Placed, place};
use crate::views::sent::{EagerSent, ListSent, RecordSent, RowFault, ViewFault};
use crate::views::sink::Sink;
use crate::views::source::{Frame, Rows};

/// What a change to one kind of entity asks of a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Upkeep {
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
pub(crate) const fn upkeep(definition: &ViewDefinition, kind: Kind) -> Upkeep {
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
pub(crate) fn concerns(definition: &ViewDefinition, changed: &Changed) -> bool {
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
pub(crate) type Mark = Arc<AtomicBool>;

/// A view's sink, with what the sink had no room for.
///
/// From the first item the sink gives back, every later item waits behind it, so that the sink
/// sees the items in the order they were made.
pub(crate) struct Port<T> {
    sink: Box<dyn Sink<T>>,
    kept: VecDeque<T>,
    mark: Mark,
}

impl<T> Port<T> {
    /// A port to `sink`, whose view is closed when `mark` is set.
    #[must_use]
    pub(crate) fn new(sink: Box<dyn Sink<T>>, mark: Mark) -> Self {
        Self {
            sink,
            kept: VecDeque::new(),
            mark,
        }
    }

    /// Offers `item` at once, or keeps it. A view that is marked closed is offered nothing.
    pub(crate) fn offer(&mut self, item: T) {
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
pub(crate) trait Held {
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

/// The bounds a view works within.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tuning {
    /// The most rows of its own, changed, that a list places one by one.
    pub(crate) placed: usize,
    /// The most diffs a list sends for one change.
    pub(crate) diffs: usize,
    /// The most identifiers the open lists hold together.
    pub(crate) ids: usize,
}

/// What a list may hold when it is read.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Room {
    /// The bounds of the store.
    pub(crate) tuning: Tuning,
    /// The identifiers the other open lists hold. The list's own present length is not in it,
    /// so that a list that holds all it may can be listed again at the same length.
    pub(crate) others: usize,
}

/// How a failure of a read ends a view.
pub(crate) const fn fault_of(error: &StoreError) -> ViewFault {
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
        | StoreError::AlreadyOpen
        | StoreError::NoReader
        | StoreError::Closed => ViewFault::Store,
    }
}

/// What a view shows, with the port it sends through.
pub(crate) enum Live {
    Messages(List<Message, ListSent<Message>>),
    Mailboxes(List<Mailbox, EagerSent<Mailbox>>),
    Mailbox(Record<Mailbox>),
    Message(Record<Message>),
    Count(Counted),
}

impl Live {
    pub(crate) fn port(&self) -> &dyn Held {
        match self {
            Self::Messages(list) => &list.port,
            Self::Mailboxes(list) => &list.port,
            Self::Mailbox(record) => &record.port,
            Self::Message(record) => &record.port,
            Self::Count(counted) => &counted.port,
        }
    }

    pub(crate) fn port_mut(&mut self) -> &mut dyn Held {
        match self {
            Self::Messages(list) => &mut list.port,
            Self::Mailboxes(list) => &mut list.port,
            Self::Mailbox(record) => &mut record.port,
            Self::Message(record) => &mut record.port,
            Self::Count(counted) => &mut counted.port,
        }
    }

    /// The port that takes the answer to a request for rows, if the view answers any.
    pub(crate) const fn rows_port(&mut self) -> Option<&mut Port<ListSent<Message>>> {
        match self {
            Self::Messages(list) => Some(&mut list.port),
            Self::Mailboxes(_) | Self::Mailbox(_) | Self::Message(_) | Self::Count(_) => None,
        }
    }

    /// The number of identifiers the view holds.
    pub(crate) const fn ids_held(&self) -> usize {
        match self {
            Self::Messages(list) => list.ids.len(),
            Self::Mailboxes(list) => list.ids.len(),
            Self::Mailbox(_) | Self::Message(_) | Self::Count(_) => 0,
        }
    }

    /// Reads what the view shows from `frame` and offers what that sends. `changed` is what the
    /// snapshot took from the slot, or none when the view is read for the first time.
    pub(crate) fn read<F: Frame>(
        &mut self,
        frame: &F,
        changed: Option<&Changed>,
        room: Room,
    ) -> Result<(), ViewFault> {
        match self {
            Self::Messages(list) => list.read(frame, changed, room),
            Self::Mailboxes(list) => list.read(frame, changed, room),
            Self::Mailbox(record) => record.read(frame, changed.is_none()),
            Self::Message(record) => record.read(frame, changed.is_none()),
            Self::Count(counted) => counted.read(frame, changed.is_none()),
        }
    }
}

/// A view of one entity.
pub(crate) struct Record<K> {
    id: Id<K>,
    presence: Presence,
    port: Port<RecordSent<K>>,
}

impl<K: Stored> Record<K> {
    pub(crate) const fn new(id: Id<K>, port: Port<RecordSent<K>>) -> Self {
        Self {
            id,
            presence: Presence::Absent,
            port,
        }
    }

    /// Reads the entity and sends what changed since the last read, or its first state.
    fn read<F: Frame>(&mut self, frame: &F, first: bool) -> Result<(), ViewFault> {
        let (now, entity) = match frame.get(self.id) {
            Ok(Some(entity)) => (Presence::Present, Some(Ok(entity))),
            Ok(None) => (Presence::Absent, None),
            Err(StoreError::Unreadable { kind, id }) => {
                (Presence::Present, Some(Err(RowFault { kind, id })))
            }
            Err(error) => return Err(fault_of(&error)),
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
pub(crate) struct Counted {
    aggregate: AggregateDefinition,
    count: Count,
    port: Port<AggregateDiff>,
}

impl Counted {
    pub(crate) const fn new(aggregate: AggregateDefinition, port: Port<AggregateDiff>) -> Self {
        Self {
            aggregate,
            count: Count::new(0),
            port,
        }
    }

    /// Reads the number and sends it when it is not the one held, or when it is the first.
    fn read<F: Frame>(&mut self, frame: &F, first: bool) -> Result<(), ViewFault> {
        let now = frame
            .count(&self.aggregate)
            .map_err(|error| fault_of(&error))?;
        if first || now != self.count {
            self.count = now;
            self.port.offer(AggregateDiff::Reset(now));
        }
        Ok(())
    }
}

/// The most rows a list of `definition` holds: what the screen can number, or, for a list sent
/// whole, what such a list may be.
pub(crate) fn rows_most(definition: &ListDefinition) -> usize {
    match definition {
        ListDefinition::Messages(_) => {
            usize::try_from(ROW_MAX).expect("a row number fits the address space")
        }
        ListDefinition::Mailboxes(_) => EAGER_ROWS_MOST,
    }
}

/// A view of rows, which holds the identifier of each in order.
pub(crate) struct List<K: Listed, T> {
    view: ListView<K>,
    /// The most rows a list of its kind holds.
    rows_most: usize,
    ids: Vec<Id<K>>,
    port: Port<T>,
}

impl<K: Listed, T> List<K, T> {
    pub(crate) const fn new(view: ListView<K>, rows_most: usize, port: Port<T>) -> Self {
        Self {
            view,
            rows_most,
            ids: Vec::new(),
            port,
        }
    }

    /// The most rows the list may hold now, and the fault that ends it when it holds more.
    const fn limit(&self, room: Room) -> (usize, ViewFault) {
        let left = room.tuning.ids.saturating_sub(room.others);
        if self.rows_most <= left {
            let most = self.rows_most;
            (most, ViewFault::TooManyRows { most })
        } else {
            let most = room.tuning.ids;
            (left, ViewFault::TooManyHeld { most })
        }
    }

    /// Runs the list's query, `query`, which is given the most identifiers to ask for and
    /// returns one more when the list is longer.
    fn listed(
        &self,
        room: Room,
        query: impl FnOnce(&ListView<K>, usize) -> Result<Vec<Id<K>>, StoreError>,
    ) -> Result<Vec<Id<K>>, ViewFault> {
        let (most, fault) = self.limit(room);
        let ids = query(&self.view, most).map_err(|error| fault_of(&error))?;
        if ids.len() > most {
            Err(fault)
        } else {
            Ok(ids)
        }
    }

    /// The diffs that make the rows held into `now`: one reset when the list is read for the
    /// first time, and after a change the script of what differs, where `of` picks the changes to
    /// the list's kind.
    fn diffs(
        &self,
        now: &[Id<K>],
        changed: Option<&Changed>,
        of: fn(&ChangeSet) -> &Changes<K>,
        diffs_most: usize,
    ) -> Vec<ListDiff<K>> {
        let named: BTreeSet<Id<K>>;
        let stale = match changed {
            None => return vec![ListDiff::Reset(whole(now))],
            Some(Changed::Nothing) => return Vec::new(),
            Some(Changed::Everything) => Stale::Every,
            Some(Changed::Changes(set)) => {
                let ours = of(set);
                named = ours.created() | ours.updated();
                Stale::Named(&named)
            }
        };
        sent_for(compare(&self.ids, now, stale), now, diffs_most)
    }
}

/// The diffs of `edit`, which leads to `now`: one reset when they would be more than
/// `diffs_most`.
fn sent_for<K>(edit: Edit<K>, now: &[Id<K>], diffs_most: usize) -> Vec<ListDiff<K>> {
    match script(edit, now, diffs_most) {
        Script::Diffs(diffs) => diffs,
        Script::Reset(reset) => vec![ListDiff::Reset(reset)],
    }
}

/// A reset to `ids`, which are no more than a list may hold.
fn whole<K>(ids: &[Id<K>]) -> Reset<K> {
    Reset::new(ids.to_vec()).expect("a list is held to the largest row's number of rows")
}

impl List<Message, ListSent<Message>> {
    /// Places the rows a change names among the rows held and sends what differs. The query is
    /// run when the list is read for the first time, when it is not known what changed, and when
    /// too many of its rows did.
    fn read<F: Frame>(
        &mut self,
        frame: &F,
        changed: Option<&Changed>,
        room: Room,
    ) -> Result<(), ViewFault> {
        let placed = match changed {
            Some(Changed::Changes(set)) => place(
                frame,
                &self.view,
                &self.ids,
                set.messages(),
                room.tuning.placed,
            )
            .map_err(|error| fault_of(&error))?,
            None | Some(Changed::Nothing | Changed::Everything) => Placed::Overflow,
        };
        let (now, diffs) = match placed {
            Placed::Edit(edit, now) => {
                let (most, fault) = self.limit(room);
                if now.len() > most {
                    return Err(fault);
                }
                let diffs = sent_for(edit, &now, room.tuning.diffs);
                (now, diffs)
            }
            Placed::Untouched => return Ok(()),
            Placed::Overflow => {
                let now = self.listed(room, |view, most| frame.messages(view, most))?;
                let diffs = self.diffs(&now, changed, ChangeSet::messages, room.tuning.diffs);
                (now, diffs)
            }
        };
        self.ids = now;
        for diff in diffs {
            self.port.offer(ListSent::Diff(diff));
        }
        Ok(())
    }
}

impl List<Mailbox, EagerSent<Mailbox>> {
    /// Runs the query again and sends what differs from the rows held, each diff with the rows
    /// it inserts, changes or resets to. Every row is read before the first diff is offered, so
    /// that a read that fails sends nothing.
    fn read<F: Frame>(
        &mut self,
        frame: &F,
        changed: Option<&Changed>,
        room: Room,
    ) -> Result<(), ViewFault> {
        let now = self.listed(room, |view, most| frame.mailboxes(view, most))?;
        let sent = self
            .diffs(&now, changed, ChangeSet::mailboxes, room.tuning.diffs)
            .into_iter()
            .map(|diff| {
                let rows = rows_of(frame, &diff, &now)?;
                Ok(EagerSent { diff, rows })
            })
            .collect::<Result<Vec<_>, StoreError>>()
            .map_err(|error| fault_of(&error))?;
        self.ids = now;
        for item in sent {
            self.port.offer(item);
        }
        Ok(())
    }
}

/// The row of every identifier `diff` inserts, changes or resets to, in a list that ends as
/// `now`. A script's changes come last, so the rows they name are places in `now`.
fn rows_of<F: Frame, K: Stored>(
    frame: &F,
    diff: &ListDiff<K>,
    now: &[Id<K>],
) -> Result<Rows<K>, StoreError> {
    let place = |number: u32| usize::try_from(number).expect("a row number fits the address space");
    let ids: Vec<Id<K>> = match diff {
        ListDiff::Removed(_) | ListDiff::Moved(_) => Vec::new(),
        ListDiff::Inserted(inserted) => inserted.ids().iter().copied().collect(),
        ListDiff::Changed(run) => now
            .iter()
            .skip(place(run.at().get()))
            .take(place(run.count().get()))
            .copied()
            .collect(),
        ListDiff::Reset(reset) => reset.ids().to_vec(),
    };
    let mut rows = Vec::with_capacity(ids.len());
    for page in ids.chunks(READ_MOST) {
        let asked = IdList::new(page.to_vec()).expect("a page is no longer than a read");
        rows.extend(frame.get_many(&asked)?);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use zganda_domain::change::ChangeSetParts;
    use zganda_domain::view::{
        Direction, MailboxFilter, MailboxSort, MessageFilter, MessageSort, MessageSortKey,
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
