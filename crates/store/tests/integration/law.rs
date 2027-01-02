// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The law of views, held against a reference computed from the entities alone.
//!
//! A generated script of commits runs on a store with views of every definition open. Each sink
//! plays a consumer: it applies each diff with the domain's `apply`, which refuses one that does
//! not fit; it keeps a row for each identifier it was sent one for and marks it stale when a diff
//! says it changed, so that a change the store did not send is seen; and, when everything has
//! settled, a lazy list asks for the rows it lacks. Then every view must equal the reference, and
//! every row the sinks hold as current must equal the entity.

#[cfg(test)]
mod props {
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::{Arc, Mutex};

    use proptest::prelude::*;
    use proptest::strategy::ValueTree as _;
    use proptest::test_runner::{TestRunner, contextualize_config};
    use zganda_domain::diff::{
        AggregateDiff, ListDiff, Presence, apply, apply_aggregate, apply_record,
    };
    use zganda_domain::entity::{Account, Mailbox, Message, Thread};
    use zganda_domain::id::Id;
    use zganda_domain::keyword::{Keyword, KnownKeyword};
    use zganda_domain::number::{Count, Row, RowCount};
    use zganda_domain::view::{
        AggregateDefinition, KeywordCondition, ListDefinition, ListView, RecordDefinition,
        ViewDefinition,
    };
    use zganda_store::bounds::{READ_MOST, VIEWS_OPEN_MOST};
    use zganda_store::{
        Batch, EagerSent, IdList, ListSent, Operation, RecordSent, Sink, Store, TestOptions,
        ViewFault, Views,
    };
    use zganda_testkit::generators::batch::{
        ACCOUNT_SLOTS, Open, SLOTS, SLOTS_PER_ACCOUNT, Session, Step, script,
    };
    use zganda_testkit::store_oracle::State;
    use zganda_testkit::view_reference::{self, UNUSED_KEYWORD};

    use super::build;
    use zganda_domain::kind::Kind;

    /// The longest script a case runs. Rows move only when two messages of one list change
    /// places in one commit, which the bursts make often.
    const STEPS: usize = 20;

    /// The cases each of these properties runs in the fast group, which the environment replaces.
    ///
    /// A case opens a couple of hundred views, and each one reads again for each commit that
    /// names its kind: about two thirds of a case is settling and reading every view, so the
    /// cost grows with the views and the steps. A few cases already hold every definition to the
    /// reference after each of up to twenty steps.
    const CASES: u32 = 4;

    /// The same for the ways that settle the views after every step: each commit alone, and after
    /// a reset. A case takes half as long again there as where commits are coalesced.
    const SETTLING_CASES: u32 = 3;

    /// The most cases any run takes, whatever count the environment asks for: the slow group's
    /// ten thousand would take more than twenty minutes after a reset.
    const MOST_CASES: u32 = 5_000;

    /// How many scripts the test of the generator's frequencies draws.
    const DRAWN: usize = 6;

    /// How many of them must have each kind of change: half.
    const ENOUGH: usize = 3;

    /// The first server-reference slot of the entities the first commit of a case puts. The
    /// script's own slots are fewer than this.
    const SETUP_SLOT: u8 = 20;
    /// The keyword the first setup message carries, which no burst gives.
    const SETUP_KEYWORD: &str = "x-setup-kept";
    /// A list of more rows than this is long: a row can be placed late in it.
    const LONG: usize = 5;

    /// The messages the first commit puts.
    const SETUP_MESSAGES: u8 = 12;

    /// The times a setup message may have: five, two of them in one second.
    const TIMES: [&str; 5] = [
        "2026-01-01T00:00:00Z",
        "2026-01-01T00:00:01Z",
        "2026-01-01T00:00:01.25Z",
        "2026-01-01T00:00:02Z",
        "2026-01-01T00:00:03Z",
    ];

    /// One message of a burst: the message, its time, its keywords as bits, where it is put and
    /// what happens to it.
    type Touch = (u8, u8, u8, u8, u8);

    /// A step of the pseudo-random generator that sets which offers a sink refuses.
    fn next(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Decides which offers a sink refuses: a share of them, each refused once and taken at the
    /// next try.
    struct Refuser {
        per_mille: u64,
        state: u64,
        refused: bool,
    }

    impl Refuser {
        fn refuses(&mut self) -> bool {
            if self.refused {
                self.refused = false;
                return false;
            }
            if self.per_mille == 0 {
                return false;
            }
            self.refused = next(&mut self.state).checked_rem(1000) < Some(self.per_mille);
            self.refused
        }
    }

    /// One more than `count`.
    const fn bump(count: &mut u64) {
        *count = count.saturating_add(1);
    }

    /// The diffs a list was sent since the views last settled.
    #[derive(Debug, Default, Clone, Copy)]
    struct Interval {
        inserted: u64,
        removed: u64,
        moved: u64,
        changed: u64,
        /// Rows inserted into a list that held more than [`LONG`] rows.
        into_long: u64,
    }

    /// How often each kind of thing happened, to show that the generator reaches it. It counts
    /// message lists only, one interval for each list and settling.
    #[derive(Debug, Default, Clone, Copy)]
    struct Tally {
        inserted: u64,
        removed: u64,
        moved: u64,
        changed: u64,
        /// Rows that arrived in a list of more than [`LONG`] rows.
        into_long: u64,
        /// Intervals with two or more moves in one list.
        several_moves: u64,
        /// Intervals with a move and a change in one list.
        moves_with_changes: u64,
        /// Intervals in which a row moved past a row of the same time.
        past_ties: u64,
        /// Pairs of neighbours in a settled message list that were received at the same instant,
        /// so that the identifier decided their order.
        ties: u64,
        /// Pairs of neighbours in a settled message list.
        pairs: u64,
    }

    impl Tally {
        const ZERO: Self = Self {
            inserted: 0,
            removed: 0,
            moved: 0,
            changed: 0,
            into_long: 0,
            several_moves: 0,
            moves_with_changes: 0,
            past_ties: 0,
            ties: 0,
            pairs: 0,
        };

        const fn add(&mut self, other: Self) {
            self.inserted = self.inserted.saturating_add(other.inserted);
            self.removed = self.removed.saturating_add(other.removed);
            self.moved = self.moved.saturating_add(other.moved);
            self.changed = self.changed.saturating_add(other.changed);
            self.into_long = self.into_long.saturating_add(other.into_long);
            self.several_moves = self.several_moves.saturating_add(other.several_moves);
            self.moves_with_changes = self
                .moves_with_changes
                .saturating_add(other.moves_with_changes);
            self.past_ties = self.past_ties.saturating_add(other.past_ties);
            self.ties = self.ties.saturating_add(other.ties);
            self.pairs = self.pairs.saturating_add(other.pairs);
        }

        /// Counts what one list was sent since it last settled.
        const fn count(&mut self, interval: Interval) {
            self.inserted = self.inserted.saturating_add(interval.inserted);
            self.removed = self.removed.saturating_add(interval.removed);
            self.moved = self.moved.saturating_add(interval.moved);
            self.changed = self.changed.saturating_add(interval.changed);
            self.into_long = self.into_long.saturating_add(interval.into_long);
            if interval.moved >= 2 {
                bump(&mut self.several_moves);
            }
            if interval.moved >= 1 && interval.changed >= 1 {
                bump(&mut self.moves_with_changes);
            }
        }
    }

    /// Keeps the first thing found wrong.
    fn note(slot: &mut Option<String>, text: String) {
        if slot.is_none() {
            *slot = Some(text);
        }
    }

    /// A row a sink holds, and whether a diff has said it may be out of date.
    struct Held<K> {
        entity: K,
        stale: bool,
    }

    /// The state of a consumer of a list.
    struct Listed<K> {
        ids: Vec<Id<K>>,
        rows: BTreeMap<Id<K>, Held<K>>,
        /// The first thing the sink found wrong.
        fault: Option<String>,
        refuser: Refuser,
        /// The rows a lazy list was sent, in order.
        answered: Vec<(Id<K>, K)>,
        /// How many resets the list was sent, the first being its opening.
        resets: u64,
        /// Whether the views were told to read everything again, so that resets are expected.
        resets_expected: bool,
        /// The list when the views last settled.
        settled: Vec<Id<K>>,
        /// The identifiers a diff removed since then.
        removed: BTreeSet<Id<K>>,
        interval: Interval,
    }

    impl<K: Clone + PartialEq> Listed<K> {
        const fn new(refuser: Refuser, resets_expected: bool) -> Self {
            Self {
                ids: Vec::new(),
                rows: BTreeMap::new(),
                fault: None,
                refuser,
                answered: Vec::new(),
                resets: 0,
                resets_expected,
                settled: Vec::new(),
                removed: BTreeSet::new(),
                interval: Interval {
                    inserted: 0,
                    removed: 0,
                    moved: 0,
                    changed: 0,
                    into_long: 0,
                },
            }
        }

        /// The identifiers at `count` rows from `at`.
        fn run(&self, at: Row, count: RowCount) -> Result<Vec<Id<K>>, String> {
            let start = usize::try_from(at.get()).map_err(|error| error.to_string())?;
            let len = usize::try_from(count.get()).map_err(|error| error.to_string())?;
            let end = start.checked_add(len).ok_or("a run past the end")?;
            self.ids
                .get(start..end)
                .map(<[Id<K>]>::to_vec)
                .ok_or_else(|| "a run past the list".to_owned())
        }

        /// Applies `diff` to the identifiers, and its meaning for the rows.
        fn apply_diff(&mut self, diff: &ListDiff<K>) {
            if let Err(text) = self.try_take(diff) {
                note(&mut self.fault, text);
            }
        }

        fn try_take(&mut self, diff: &ListDiff<K>) -> Result<(), String> {
            match diff {
                ListDiff::Inserted(_) => {
                    bump(&mut self.interval.inserted);
                    if self.ids.len() > LONG {
                        bump(&mut self.interval.into_long);
                    }
                }
                ListDiff::Moved(_) => bump(&mut self.interval.moved),
                ListDiff::Removed(_) => bump(&mut self.interval.removed),
                ListDiff::Changed(_) => bump(&mut self.interval.changed),
                ListDiff::Reset(_) => {
                    bump(&mut self.resets);
                    if self.resets > 1 && !self.resets_expected {
                        return Err(
                            "a reset after the first, though no commit asked for one".to_owned()
                        );
                    }
                }
            }
            let named = match diff {
                ListDiff::Removed(removed) => self.run(removed.at(), removed.count())?,
                ListDiff::Changed(changed) => self.run(changed.at(), changed.count())?,
                ListDiff::Inserted(_) | ListDiff::Moved(_) | ListDiff::Reset(_) => Vec::new(),
            };
            apply(&mut self.ids, diff).map_err(|error| format!("{error:?} for {diff:?}"))?;
            match diff {
                ListDiff::Inserted(_) | ListDiff::Moved(_) => {}
                ListDiff::Removed(_) => {
                    for id in &named {
                        drop(self.rows.remove(id));
                    }
                    self.removed.extend(named.iter().copied());
                }
                ListDiff::Changed(_) => {
                    for id in &named {
                        if let Some(row) = self.rows.get_mut(id) {
                            row.stale = true;
                        }
                    }
                }
                ListDiff::Reset(_) => {
                    let kept: BTreeSet<Id<K>> = self.ids.iter().copied().collect();
                    self.rows.retain(|id, _| kept.contains(id));
                    for row in self.rows.values_mut() {
                        row.stale = true;
                    }
                }
            }
            Ok(())
        }

        /// Keeps `entity` as the current row of `id`, when the list holds it.
        fn set(&mut self, id: Id<K>, entity: K) {
            if self.ids.contains(&id) {
                drop(self.rows.insert(
                    id,
                    Held {
                        entity,
                        stale: false,
                    },
                ));
            }
        }

        /// The identifiers that have no current row.
        fn lacking(&self) -> Vec<Id<K>> {
            self.ids
                .iter()
                .filter(|id| self.rows.get(id).is_none_or(|row| row.stale))
                .copied()
                .collect()
        }

        /// Ends an interval: finds a row that a diff removed though it was in the list before and
        /// is in it now, and returns what the list was sent since the last time.
        fn settle(&mut self) -> Interval {
            for id in &self.removed {
                if self.settled.contains(id) && self.ids.contains(id) {
                    note(
                        &mut self.fault,
                        format!("{id:?} was removed though it stays in the list"),
                    );
                }
            }
            self.removed.clear();
            self.settled.clone_from(&self.ids);
            std::mem::take(&mut self.interval)
        }

        /// What is wrong with the identifiers, if anything: a diff that did not fit, or a list
        /// that is not `expected`.
        fn wrong_ids(&self, expected: &[Id<K>]) -> Option<String> {
            if let Some(text) = &self.fault {
                return Some(format!("the sink found a fault: {text}"));
            }
            (self.ids != expected).then(|| format!("the rows are {:?}, not {expected:?}", self.ids))
        }

        /// What is wrong with the rows, if anything: a list with no current row of an
        /// identifier, or a current row that is not the entity.
        fn wrong_rows(&self, entities: &BTreeMap<Id<K>, K>) -> Option<String> {
            if let Some(text) = &self.fault {
                return Some(format!("the sink found a fault: {text}"));
            }
            for id in &self.ids {
                if self.rows.get(id).is_none_or(|row| row.stale) {
                    return Some(format!("no current row of {id:?} after asking"));
                }
            }
            self.rows.iter().find_map(|(id, row)| {
                (!row.stale && entities.get(id) != Some(&row.entity))
                    .then(|| format!("a current row of {id:?} is not the entity"))
            })
        }
    }

    /// The state of a consumer of a record.
    struct Recorded<K> {
        presence: Presence,
        entity: Option<K>,
        fault: Option<String>,
        refuser: Refuser,
    }

    impl<K: PartialEq> Recorded<K> {
        const fn new(refuser: Refuser) -> Self {
            Self {
                presence: Presence::Absent,
                entity: None,
                fault: None,
                refuser,
            }
        }

        /// What is wrong with the record, if anything.
        fn wrong(&self, presence: Presence, entity: Option<&K>) -> Option<String> {
            if let Some(text) = &self.fault {
                return Some(format!("the sink found a fault: {text}"));
            }
            if self.presence != presence {
                return Some(format!(
                    "the record is {:?}, not {presence:?}",
                    self.presence
                ));
            }
            (self.entity.as_ref() != entity).then(|| "the entity is not the stored one".to_owned())
        }
    }

    /// The state of a consumer of a count.
    struct Counted {
        count: Count,
        fault: Option<String>,
        refuser: Refuser,
    }

    /// What a state does with what its view sends.
    trait Absorb<T>: Send {
        /// Takes `item`, or gives it back for a share of the offers, which it takes at the next.
        fn take(&mut self, item: T) -> Result<(), T>;
        fn ended(&mut self, fault: ViewFault);
    }

    /// A sink over the shared state of a consumer.
    struct Law<S>(Arc<Mutex<S>>);

    impl<S: Absorb<T>, T: Send> Sink<T> for Law<S> {
        fn offer(&mut self, item: T) -> Result<(), T> {
            self.0.lock().unwrap().take(item)
        }

        fn ended(&mut self, fault: ViewFault) {
            self.0.lock().unwrap().ended(fault);
        }
    }

    impl Absorb<ListSent<Message>> for Listed<Message> {
        fn take(&mut self, item: ListSent<Message>) -> Result<(), ListSent<Message>> {
            if self.refuser.refuses() {
                return Err(item);
            }
            match item {
                ListSent::Diff(diff) => self.apply_diff(&diff),
                ListSent::Rows(rows) => {
                    for (id, fetched) in rows {
                        match fetched {
                            Ok(entity) => {
                                self.answered.push((id, entity.clone()));
                                self.set(id, entity);
                            }
                            Err(fault) => note(
                                &mut self.fault,
                                format!("a row that could not be read: {fault:?}"),
                            ),
                        }
                    }
                }
            }
            Ok(())
        }

        fn ended(&mut self, fault: ViewFault) {
            note(&mut self.fault, format!("the view ended: {fault:?}"));
        }
    }

    impl Absorb<EagerSent<Mailbox>> for Listed<Mailbox> {
        fn take(&mut self, item: EagerSent<Mailbox>) -> Result<(), EagerSent<Mailbox>> {
            if self.refuser.refuses() {
                return Err(item);
            }
            self.apply_diff(&item.diff);
            for (id, fetched) in item.rows {
                match fetched {
                    Ok(entity) => self.set(id, entity),
                    Err(fault) => note(
                        &mut self.fault,
                        format!("a row that could not be read: {fault:?}"),
                    ),
                }
            }
            Ok(())
        }

        fn ended(&mut self, fault: ViewFault) {
            note(&mut self.fault, format!("the view ended: {fault:?}"));
        }
    }

    impl<K: Send> Absorb<RecordSent<K>> for Recorded<K> {
        fn take(&mut self, item: RecordSent<K>) -> Result<(), RecordSent<K>> {
            if self.refuser.refuses() {
                return Err(item);
            }
            if let Err(error) = apply_record(&mut self.presence, item.diff) {
                note(&mut self.fault, format!("{error:?} for {:?}", item.diff));
            }
            match item.entity {
                None => self.entity = None,
                Some(Ok(entity)) => self.entity = Some(entity),
                Some(Err(fault)) => note(
                    &mut self.fault,
                    format!("an entity that could not be read: {fault:?}"),
                ),
            }
            Ok(())
        }

        fn ended(&mut self, fault: ViewFault) {
            note(&mut self.fault, format!("the view ended: {fault:?}"));
        }
    }

    impl Absorb<AggregateDiff> for Counted {
        fn take(&mut self, item: AggregateDiff) -> Result<(), AggregateDiff> {
            if self.refuser.refuses() {
                return Err(item);
            }
            apply_aggregate(&mut self.count, item);
            Ok(())
        }

        fn ended(&mut self, fault: ViewFault) {
            note(&mut self.fault, format!("the view ended: {fault:?}"));
        }
    }

    /// What an open view's consumer is, with the view's definition.
    enum Probe {
        Messages(ListView<Message>, Arc<Mutex<Listed<Message>>>),
        Mailboxes(ListView<Mailbox>, Arc<Mutex<Listed<Mailbox>>>),
        Mailbox(Id<Mailbox>, Arc<Mutex<Recorded<Mailbox>>>),
        Message(Id<Message>, Arc<Mutex<Recorded<Message>>>),
        Count(AggregateDefinition, Arc<Mutex<Counted>>),
    }

    /// An open view.
    struct Live {
        name: Id<ViewDefinition>,
        definition: ViewDefinition,
        probe: Probe,
        /// The oldest state of the history a row sent now can show: the one the views last
        /// settled at.
        floor: usize,
        /// How many of the rows sent have been checked.
        replayed: usize,
        /// What a message list held when the views last settled.
        prior: Vec<Id<Message>>,
    }

    /// How a case runs its script.
    #[derive(Debug, Clone, Copy)]
    enum Mode {
        /// The views are settled and checked after every commit.
        EachCommitAlone,
        /// The script is cut into stretches, each committed while the views thread is held. The
        /// number is the most rows a list places one by one.
        Coalesced(Option<usize>),
        /// Every commit tells the views to read everything again.
        AfterAReset,
    }

    /// What a case is made of, all generated.
    #[derive(Debug, Clone)]
    struct Plan {
        script: Vec<Step>,
        /// For each step: what happens to the open views, and a number to choose with.
        churn: Vec<(u8, u64)>,
        /// How many offers each sink refuses: none, a few, many.
        refusals: usize,
        seed: u64,
        /// Whether the stretch ends after each step.
        cuts: Vec<bool>,
        /// For each step: the burst of changes to the first commit's messages that takes the
        /// place of the scripted step, or none.
        bursts: Vec<Option<Vec<Touch>>>,
    }

    fn plans(steps: usize) -> impl Strategy<Value = Plan> {
        (
            script(steps),
            proptest::collection::vec((0..10_u8, any::<u64>()), steps),
            0..3_usize,
            any::<u64>(),
            proptest::collection::vec(proptest::bool::weighted(0.3), steps),
            proptest::collection::vec(
                proptest::option::weighted(
                    0.6,
                    proptest::collection::vec(
                        (0..SETUP_MESSAGES, 0..5_u8, 0..4_u8, 0..8_u8, 0..8_u8),
                        1..=6,
                    ),
                ),
                steps,
            ),
        )
            .prop_map(|(script, churn, refusals, seed, cuts, bursts)| Plan {
                script,
                churn,
                refusals,
                seed,
                cuts,
                bursts,
            })
    }

    /// A store that never waits for the disk, as `mode` sets its views.
    fn opening(mode: Mode) -> Open {
        Box::new(move |path| {
            let mut options = TestOptions {
                skip_flush: true,
                ..TestOptions::default()
            };
            match mode {
                Mode::EachCommitAlone => {}
                Mode::Coalesced(placed) => options.place_most = placed,
                Mode::AfterAReset => options.publish_resets = true,
            }
            Store::open_observed(path, options).unwrap().0
        })
    }

    /// A case in progress.
    struct Case {
        session: Session,
        views: Views,
        /// The state after the start and after each commit that was accepted.
        history: Vec<State>,
        live: Vec<Live>,
        closed: Vec<ViewDefinition>,
        known: Vec<ViewDefinition>,
        next: u64,
        per_mille: u64,
        seed: u64,
        tally: Tally,
        resets_expected: bool,
        setup: Setup,
    }

    /// What the first commit of a case put.
    struct Setup {
        account: Id<Account>,
        thread: Id<Thread>,
        /// The mailbox most messages are in, then the other.
        mailboxes: [Id<Mailbox>; 2],
        messages: Vec<Id<Message>>,
    }

    /// Whether the test opens `definition`. A keyword the script's own messages carry at random
    /// is left out: the setup's messages carry `$seen` and `$flagged`, and a list of each
    /// keyword for every mailbox would only open views that stay as they are.
    fn wanted(definition: &ViewDefinition) -> bool {
        let kept = |condition: Option<&KeywordCondition>| match condition {
            None => true,
            Some(KeywordCondition::Has(keyword) | KeywordCondition::Lacks(keyword)) => {
                matches!(
                    keyword,
                    Keyword::Known(KnownKeyword::Seen | KnownKeyword::Flagged)
                ) || [UNUSED_KEYWORD, SETUP_KEYWORD].contains(&keyword.as_str())
            }
        };
        match definition {
            ViewDefinition::List(ListDefinition::Messages(view)) => kept(view.filter().keyword()),
            ViewDefinition::Aggregate(AggregateDefinition::MessageCount(filter)) => {
                kept(filter.keyword())
            }
            ViewDefinition::List(ListDefinition::Mailboxes(_)) | ViewDefinition::Record(_) => true,
        }
    }

    fn selected(pick: u64, index: usize) -> bool {
        let mut mixed = pick ^ u64::try_from(index).unwrap_or(0);
        next(&mut mixed).is_multiple_of(3)
    }

    impl Case {
        fn new(plan: &Plan, mode: Mode) -> Self {
            let mut session = Session::opened_with(tempfile::tempdir().unwrap(), opening(mode));
            // Assigning the slots first names every entity the script can put, so that views
            // of each open before it exists.
            for account in 0..ACCOUNT_SLOTS {
                let slots: Vec<u8> = if account == 0 {
                    (0..SLOTS_PER_ACCOUNT).collect()
                } else {
                    (SLOTS_PER_ACCOUNT..SLOTS).collect()
                };
                for kind in [Kind::Mailbox, Kind::Message] {
                    drop(session.assign(kind, account, &slots).unwrap());
                }
            }
            let setup = Self::put_setup(&mut session);
            let views = session.store().views().unwrap();
            let history = vec![session.read()];
            Self {
                session,
                views,
                history,
                live: Vec::new(),
                closed: Vec::new(),
                known: Vec::new(),
                next: 1,
                per_mille: [0_u64, 20, 200].get(plan.refusals).copied().unwrap_or(0),
                seed: plan.seed,
                tally: Tally::ZERO,
                resets_expected: matches!(mode, Mode::AfterAReset),
                setup,
            }
        }

        /// Puts one account with a thread, two mailboxes of one sort order, and
        /// [`SETUP_MESSAGES`] messages in the first. The mailboxes are named `B` and `b`, which
        /// the display order puts the other way round from byte order. Message `m` has the time
        /// `m % 5` and the keywords of the bits of `m % 4`: so many messages in few places that
        /// lists reach a dozen rows, share times and swap places.
        fn put_setup(session: &mut Session) -> Setup {
            let account = session
                .assigned()
                .iter()
                .find(|one| one.kind == Kind::Account)
                .map(|one| one.account)
                .expect("assigning mailboxes assigned the first account");
            let ids = |assigning: &mut Session, kind: Kind, count: u8| -> Vec<u64> {
                let slots: Vec<u8> = (SETUP_SLOT..SETUP_SLOT.saturating_add(count)).collect();
                assigning.assign(kind, 0, &slots).unwrap()
            };
            let thread = Id::from_raw(ids(session, Kind::Thread, 1)[0]).unwrap();
            let mailboxes: Vec<Id<Mailbox>> = ids(session, Kind::Mailbox, 2)
                .into_iter()
                .map(|raw| Id::from_raw(raw).unwrap())
                .collect();
            let messages: Vec<Id<Message>> = ids(session, Kind::Message, SETUP_MESSAGES)
                .into_iter()
                .map(|raw| Id::from_raw(raw).unwrap())
                .collect();
            let [first, second] = [mailboxes[0], mailboxes[1]];
            let mut operations = vec![
                Operation::PutAccount(build::account(account)),
                Operation::PutThread(build::thread(thread, account)),
                Operation::PutMailbox(build::mailbox(first, account, "B")),
                Operation::PutMailbox(build::mailbox(second, account, "b")),
            ];
            for (number, id) in messages.iter().enumerate() {
                let time = TIMES
                    .iter()
                    .cycle()
                    .nth(number)
                    .expect("a cycle has no end");
                let mut keywords = Self::keywords(u8::try_from(number % 4).unwrap_or(0));
                if number == 0 {
                    keywords.push(Keyword::typed(SETUP_KEYWORD).expect("a keyword"));
                }
                operations.push(Operation::PutMessage(Box::new(build::message(
                    *id,
                    account,
                    thread,
                    &[first],
                    time,
                    &keywords,
                ))));
            }
            drop(
                session
                    .store()
                    .writer()
                    .commit(Batch::new(operations, Vec::new()).unwrap())
                    .unwrap(),
            );
            Setup {
                account,
                thread,
                mailboxes: [first, second],
                messages,
            }
        }

        /// The keywords of the bits of `bits`: `$seen` and `$flagged`.
        fn keywords(bits: u8) -> Vec<Keyword> {
            [(1, KnownKeyword::Seen), (2, KnownKeyword::Flagged)]
                .into_iter()
                .filter(|(bit, _)| bits & bit != 0)
                .map(|(_, keyword)| Keyword::Known(keyword))
                .collect()
        }

        fn latest(&self) -> &State {
            self.history.last().expect("the history holds the start")
        }

        /// Opens `definition` under a new identifier, unless the most views are open.
        fn open(&mut self, definition: ViewDefinition) {
            if self.live.len() >= VIEWS_OPEN_MOST {
                return;
            }
            let name = Id::from_raw(self.next).unwrap();
            self.next = self.next.saturating_add(1);
            let base = self.seed ^ self.next.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let refuser = || Refuser {
                per_mille: self.per_mille,
                state: base,
                refused: false,
            };
            let probe = match &definition {
                ViewDefinition::List(ListDefinition::Messages(view)) => {
                    let held = Arc::new(Mutex::new(Listed::new(refuser(), self.resets_expected)));
                    self.views
                        .open_messages(name, view.clone(), Box::new(Law(Arc::clone(&held))))
                        .unwrap();
                    Probe::Messages(view.clone(), held)
                }
                ViewDefinition::List(ListDefinition::Mailboxes(view)) => {
                    let held = Arc::new(Mutex::new(Listed::new(refuser(), self.resets_expected)));
                    self.views
                        .open_mailboxes(name, view.clone(), Box::new(Law(Arc::clone(&held))))
                        .unwrap();
                    Probe::Mailboxes(view.clone(), held)
                }
                ViewDefinition::Record(RecordDefinition::Mailbox(id)) => {
                    let held = Arc::new(Mutex::new(Recorded::new(refuser())));
                    self.views
                        .open_mailbox(name, *id, Box::new(Law(Arc::clone(&held))))
                        .unwrap();
                    Probe::Mailbox(*id, held)
                }
                ViewDefinition::Record(RecordDefinition::Message(id)) => {
                    let held = Arc::new(Mutex::new(Recorded::new(refuser())));
                    self.views
                        .open_message(name, *id, Box::new(Law(Arc::clone(&held))))
                        .unwrap();
                    Probe::Message(*id, held)
                }
                ViewDefinition::Aggregate(count) => {
                    let held = Arc::new(Mutex::new(Counted {
                        count: Count::new(0),
                        fault: None,
                        refuser: refuser(),
                    }));
                    self.views
                        .open_count(name, count.clone(), Box::new(Law(Arc::clone(&held))))
                        .unwrap();
                    Probe::Count(count.clone(), held)
                }
            };
            self.live.push(Live {
                name,
                definition,
                probe,
                floor: self.history.len().saturating_sub(1),
                replayed: 0,
                prior: Vec::new(),
            });
        }

        /// Opens every definition the latest state gives that was never opened.
        fn open_new(&mut self) {
            let assigned: Vec<_> = self
                .session
                .assigned()
                .iter()
                .filter(|one| {
                    one.reference
                        .get(1)
                        .is_none_or(|slot| *slot < SLOTS || *slot >= SETUP_SLOT)
                })
                .cloned()
                .collect();
            for definition in view_reference::definitions(self.latest(), &assigned) {
                if wanted(&definition) && !self.known.contains(&definition) {
                    self.known.push(definition.clone());
                    self.open(definition);
                }
            }
        }

        fn close_some(&mut self, pick: u64) -> Result<(), TestCaseError> {
            let live = std::mem::take(&mut self.live);
            for (index, mut view) in live.into_iter().enumerate() {
                if selected(pick, index) {
                    view.replay(&self.history)?;
                    self.views.close(view.name);
                    self.closed.push(view.definition);
                } else {
                    self.live.push(view);
                }
            }
            Ok(())
        }

        fn reopen_some(&mut self, pick: u64) {
            let closed = std::mem::take(&mut self.closed);
            for (index, definition) in closed.into_iter().enumerate() {
                if selected(pick, index) {
                    self.open(definition);
                } else {
                    self.closed.push(definition);
                }
            }
        }

        /// What happens to the open views before a step.
        fn churn(&mut self, choice: u8, pick: u64) -> Result<(), TestCaseError> {
            match choice {
                6 => self.open_new(),
                7 => self.close_some(pick)?,
                8 => self.reopen_some(pick),
                9 => {
                    self.close_some(pick)?;
                    self.reopen_some(pick.rotate_left(17));
                }
                _ => {}
            }
            Ok(())
        }

        /// Does one step of the case: the burst if it has one, else the scripted step. `pick`
        /// chooses which lists ask for rows right after a commit.
        fn work(&mut self, step: &Step, burst: Option<&Vec<Touch>>, pick: u64) {
            if let Some(touches) = burst {
                let operations = self.burst(touches);
                self.commit(operations, pick);
                return;
            }
            match step {
                Step::Assign {
                    kind,
                    account,
                    slots,
                } => drop(self.session.assign(*kind, *account, slots).unwrap()),
                Step::Commit(intents, cursors) => {
                    let batch = self.session.batch(intents, cursors);
                    self.commit_batch(batch, pick);
                }
                Step::Reopen => {}
            }
        }

        /// The operations of a burst: each message it names, once, is put as the touch says, or
        /// destroyed. A message the store no longer holds is put again under a new identifier,
        /// since the store refuses one it has destroyed.
        fn burst(&mut self, touches: &[Touch]) -> Vec<Operation> {
            let [first, second] = self.setup.mailboxes;
            let mut used = BTreeSet::new();
            let mut operations = Vec::new();
            for &(number, time, bits, place, fate) in touches {
                let Some(old) = self.setup.messages.get(usize::from(number)).copied() else {
                    continue;
                };
                if !used.insert(number) {
                    continue;
                }
                let present = self.latest().messages.contains_key(&old);
                if fate == 0 && present {
                    operations.push(Operation::DestroyMessage(old));
                    continue;
                }
                let id = if present {
                    old
                } else {
                    let raw = self
                        .session
                        .assign(Kind::Message, 0, &[SETUP_SLOT.saturating_add(number)])
                        .unwrap()[0];
                    let fresh = Id::from_raw(raw).expect("an assigned identifier is not zero");
                    if let Some(held) = self.setup.messages.get_mut(usize::from(number)) {
                        *held = fresh;
                    }
                    fresh
                };
                let places = match place {
                    0 => vec![second],
                    1 => vec![first, second],
                    _ => vec![first],
                };
                operations.push(Operation::PutMessage(Box::new(build::message(
                    id,
                    self.setup.account,
                    self.setup.thread,
                    &places,
                    TIMES
                        .iter()
                        .cycle()
                        .nth(usize::from(time))
                        .expect("a cycle has no end"),
                    &Self::keywords(bits),
                ))));
            }
            operations
        }

        fn commit(&mut self, operations: Vec<Operation>, pick: u64) {
            let batch = Batch::new(operations, Vec::new()).expect("a burst is within the bounds");
            drop(
                self.session
                    .store()
                    .writer()
                    .commit(batch)
                    .expect("the store accepts a burst"),
            );
            self.after_commit(pick);
        }

        fn commit_batch(&mut self, batch: Batch, pick: u64) {
            if self.session.store().writer().commit(batch).is_ok() {
                self.after_commit(pick);
            }
        }

        /// Takes the state a commit left, and asks some lists for rows.
        fn after_commit(&mut self, pick: u64) {
            let state = self.session.read();
            self.history.push(state);
            self.ask_some(pick);
        }

        /// Asks some message lists for a few of their rows at once, while the commit that
        /// returned may not have reached them, and without waiting for the answer. A full queue
        /// turns the request away, which is no matter here.
        fn ask_some(&self, pick: u64) {
            for (index, view) in self.live.iter().enumerate() {
                if !selected(pick ^ 0x5555, index) {
                    continue;
                }
                if let Probe::Messages(_, shared) = &view.probe {
                    let ids: Vec<Id<Message>> = shared
                        .lock()
                        .unwrap()
                        .ids
                        .iter()
                        .skip(usize::try_from(pick % 4).unwrap_or(0))
                        .take(3)
                        .copied()
                        .collect();
                    if !ids.is_empty() {
                        drop(self.views.rows(view.name, IdList::new(ids).unwrap()));
                    }
                }
            }
        }

        /// Settles the views and holds each to the reference.
        fn check(&mut self) -> Result<(), TestCaseError> {
            let state = self.session.read();
            self.views.settle(state.seq).unwrap();
            // Structure, and the rows an eager list was sent.
            for view in &mut self.live {
                self.tally.add(view.structure(&state)?);
                view.floor = self.history.len().saturating_sub(1);
            }
            // Delivery: each lazy list asks for the rows it lacks.
            for view in &self.live {
                if let Probe::Messages(_, held) = &view.probe {
                    let mut lacking = held.lock().unwrap().lacking();
                    while !lacking.is_empty() {
                        let rest = lacking.split_off(lacking.len().min(READ_MOST));
                        let mut ask = IdList::new(lacking).unwrap();
                        let mut tries = 0_u32;
                        while let Err(back) = self.views.rows(view.name, ask) {
                            ask = back;
                            tries = tries.saturating_add(1);
                            prop_assert!(tries < 100_u32, "the queue stays full");
                            self.views.settle(state.seq).unwrap();
                        }
                        lacking = rest;
                    }
                }
            }
            self.views.settle(state.seq).unwrap();
            // Content: every row held as current is the entity.
            for view in &mut self.live {
                view.content(&state)?;
                view.replay(&self.history)?;
            }
            Ok(())
        }

        fn finish(mut self) -> Result<Tally, TestCaseError> {
            for view in &mut self.live {
                view.replay(&self.history)?;
            }
            Ok(self.tally)
        }
    }

    /// A failure of the law, naming the view.
    fn verdict(definition: &ViewDefinition, wrong: Option<String>) -> Result<(), TestCaseError> {
        wrong.map_or(Ok(()), |text| {
            Err(TestCaseError::fail(format!("{definition:?}: {text}")))
        })
    }

    impl Live {
        /// The view's identifiers, presence or number equal the reference's. Returns what the
        /// state showed of ties.
        fn structure(&mut self, state: &State) -> Result<Tally, TestCaseError> {
            let mut tally = Tally::ZERO;
            let wrong = match &self.probe {
                Probe::Messages(view, shared) => {
                    let expected = view_reference::messages(state, view);
                    for pair in expected.windows(2) {
                        bump(&mut tally.pairs);
                        if pair
                            .first()
                            .and_then(|id| state.messages.get(id).map(Message::received_at))
                            == pair
                                .get(1)
                                .and_then(|id| state.messages.get(id).map(Message::received_at))
                        {
                            bump(&mut tally.ties);
                        }
                    }
                    if Self::passed_a_tie(&self.prior, &expected, state) {
                        bump(&mut tally.past_ties);
                    }
                    let (wrong, interval) = {
                        let mut list = shared.lock().unwrap();
                        let interval = list.settle();
                        (list.wrong_ids(&expected), interval)
                    };
                    tally.count(interval);
                    self.prior = expected;
                    wrong
                }
                Probe::Mailboxes(view, shared) => {
                    let expected = view_reference::mailboxes(state, view);
                    let mut list = shared.lock().unwrap();
                    let _: Interval = list.settle();
                    list.wrong_ids(&expected)
                }
                Probe::Mailbox(id, shared) => {
                    let presence = view_reference::presence_of_mailbox(state, *id);
                    shared
                        .lock()
                        .unwrap()
                        .wrong(presence, state.mailboxes.get(id))
                }
                Probe::Message(id, shared) => {
                    let presence = view_reference::presence_of_message(state, *id);
                    shared
                        .lock()
                        .unwrap()
                        .wrong(presence, state.messages.get(id))
                }
                Probe::Count(count, shared) => {
                    let expected = view_reference::count(state, count);
                    let counted = shared.lock().unwrap();
                    counted.fault.clone().or_else(|| {
                        (counted.count != expected)
                            .then(|| format!("the figure is {:?}, not {expected:?}", counted.count))
                    })
                }
            };
            verdict(&self.definition, wrong)?;
            Ok(tally)
        }

        /// Whether two messages of `before` that are in `after` too changed places, and have the
        /// same time of reception in `state`.
        fn passed_a_tie(before: &[Id<Message>], after: &[Id<Message>], state: &State) -> bool {
            let place = |id: &Id<Message>| after.iter().position(|other| other == id);
            before.iter().enumerate().any(|(index, earlier)| {
                before.iter().skip(index.saturating_add(1)).any(|later| {
                    match (place(earlier), place(later)) {
                        (Some(first), Some(second)) => {
                            first > second
                                && state.messages.get(earlier).map(Message::received_at)
                                    == state.messages.get(later).map(Message::received_at)
                        }
                        _ => false,
                    }
                })
            })
        }

        /// Every row the sink holds as current equals the entity in `state`, and no list lacks a
        /// current row.
        fn content(&self, state: &State) -> Result<(), TestCaseError> {
            let wrong = match &self.probe {
                Probe::Messages(_, shared) => shared.lock().unwrap().wrong_rows(&state.messages),
                Probe::Mailboxes(_, shared) => shared.lock().unwrap().wrong_rows(&state.mailboxes),
                Probe::Mailbox(..) | Probe::Message(..) | Probe::Count(..) => None,
            };
            verdict(&self.definition, wrong)
        }

        /// Checks the rows a lazy list was sent since the last check: each is the entity at
        /// some state no older than the last settled one.
        fn replay(&mut self, history: &[State]) -> Result<(), TestCaseError> {
            let Probe::Messages(_, shared) = &self.probe else {
                return Ok(());
            };
            let answered = shared.lock().unwrap().answered.clone();
            for (id, entity) in answered.iter().skip(self.replayed) {
                let current = (self.floor..history.len()).any(|at| {
                    history
                        .get(at)
                        .is_some_and(|state| state.messages.get(id) == Some(entity))
                });
                let wrong = (!current).then(|| {
                    format!(
                        "a row of {id:?} is the entity at no state since {}",
                        self.floor
                    )
                });
                verdict(&self.definition, wrong)?;
            }
            self.replayed = answered.len();
            Ok(())
        }
    }

    /// One step of a case: the scripted step, what happens to the views first, and the burst
    /// that replaces the step, if any.
    struct Work<'a> {
        step: &'a Step,
        churn: (u8, u64),
        burst: Option<&'a Vec<Touch>>,
    }

    /// Runs `plan` in `mode` and returns what happened.
    fn run_case(plan: &Plan, mode: Mode) -> Result<Tally, TestCaseError> {
        let mut case = Case::new(plan, mode);
        case.open_new();
        let steps: Vec<Work<'_>> = plan
            .script
            .iter()
            .zip(plan.churn.iter().copied())
            .zip(plan.bursts.iter())
            .map(|((step, churn), burst)| Work {
                step,
                churn,
                burst: burst.as_ref(),
            })
            .filter(|work| work.burst.is_some() || !matches!(work.step, Step::Reopen))
            .collect();
        match mode {
            Mode::EachCommitAlone | Mode::AfterAReset => {
                for work in &steps {
                    case.work(work.step, work.burst, work.churn.1);
                    case.churn(work.churn.0, work.churn.1)?;
                    case.check()?;
                }
            }
            Mode::Coalesced(_) => {
                let mut start = 0_usize;
                while let Some(first) = steps.get(start) {
                    let mut end = start.saturating_add(1);
                    while end < steps.len()
                        && !plan
                            .cuts
                            .get(end.saturating_sub(1))
                            .copied()
                            .unwrap_or(true)
                    {
                        end = end.saturating_add(1);
                    }
                    case.churn(first.churn.0, first.churn.1)?;
                    let stalled = case.views.stall();
                    for work in steps.get(start..end).unwrap_or_default() {
                        case.work(work.step, work.burst, work.churn.1);
                    }
                    drop(stalled);
                    case.check()?;
                    start = end;
                }
            }
        }
        case.finish()
    }

    /// Holds the law in `mode` for `cases` scripts, or as many as the environment asks for, up to
    /// [`MOST_CASES`]. `name` is the test's, for proptest's messages.
    ///
    /// The `proptest!` macro reads the environment after the configuration it is given, so it
    /// cannot hold a cap.
    fn holds(name: &'static str, mode: Mode, cases: u32) {
        let mut config = contextualize_config(ProptestConfig::with_cases(cases));
        config.cases = config.cases.min(MOST_CASES);
        // Where a failing case is saved is told from the source file.
        config.source_file = Some(file!());
        config.test_name = Some(name);
        let mut runner = TestRunner::new(config);
        if let Err(failure) = runner.run(&plans(STEPS), |plan| run_case(&plan, mode).map(drop)) {
            panic!("{failure}\n{runner}");
        }
    }

    #[test]
    fn the_law_of_views_holds_each_commit_alone() {
        holds("each_commit_alone", Mode::EachCommitAlone, SETTLING_CASES);
    }

    #[test]
    fn the_law_of_views_holds_coalesced() {
        holds("coalesced", Mode::Coalesced(None), CASES);
    }

    #[test]
    fn the_law_of_views_holds_coalesced_placing_one_row() {
        holds("coalesced_placing_one_row", Mode::Coalesced(Some(1)), CASES);
    }

    #[test]
    fn the_law_of_views_holds_after_a_reset() {
        holds("after_a_reset", Mode::AfterAReset, SETTLING_CASES);
    }

    /// The scripts the properties draw must make message lists gain, lose, move and change rows,
    /// move several in one commit, move and change in one commit, move past a row of the same
    /// time, and tie in time, in at least half of them, or the properties prove little.
    #[test]
    fn the_generated_scripts_change_lists_in_every_way() {
        let mut runner = TestRunner::deterministic();
        let strategy = plans(STEPS);
        let mut scripts_with = [0_usize; 8];
        for _ in 0..DRAWN {
            let plan = strategy.new_tree(&mut runner).unwrap().current();
            let tally = run_case(&plan, Mode::EachCommitAlone).unwrap();
            for (seen, count) in scripts_with.iter_mut().zip([
                tally.inserted,
                tally.removed,
                tally.moved,
                tally.several_moves,
                tally.moves_with_changes,
                tally.past_ties,
                tally.changed,
                tally.into_long,
            ]) {
                if count > 0 {
                    *seen = seen.saturating_add(1);
                }
            }
        }
        for (scripts, what) in scripts_with.into_iter().zip([
            "gains a row",
            "loses a row",
            "moves a row",
            "moves several rows of one list in one commit",
            "moves and changes rows of one list in one commit",
            "moves a row past a row of the same time",
            "changes a row",
            "gains a row in a list of more than five rows",
        ]) {
            assert!(
                scripts >= ENOUGH,
                "only {scripts} of {DRAWN} generated scripts have a list that {what}"
            );
        }
    }
}

#[cfg(test)]
mod build {
    //! Entities for the tests of this file.

    use std::collections::BTreeSet;

    use zganda_domain::entity::{
        Account, AccountParts, Attachments, Envelope, EnvelopeParts, Header, Mailbox, MailboxParts,
        Message, MessageMailboxes, MessageParts, Subscription, Thread, ThreadParts,
    };
    use zganda_domain::id::Id;
    use zganda_domain::keyword::Keyword;
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::{MessageSize, SortOrder};
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::{AccountName, MailboxName, Preview};

    pub(super) fn account(id: Id<Account>) -> Account {
        Account::new(AccountParts {
            id,
            name: AccountName::typed("a").unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap()
    }

    pub(super) const fn thread(id: Id<Thread>, account: Id<Account>) -> Thread {
        Thread::new(ThreadParts { id, account })
    }

    /// A top-level mailbox of sort order 0.
    pub(super) fn mailbox(id: Id<Mailbox>, account: Id<Account>, name: &str) -> Mailbox {
        Mailbox::new(MailboxParts {
            id,
            account,
            parent: None,
            name: MailboxName::typed(name).unwrap(),
            role: None,
            sort_order: SortOrder::new(0),
            rights: MailboxRights::empty(),
            subscription: Subscription::Unsubscribed,
        })
        .unwrap()
    }

    /// A message in `mailboxes` (at least one), received at `at`, an RFC 3339 text.
    pub(super) fn message(
        id: Id<Message>,
        account: Id<Account>,
        thread: Id<Thread>,
        mailboxes: &[Id<Mailbox>],
        at: &str,
        keywords: &[Keyword],
    ) -> Message {
        let absent = EnvelopeParts {
            from: Header::Absent,
            sender: Header::Absent,
            reply_to: Header::Absent,
            to: Header::Absent,
            cc: Header::Absent,
            bcc: Header::Absent,
            subject: Header::Absent,
            sent_at: Header::Absent,
            message_id: Header::Absent,
            in_reply_to: Header::Absent,
            references: Header::Absent,
        };
        let mut held = MessageMailboxes::new(mailboxes[0]);
        for other in &mailboxes[1..] {
            let _: bool = held.insert(*other);
        }
        Message::new(MessageParts {
            id,
            account,
            thread,
            mailboxes: held,
            keywords: keywords.iter().cloned().collect::<BTreeSet<_>>(),
            size: MessageSize::new(1),
            received_at: at.parse().unwrap(),
            attachments: Attachments::Absent,
            preview: Preview::typed("").unwrap(),
            envelope: Envelope::new(absent),
        })
        .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::{Arc, Mutex};

    use zganda_domain::diff::{Changed, ListDiff, apply};
    use zganda_domain::entity::{
        Account, AccountParts, Attachments, Envelope, EnvelopeParts, Header, Mailbox, MailboxParts,
        Message, MessageMailboxes, MessageParts, Subscription, Thread, ThreadParts,
    };
    use zganda_domain::id::Id;
    use zganda_domain::keyword::{Keyword, KnownKeyword};
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::{MessageSize, Row, RowCount, SortOrder};
    use zganda_domain::server_ref::ServerRef;
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::{AccountName, MailboxName, Preview};
    use zganda_domain::view::{
        Direction, KeywordCondition, ListView, MessageFilter, MessageSort, MessageSortKey,
        ViewDefinition,
    };
    use zganda_store::{
        AssignList, Batch, ListSent, Operation, Seq, Sink, Store, Synced, TestOptions, ViewFault,
    };
    use zganda_testkit::generators::batch::write_empty_store;

    /// A sink that keeps everything.
    struct Keeping<T>(Arc<Mutex<Vec<T>>>);

    impl<T: Send> Sink<T> for Keeping<T> {
        fn offer(&mut self, item: T) -> Result<(), T> {
            self.0.lock().unwrap().push(item);
            Ok(())
        }

        fn ended(&mut self, fault: ViewFault) {
            panic!("the view ended: {fault:?}");
        }
    }

    fn assigned<K: Synced>(
        writer: &zganda_store::Writer,
        account: Id<Account>,
        prefix: &str,
        count: usize,
    ) -> Vec<Id<K>> {
        let references: Vec<ServerRef<K>> = (0..count)
            .map(|number| ServerRef::from_bytes(format!("{prefix}{number}").as_bytes()).unwrap())
            .collect();
        writer
            .assign(account, &AssignList::new(references).unwrap())
            .unwrap()
    }

    fn commit(writer: &zganda_store::Writer, operations: Vec<Operation>) -> Seq {
        writer
            .commit(Batch::new(operations, Vec::new()).unwrap())
            .unwrap()
            .seq
    }

    #[test]
    fn an_updated_row_that_keeps_its_place_is_changed_and_nothing_else() {
        let directory = tempfile::tempdir().unwrap();
        write_empty_store(directory.path());
        let options = TestOptions {
            skip_flush: true,
            ..TestOptions::default()
        };
        let store = Store::open_observed(directory.path(), options).unwrap().0;
        let writer = store.writer();
        let views = store.views().unwrap();
        let account = writer.assign_account().unwrap();
        let _: Seq = commit(
            &writer,
            vec![Operation::PutAccount(
                Account::new(AccountParts {
                    id: account,
                    name: AccountName::typed("a").unwrap(),
                    services: Services::only(Service::MailStore),
                })
                .unwrap(),
            )],
        );
        let thread: Id<Thread> = assigned(&writer, account, "t", 1)[0];
        let mailbox: Id<Mailbox> = assigned(&writer, account, "b", 1)[0];
        let ids: Vec<Id<Message>> = assigned(&writer, account, "m", 3);
        let put = |id: Id<Message>, second: u8, keywords: &[KnownKeyword]| {
            let absent = EnvelopeParts {
                from: Header::Absent,
                sender: Header::Absent,
                reply_to: Header::Absent,
                to: Header::Absent,
                cc: Header::Absent,
                bcc: Header::Absent,
                subject: Header::Absent,
                sent_at: Header::Absent,
                message_id: Header::Absent,
                in_reply_to: Header::Absent,
                references: Header::Absent,
            };
            Operation::PutMessage(Box::new(
                Message::new(MessageParts {
                    id,
                    account,
                    thread,
                    mailboxes: MessageMailboxes::new(mailbox),
                    keywords: keywords
                        .iter()
                        .map(|&known| Keyword::Known(known))
                        .collect::<BTreeSet<_>>(),
                    size: MessageSize::new(1),
                    received_at: format!("2026-01-01T00:00:{second:02}Z").parse().unwrap(),
                    attachments: Attachments::Absent,
                    preview: Preview::typed("").unwrap(),
                    envelope: Envelope::new(absent),
                })
                .unwrap(),
            ))
        };
        let _: Seq = commit(
            &writer,
            vec![
                Operation::PutThread(Thread::new(ThreadParts {
                    id: thread,
                    account,
                })),
                Operation::PutMailbox(
                    Mailbox::new(MailboxParts {
                        id: mailbox,
                        account,
                        parent: None,
                        name: MailboxName::typed("m").unwrap(),
                        role: None,
                        sort_order: SortOrder::new(0),
                        rights: MailboxRights::empty(),
                        subscription: Subscription::Unsubscribed,
                    })
                    .unwrap(),
                ),
            ],
        );
        let first = commit(
            &writer,
            vec![
                put(ids[0], 1, &[]),
                put(ids[1], 2, &[KnownKeyword::Seen]),
                put(ids[2], 3, &[]),
            ],
        );
        let sent = Arc::new(Mutex::new(Vec::new()));
        let view = ListView::new(
            MessageFilter::new(
                mailbox,
                Some(KeywordCondition::Lacks(Keyword::Known(KnownKeyword::Junk))),
            ),
            MessageSort::new(MessageSortKey::ReceivedAt, Direction::Ascending),
        );
        let name: Id<ViewDefinition> = Id::from_raw(1).unwrap();
        views
            .open_messages(name, view, Box::new(Keeping(Arc::clone(&sent))))
            .unwrap();
        views.settle(first).unwrap();
        let mut held = Vec::new();
        let first_items = std::mem::take(&mut *sent.lock().unwrap());
        for item in first_items {
            let ListSent::Diff(diff) = item else {
                panic!("rows were not asked for");
            };
            apply(&mut held, &diff).unwrap();
        }
        assert_eq!(held, ids, "the list holds the three messages");

        // The middle message loses a keyword the view does not test.
        let second = commit(&writer, vec![put(ids[1], 2, &[])]);
        views.settle(second).unwrap();
        let diffs: Vec<ListDiff<Message>> = std::mem::take(&mut *sent.lock().unwrap())
            .into_iter()
            .map(|item| match item {
                ListSent::Diff(diff) => diff,
                ListSent::Rows(_) => panic!("rows were not asked for"),
            })
            .collect();
        assert_eq!(
            diffs,
            [ListDiff::Changed(
                Changed::new(Row::new(1).unwrap(), RowCount::new(1).unwrap()).unwrap()
            )],
            "one change, of the one row"
        );
        store.close().unwrap();
    }
}
