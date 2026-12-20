// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Bringing a message list up to date from the rows a change names, without listing it again.
//!
//! The changed messages are the candidates, and every other row held is at rest: whether it is in
//! the list and where it sorts follow from its own data, which did not change, so the resting rows
//! keep their order among themselves. A candidate's place is told by its **gap**, the number of
//! resting rows before it. The database says which candidates are in the list now and in what
//! order, and whether a resting row comes before a candidate; nothing here knows the order.

use core::fmt;
use std::collections::BTreeMap;

use zganda_domain::change::Changes;
use zganda_domain::entity::Message;
use zganda_domain::id::Id;
use zganda_domain::view::ListView;

use crate::error::{DatabaseClass, StoreError};
use crate::views::compare::longest_increasing;
use crate::views::edit::Edit;
use crate::views::source::Frame;

/// What placing found.
pub(crate) enum Placed<K> {
    /// The edit, and the list it leads to.
    Edit(Edit<K>, Vec<Id<K>>),
    /// No message named is in the list or was: the list is as it was.
    Untouched,
    /// Too many of the messages named are in the list or were.
    Overflow,
}

/// Written by hand so that it asks nothing of `K` and shows the list by its length.
impl<K> fmt::Debug for Placed<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Edit(edit, now) => f.debug_tuple("Edit").field(edit).field(&now.len()).finish(),
            Self::Untouched => f.write_str("Untouched"),
            Self::Overflow => f.write_str("Overflow"),
        }
    }
}

/// Where a candidate was.
struct Was {
    /// Its position in the list held.
    place: usize,
    /// The resting rows before it.
    gap: usize,
}

/// The resting rows, read through the list held and the gaps of the candidates in it, so that
/// they are not copied to be searched.
struct Resting<'a> {
    held: &'a [Id<Message>],
    /// The gap of each candidate held, in the order held, and so ascending.
    gaps: Vec<usize>,
}

impl Resting<'_> {
    const fn len(&self) -> usize {
        self.held.len().saturating_sub(self.gaps.len())
    }

    /// The candidates held before the resting row number `rank`.
    fn candidates_before(&self, rank: usize) -> usize {
        self.gaps.partition_point(|gap| *gap <= rank)
    }

    /// The resting row number `rank`.
    fn row(&self, rank: usize) -> Id<Message> {
        *self
            .held
            .get(rank.saturating_add(self.candidates_before(rank)))
            .expect("the rank of a resting row is below their number")
    }

    /// Appends the resting rows numbered `from` up to `to` to `list`, each run of neighbours with
    /// one copy.
    fn copy(&self, from: usize, to: usize, list: &mut Vec<Id<Message>>) {
        let mut before = self.candidates_before(from);
        let mut start = from.saturating_add(before);
        for gap in self.gaps.iter().skip(before).take_while(|gap| **gap < to) {
            let candidate = gap.saturating_add(before);
            list.extend_from_slice(self.run(start, candidate));
            start = candidate.saturating_add(1);
            before = before.saturating_add(1);
        }
        list.extend_from_slice(self.run(start, to.saturating_add(before)));
    }

    /// The rows held at `start` up to `past`.
    fn run(&self, start: usize, past: usize) -> &[Id<Message>] {
        self.held
            .get(start..past)
            .expect("a run of resting rows lies inside the list held")
    }

    /// The gap of `candidate`, which is in the view and has no fewer than `least` resting rows
    /// before it, by a binary search in which the database compares.
    ///
    /// # Errors
    ///
    /// A database error, with class `Corrupt` when a resting row is not in the view's mailbox: a
    /// message that leaves one is named by the change that takes it out, so only a file changed
    /// by another program holds that.
    fn gap_of<F: Frame>(
        &self,
        frame: &F,
        view: &ListView<Message>,
        candidate: Id<Message>,
        least: usize,
    ) -> Result<usize, StoreError> {
        let (mut low, mut high) = (least, self.len());
        while low < high {
            let middle = usize::midpoint(low, high);
            let before =
                frame
                    .precedes(view, self.row(middle), candidate)?
                    .ok_or(StoreError::Database {
                        class: DatabaseClass::Corrupt,
                        code: 0_i32,
                    })?;
            if before {
                low = middle.saturating_add(1);
            } else {
                high = middle;
            }
        }
        Ok(low)
    }
}

/// The edit that brings `held` up to date for `changes`, with the new sequence, asking `frame`
/// only about the changed rows.
///
/// The new sequence is the one the view's query gives in the same snapshot. No resting row is
/// moved, and the candidates moved are the fewest that can be while it is so.
///
/// When more than `place_most` of the messages named are in the view or in `held`, it is an
/// overflow. The others are not counted, since they cost no comparison: a mailbox that receives
/// many messages is no work for the lists of the others.
///
/// `held` is read once at most to find the candidates in it, and not at all when every message
/// named is a created one. Beside the new sequence the memory used grows with the candidates
/// alone. `frame` is asked once which candidates match, and then for each that does as many
/// comparisons as halving the resting rows takes. How many candidates there are is bounded by what
/// one published change set may name, however many commits it stands for.
///
/// # Errors
///
/// A database error.
// Not inlined, so that the instruction-count benchmark finds the function by its symbol.
#[inline(never)]
pub(crate) fn place<F: Frame>(
    frame: &F,
    view: &ListView<Message>,
    held: &[Id<Message>],
    changes: &Changes<Message>,
    place_most: usize,
) -> Result<Placed<Message>, StoreError> {
    let named = [changes.created(), changes.updated(), changes.destroyed()];
    let mut candidates: Vec<Id<Message>> = named.into_iter().flatten().copied().collect();
    candidates.sort_unstable();
    let matching = frame.matching(view, &candidates)?;
    if matching.len() > place_most {
        return Ok(Placed::Overflow);
    }

    // A created message is not held, so the list is not searched for it. `held` was read at the
    // commit up to which the changes before these were taken, also when the view was opened then,
    // so these begin at the next commit. One they call created had no row before them, since
    // combining commits keeps an identifier created only when none of the earlier ones names it.
    let known = [changes.updated(), changes.destroyed()];
    let mut sought: Vec<Id<Message>> = known.into_iter().flatten().copied().collect();
    sought.sort_unstable();
    let searched = if sought.is_empty() { &[] } else { held };
    let mut was = BTreeMap::new();
    let mut gaps = Vec::new();
    for (position, id) in searched.iter().enumerate() {
        if sought.binary_search(id).is_ok() {
            let gap = position.saturating_sub(gaps.len());
            let _: Option<Was> = was.insert(
                *id,
                Was {
                    place: position,
                    gap,
                },
            );
            gaps.push(gap);
            if gaps.len() > place_most {
                return Ok(Placed::Overflow);
            }
        }
    }
    let entering = matching.iter().filter(|id| !was.contains_key(id)).count();
    if gaps.len().saturating_add(entering) > place_most {
        return Ok(Placed::Overflow);
    }
    if gaps.is_empty() && matching.is_empty() {
        return Ok(Placed::Untouched);
    }
    let resting = Resting { held, gaps };

    let mut now = Vec::with_capacity(resting.len().saturating_add(matching.len()));
    let mut inserted = Vec::new();
    // The candidates that stay: position in the old sequence, position in the new. Those whose gap
    // is the one they had are in `level` as well.
    let mut stays = Vec::new();
    let mut level = Vec::new();
    let mut copied = 0_usize;
    for id in matching {
        // The candidates come in the view's order, so none has a smaller gap than the one before.
        let gap = resting.gap_of(frame, view, id, copied)?;
        resting.copy(copied, gap, &mut now);
        copied = gap;
        let position = now.len();
        now.push(id);
        match was.remove(&id) {
            None => inserted.push((position, id)),
            Some(before) => {
                let stay = (before.place, position);
                stays.push(stay);
                if before.gap == gap {
                    level.push(stay);
                }
            }
        }
    }
    resting.copy(copied, resting.len(), &mut now);

    let mut removed: Vec<usize> = was.into_values().map(|before| before.place).collect();
    removed.sort_unstable();
    // Candidates with one gap may have exchanged places, so an unchanged gap is not enough for a
    // row to keep its place: it must also keep its order among the others.
    let old_places: Vec<usize> = level.iter().map(|(old, _)| *old).collect();
    let mut keeps = longest_increasing(&old_places)
        .into_iter()
        .filter_map(|index| level.get(index))
        .peekable();
    let moved = stays
        .iter()
        .filter(|stay| keeps.next_if_eq(stay).is_none())
        .copied()
        .collect();
    let edit = Edit {
        removed,
        moved,
        inserted,
        changed: stays.iter().map(|(_, new)| *new).collect(),
    };
    Ok(Placed::Edit(edit, now))
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;
    use std::collections::BTreeSet;

    use zganda_domain::diff::{ListDiff, apply};
    use zganda_domain::entity::Mailbox;
    use zganda_domain::number::Count;
    use zganda_domain::view::{
        AggregateDefinition, Direction, MessageFilter, MessageSort, MessageSortKey,
    };

    use super::*;
    use crate::kinds::Stored;
    use crate::reader::IdList;
    use crate::seq::Seq;
    use crate::views::edit::{Script, script};
    use crate::views::source::Rows;

    /// A snapshot that holds one ordered list of messages and counts what is asked of it.
    pub(super) struct Listing {
        pub(super) now: Vec<Id<Message>>,
        matched: Cell<usize>,
        compared: Cell<usize>,
    }

    impl Listing {
        pub(super) fn new(now: &[u64]) -> Self {
            Self {
                now: ids(now),
                matched: Cell::new(0),
                compared: Cell::new(0),
            }
        }

        fn position(&self, id: Id<Message>) -> Option<usize> {
            self.now.iter().position(|other| *other == id)
        }
    }

    impl Frame for Listing {
        fn seq(&self) -> Seq {
            unreachable!("placing asks for no commit number")
        }

        fn get<K: Stored>(&self, _id: Id<K>) -> Result<Option<K>, StoreError> {
            unreachable!("placing reads no entity")
        }

        fn get_many<K: Stored>(&self, _ids: &IdList<K>) -> Result<Rows<K>, StoreError> {
            unreachable!("placing reads no entity")
        }

        fn count(&self, _count: &AggregateDefinition) -> Result<Count, StoreError> {
            unreachable!("placing counts nothing")
        }

        fn messages(
            &self,
            _view: &ListView<Message>,
            _most: usize,
        ) -> Result<Vec<Id<Message>>, StoreError> {
            unreachable!("placing never lists the view")
        }

        fn matching(
            &self,
            _view: &ListView<Message>,
            candidates: &[Id<Message>],
        ) -> Result<Vec<Id<Message>>, StoreError> {
            self.matched.set(self.matched.get().saturating_add(1));
            Ok(self
                .now
                .iter()
                .filter(|id| candidates.contains(id))
                .copied()
                .collect())
        }

        fn precedes(
            &self,
            _view: &ListView<Message>,
            a: Id<Message>,
            b: Id<Message>,
        ) -> Result<Option<bool>, StoreError> {
            self.compared.set(self.compared.get().saturating_add(1));
            Ok(self
                .position(a)
                .zip(self.position(b))
                .map(|(first, second)| first < second))
        }

        fn mailboxes(
            &self,
            _view: &ListView<Mailbox>,
            _most: usize,
        ) -> Result<Vec<Id<Mailbox>>, StoreError> {
            unreachable!("placing lists no mailbox")
        }
    }

    pub(super) fn ids(raws: &[u64]) -> Vec<Id<Message>> {
        raws.iter()
            .map(|raw| Id::from_raw(*raw).expect("a test identifier is not zero"))
            .collect()
    }

    pub(super) fn view() -> ListView<Message> {
        ListView::new(
            MessageFilter::new(Id::from_raw(1).unwrap(), None),
            MessageSort::new(MessageSortKey::ReceivedAt, Direction::Ascending),
        )
    }

    /// The change that leads from `held` to `now` and updates `updated`, which may name rows that
    /// leave the list or are in neither.
    fn change(held: &[u64], now: &[u64], updated: &[u64]) -> Changes<Message> {
        let missing = |from: &[u64], other: &[u64]| -> BTreeSet<Id<Message>> {
            let raws: Vec<u64> = from
                .iter()
                .filter(|raw| !other.contains(raw) && !updated.contains(raw))
                .copied()
                .collect();
            ids(&raws).into_iter().collect()
        };
        Changes::new(
            missing(now, held),
            ids(updated).into_iter().collect(),
            missing(held, now),
        )
        .unwrap()
    }

    /// The diffs that lead from `held` to `now`, after checking that they give `now`.
    fn diffs(held: &[u64], now: &[u64], updated: &[u64]) -> Vec<ListDiff<Message>> {
        let frame = Listing::new(now);
        let changes = change(held, now, updated);
        let (edit, new) = match place(&frame, &view(), &ids(held), &changes, 256).unwrap() {
            Placed::Edit(edit, new) => (edit, new),
            Placed::Untouched => {
                assert_eq!(held, now, "the list is as it was");
                return Vec::new();
            }
            Placed::Overflow => panic!("a few candidates are placed"),
        };
        assert_eq!(new, frame.now, "the new sequence is the listing");
        let Script::Diffs(diffs) = script(edit, &new, 256) else {
            panic!("a short edit is not a reset");
        };
        let mut list = ids(held);
        for diff in &diffs {
            apply(&mut list, diff).expect("each diff fits the list before it");
        }
        assert_eq!(list, frame.now, "the diffs give the listing");
        diffs
    }

    /// Each diff in a short form: its kind, then its numbers.
    fn shown(held: &[u64], now: &[u64], updated: &[u64]) -> Vec<String> {
        diffs(held, now, updated)
            .iter()
            .map(|diff| match diff {
                ListDiff::Removed(run) => {
                    format!("removed {}+{}", run.at().get(), run.count().get())
                }
                ListDiff::Moved(run) => {
                    format!(
                        "moved {}+{} to {}",
                        run.from().get(),
                        run.count().get(),
                        run.to().get()
                    )
                }
                ListDiff::Inserted(run) => {
                    format!("inserted {}+{}", run.at().get(), run.ids().len())
                }
                ListDiff::Changed(run) => {
                    format!("changed {}+{}", run.at().get(), run.count().get())
                }
                ListDiff::Reset(_) => "reset".to_owned(),
            })
            .collect()
    }

    #[test]
    fn a_candidate_that_is_gone_is_removed() {
        assert_eq!(shown(&[1, 2, 3], &[1, 3], &[]), ["removed 1+1"]);
        assert_eq!(
            shown(&[1, 2, 3], &[1, 3], &[2]),
            ["removed 1+1"],
            "also when it only left the view"
        );
    }

    #[test]
    fn a_candidate_that_comes_is_inserted() {
        assert_eq!(shown(&[1, 3], &[1, 2, 3], &[]), ["inserted 1+1"]);
        assert_eq!(
            shown(&[1, 3], &[1, 2, 3], &[2]),
            ["inserted 1+1"],
            "also when it existed before"
        );
    }

    #[test]
    fn a_candidate_that_stays_in_place_is_changed() {
        assert_eq!(shown(&[1, 2, 3], &[1, 2, 3], &[2]), ["changed 1+1"]);
    }

    /// A change set may name a message created and destroyed, or changed, that the list never
    /// held.
    #[test]
    fn a_candidate_in_neither_list_sends_nothing() {
        assert_eq!(shown(&[1, 2], &[1, 2], &[9]), Vec::<String>::new());
        let destroyed =
            Changes::new(BTreeSet::new(), BTreeSet::new(), [ids(&[9])[0]].into()).unwrap();
        let placed = place(
            &Listing::new(&[1, 2]),
            &view(),
            &ids(&[1, 2]),
            &destroyed,
            256,
        );
        assert!(
            matches!(placed, Ok(Placed::Untouched)),
            "one destroyed that the list never held: {placed:?}"
        );
    }

    #[test]
    fn a_candidate_that_moves_up_is_moved_and_changed() {
        assert_eq!(
            shown(&[1, 2, 3, 4], &[1, 4, 2, 3], &[4]),
            ["moved 3+1 to 1", "changed 1+1"]
        );
    }

    #[test]
    fn a_candidate_that_moves_down_is_moved_and_changed() {
        assert_eq!(
            shown(&[1, 2, 3, 4], &[2, 3, 1, 4], &[1]),
            ["moved 0+1 to 2", "changed 2+1"]
        );
    }

    #[test]
    fn two_candidates_enter_one_gap() {
        assert_eq!(
            shown(&[1, 2], &[1, 8, 7, 2], &[]),
            ["inserted 1+2"],
            "in the order the database gives them"
        );
        assert_eq!(
            shown(&[1, 2, 3, 4], &[2, 4, 1, 3], &[1, 4]),
            ["moved 3+1 to 2", "moved 0+1 to 2", "changed 1+2"],
            "one from above and one from below"
        );
    }

    #[test]
    fn two_candidates_exchange_places_in_one_gap() {
        let sent = diffs(&[1, 2, 3, 4], &[1, 3, 2, 4], &[2, 3]);
        let moves = sent
            .iter()
            .filter(|diff| matches!(diff, ListDiff::Moved(_)))
            .count();
        assert_eq!(moves, 1, "one of the two keeps its place: {sent:?}");
        assert!(
            matches!(sent.as_slice(), [ListDiff::Moved(one), ListDiff::Changed(both)]
                if one.count().get() == 1 && (both.at().get(), both.count().get()) == (1, 2)),
            "a move of one row, then both are changed: {sent:?}"
        );
    }

    #[test]
    fn three_candidates_rotate_in_one_gap() {
        assert_eq!(
            shown(&[1, 2, 3, 4, 5], &[1, 4, 2, 3, 5], &[2, 3, 4]),
            ["moved 3+1 to 1", "changed 1+3"],
            "the last goes first and two keep their places"
        );
    }

    #[test]
    fn every_held_row_is_a_candidate() {
        assert_eq!(
            shown(&[1, 2, 3, 4], &[3, 4, 1, 2], &[1, 2, 3, 4]).len(),
            2,
            "a block moves and all four are changed"
        );
        assert_eq!(
            shown(&[1, 2, 3, 4], &[4, 3, 2, 1], &[1, 2, 3, 4]).len(),
            4,
            "three of a reversed list move"
        );
        assert_eq!(shown(&[1, 2], &[], &[]), ["removed 0+2"], "all leave");
    }

    /// Only what changed is said to move, also where one move of a row that did not change would
    /// do for several.
    #[test]
    fn a_resting_row_never_moves() {
        assert_eq!(
            shown(&[1, 2, 3], &[2, 3, 1], &[2, 3]),
            ["moved 1+2 to 0", "changed 0+2"],
            "two go before the one at rest, together"
        );
        assert_eq!(
            shown(&[1, 2, 3], &[2, 9, 3, 1], &[2, 3]),
            [
                "moved 1+1 to 0",
                "moved 2+1 to 1",
                "inserted 1+1",
                "changed 0+1",
                "changed 2+1",
            ],
            "and one by one when a row enters between them"
        );
    }

    #[test]
    fn candidates_enter_leave_and_exchange_at_once() {
        assert_eq!(
            shown(
                &[1, 2, 3, 4, 5, 6, 7],
                &[1, 9, 3, 2, 4, 8, 6, 5],
                &[2, 3, 5, 7]
            ),
            [
                "removed 6+1",
                "moved 2+1 to 1",
                "moved 4+1 to 5",
                "inserted 1+1",
                "inserted 5+1",
                "changed 2+2",
                "changed 7+1",
            ]
        );
    }

    #[test]
    fn the_first_and_last_positions() {
        assert_eq!(shown(&[], &[1], &[]), ["inserted 0+1"], "an empty list");
        assert_eq!(shown(&[1, 2], &[9, 1, 2], &[]), ["inserted 0+1"], "first");
        assert_eq!(shown(&[1, 2], &[1, 2, 9], &[]), ["inserted 2+1"], "last");
        assert_eq!(shown(&[1, 2, 3], &[2, 3], &[]), ["removed 0+1"], "first");
        assert_eq!(shown(&[1, 2, 3], &[1, 2], &[]), ["removed 2+1"], "last");
        assert_eq!(
            shown(&[1, 2, 3], &[3, 1, 2], &[3]),
            ["moved 2+1 to 0", "changed 0+1"],
            "the last goes first"
        );
        assert_eq!(
            shown(&[1, 2, 3], &[2, 3, 1], &[1]),
            ["moved 0+1 to 2", "changed 2+1"],
            "the first goes last"
        );
    }

    #[test]
    fn more_candidates_than_the_bound_overflow() {
        let frame = Listing::new(&[1, 2, 5]);
        // One message leaves, one stays and one enters: they count together.
        let changes = change(&[1, 2, 3], &[1, 2, 5], &[2]);
        let over = place(&frame, &view(), &ids(&[1, 2, 3]), &changes, 2);
        assert!(matches!(over, Ok(Placed::Overflow)), "three are over two");
        assert_eq!(frame.compared.get(), 0, "nothing was compared");
        let within = place(&frame, &view(), &ids(&[1, 2, 3]), &changes, 3);
        assert!(matches!(within, Ok(Placed::Edit(..))), "three are placed");
    }

    #[test]
    fn created_messages_alone_enter_the_list_they_are_in() {
        let place_created = |now: &[u64], new: &[u64]| {
            let created = ids(new).into_iter().collect();
            let changes = Changes::new(created, BTreeSet::new(), BTreeSet::new()).unwrap();
            place(&Listing::new(now), &view(), &ids(&[1, 2, 3]), &changes, 256).unwrap()
        };
        let Placed::Edit(edit, now) = place_created(&[8, 1, 2, 7, 3], &[7, 8, 9]) else {
            panic!("two of the three enter the list");
        };
        assert_eq!(now, ids(&[8, 1, 2, 7, 3]), "the rows held stay around them");
        let entered: Vec<usize> = edit.inserted.iter().map(|(at, _)| *at).collect();
        assert_eq!(entered, [0, 3], "each at its place");
        assert!(
            edit.removed.is_empty() && edit.moved.is_empty() && edit.changed.is_empty(),
            "nothing else happens: {edit:?}"
        );
        let elsewhere = place_created(&[1, 2, 3], &[7, 8, 9]);
        assert!(
            matches!(elsewhere, Placed::Untouched),
            "all are in another mailbox: {elsewhere:?}"
        );
    }

    #[test]
    fn a_candidate_the_list_never_held_does_not_count() {
        let frame = Listing::new(&[1, 2]);
        let changes = change(&[1, 2], &[1, 2], &[2, 7, 8, 9]);
        let placed = place(&frame, &view(), &ids(&[1, 2]), &changes, 1);
        assert!(
            matches!(placed, Ok(Placed::Edit(..))),
            "one of the four is in the list: {placed:?}"
        );
    }

    #[test]
    fn placing_asks_as_often_as_halving_takes() {
        let held: Vec<u64> = (1..=2000).collect();
        let frame = Listing::new(&held);
        let changes = change(&held, &held, &[700]);
        let placed = place(&frame, &view(), &ids(&held), &changes, 256);
        assert!(matches!(placed, Ok(Placed::Edit(..))), "one row is placed");
        assert_eq!(frame.matched.get(), 1, "one question about the candidates");
        assert!(
            frame.compared.get() <= 11,
            "1,999 rows are halved 11 times: {}",
            frame.compared.get()
        );
    }

    #[test]
    fn a_resting_row_out_of_the_mailbox_is_damage() {
        let frame = Listing::new(&[2]);
        let changes = change(&[], &[], &[2]);
        assert_eq!(
            place(&frame, &view(), &ids(&[1]), &changes, 256).err(),
            Some(StoreError::Database {
                class: DatabaseClass::Corrupt,
                code: 0_i32,
            })
        );
    }
}

#[cfg(test)]
mod props {
    use std::collections::BTreeSet;

    use proptest::prelude::*;
    use zganda_domain::diff::apply;

    use super::tests::{Listing, ids, view};
    use super::*;
    use crate::views::edit::{Script, script};

    /// What one message was and is: the second it is received at while it is in the view.
    #[derive(Debug, Clone, Copy)]
    struct Told {
        before: Option<u8>,
        after: Option<u8>,
        /// Whether the change destroys a message that is not in the view after it.
        destroyed: bool,
        changed: bool,
    }

    /// Up to thirty messages whose times often tie, with changes spread over them.
    fn scattered() -> impl Strategy<Value = Vec<Told>> {
        let second = || proptest::option::weighted(0.8_f64, 0_u8..10);
        proptest::collection::vec(
            (second(), second(), any::<bool>(), any::<bool>()).prop_map(
                |(before, after, destroyed, changed)| Told {
                    before,
                    after,
                    destroyed,
                    changed,
                },
            ),
            0..30,
        )
    }

    /// The same with the changes on messages side by side, most of which go to one second.
    fn clustered() -> impl Strategy<Value = Vec<Told>> {
        (scattered(), 0_usize..30, 1_usize..10, 0_u8..10).prop_map(
            |(mut messages, first, run, second)| {
                messages.sort_by_key(|told| told.before);
                let past = first.saturating_add(run);
                for (index, told) in messages.iter_mut().enumerate() {
                    told.changed = (first..past).contains(&index);
                    if !index.is_multiple_of(4) {
                        told.after = told.after.and(Some(second));
                    }
                }
                messages
            },
        )
    }

    /// The numbers of the messages in the view, by time and then by number.
    fn listed(times: impl Iterator<Item = (u64, Option<u8>)>) -> Vec<u64> {
        let mut rows: Vec<(u8, u64)> = times
            .filter_map(|(raw, second)| Some((second?, raw)))
            .collect();
        rows.sort_unstable();
        rows.into_iter().map(|(_, raw)| raw).collect()
    }

    /// The most candidates in both lists that can keep their places while every other row of both
    /// keeps its own, by the quadratic method.
    fn most_kept(held: &[u64], now: &[u64], candidates: &BTreeSet<u64>) -> usize {
        let stays: Vec<(usize, u64)> = now
            .iter()
            .filter_map(|raw| Some((held.iter().position(|other| other == raw)?, *raw)))
            .collect();
        let resting = |raw: &u64| !candidates.contains(raw);
        let mut free: Vec<usize> = Vec::new();
        for (place, (old, raw)) in stays.iter().enumerate() {
            let in_order = stays
                .iter()
                .enumerate()
                .filter(|(_, (_, other))| resting(other))
                .all(|(other_place, (other_old, _))| (other_place < place) == (other_old < old));
            if !resting(raw) && in_order {
                free.push(*old);
            }
        }
        let mut best = vec![1_usize; free.len()];
        for end in 0..free.len() {
            for start in 0..end {
                if free[start] < free[end] {
                    best[end] = best[end].max(best[start].saturating_add(1));
                }
            }
        }
        best.into_iter().max().unwrap_or(0)
    }

    proptest! {
        #[test]
        fn placing_equals_comparing(messages in prop_oneof![scattered(), clustered()]) {
            let numbered = || (1_u64..).zip(&messages);
            let held = listed(numbered().map(|(raw, told)| (raw, told.before)));
            let now = listed(numbered().map(|(raw, told)| {
                (raw, if told.changed { told.after } else { told.before })
            }));
            let candidates: BTreeSet<u64> =
                numbered().filter(|(_, told)| told.changed).map(|(raw, _)| raw).collect();
            let named = |destroyed: bool| -> BTreeSet<Id<Message>> {
                let raws: Vec<u64> = numbered()
                    .filter(|(_, told)| told.changed)
                    .filter(|(_, told)| (told.after.is_none() && told.destroyed) == destroyed)
                    .map(|(raw, _)| raw)
                    .collect();
                ids(&raws).into_iter().collect()
            };
            let changes = Changes::new(BTreeSet::new(), named(false), named(true)).unwrap();

            let old = ids(&held);
            let frame = Listing::new(&now);
            let (edit, new) = match place(&frame, &view(), &old, &changes, 256).unwrap() {
                Placed::Edit(edit, new) => (edit, new),
                Placed::Untouched => {
                    prop_assert_eq!(&held, &now, "the list is as it was");
                    prop_assert!(
                        held.iter().all(|raw| !candidates.contains(raw)),
                        "a row that changed is not left out"
                    );
                    return Ok(());
                }
                Placed::Overflow => {
                    return Err(TestCaseError::fail("thirty candidates are within the bound"));
                }
            };
            prop_assert_eq!(&new, &frame.now, "the new sequence is the listing");

            let gone: Vec<usize> = (0..held.len()).filter(|at| !now.contains(&held[*at])).collect();
            prop_assert_eq!(&edit.removed, &gone, "only what is gone is removed");
            let come: Vec<usize> = (0..now.len()).filter(|at| !held.contains(&now[*at])).collect();
            let entered: Vec<usize> = edit.inserted.iter().map(|(at, _)| *at).collect();
            prop_assert_eq!(entered, come, "only what is new is inserted");
            let stays: Vec<usize> = (0..now.len())
                .filter(|at| held.contains(&now[*at]) && candidates.contains(&now[*at]))
                .collect();
            prop_assert_eq!(&edit.changed, &stays, "every candidate that stays is changed");
            for (from, to) in &edit.moved {
                prop_assert_eq!(held[*from], now[*to], "a move is of one row");
                prop_assert!(candidates.contains(&now[*to]), "only a candidate moves");
            }
            prop_assert_eq!(
                edit.moved.len(),
                stays.len().saturating_sub(most_kept(&held, &now, &candidates)),
                "the fewest moves that leave the other rows where they are"
            );

            let Script::Diffs(diffs) = script(edit, &new, usize::MAX) else {
                return Err(TestCaseError::fail("not a reset"));
            };
            let mut list = old;
            for diff in &diffs {
                prop_assert!(apply(&mut list, diff).is_ok(), "each diff fits");
            }
            prop_assert_eq!(list, new, "the diffs give the listing");
        }
    }
}
