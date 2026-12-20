// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! How one list of identifiers becomes another, and the diffs that say so.
//!
//! An [`Edit`] names positions only. [`script`] turns it into diffs ordered so that each one's
//! positions are true when it is applied to the list the earlier diffs left, or into one reset
//! when the diffs would be more than a bound.

use core::fmt;

use zganda_domain::diff::{Changed, Inserted, ListDiff, Moved, Removed, Reset};
use zganda_domain::id::Id;
use zganda_domain::number::{Row, RowCount};

/// How one sequence becomes another, in positions. Rows not named keep their order.
pub struct Edit<K> {
    /// Positions in the old sequence of the rows that leave, ascending.
    pub removed: Vec<usize>,
    /// Rows that stay and change place: position in the old sequence, position in the new,
    /// ascending in the new. No row in it could have kept its place: a row that lies where it
    /// is going is not named, so every run of it is a move to another place.
    pub moved: Vec<(usize, usize)>,
    /// Rows that enter: position in the new sequence and identifier, ascending.
    pub inserted: Vec<(usize, Id<K>)>,
    /// Positions in the new sequence of the staying rows whose entity changed, ascending.
    pub changed: Vec<usize>,
}

/// What is sent for one change.
pub enum Script<K> {
    /// The diffs, in the order they are applied.
    Diffs(Vec<ListDiff<K>>),
    /// The whole new list, when the diffs would be more than the bound.
    Reset(Reset<K>),
}

/// Written by hand so that it asks nothing of `K` and shows the rows by their number.
impl<K> fmt::Debug for Edit<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Edit")
            .field("removed", &self.removed)
            .field("moved", &self.moved)
            .field("inserted", &self.inserted.len())
            .field("changed", &self.changed)
            .finish()
    }
}

/// Written by hand so that it asks nothing of `K`.
impl<K> fmt::Debug for Script<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Diffs(diffs) => f.debug_tuple("Diffs").field(diffs).finish(),
            Self::Reset(reset) => f.debug_tuple("Reset").field(reset).finish(),
        }
    }
}

/// Whether `next` is the position after `last`.
const fn follows(last: usize, next: usize) -> bool {
    matches!(last.checked_add(1), Some(after) if after == next)
}

/// Whether two moved rows were neighbours in the old sequence and are in the new, in the same
/// order.
const fn moved_join(last: &(usize, usize), next: &(usize, usize)) -> bool {
    follows(last.0, next.0) && follows(last.1, next.1)
}

/// Whether two inserted rows lie side by side.
const fn inserted_join<K>(last: &(usize, Id<K>), next: &(usize, Id<K>)) -> bool {
    follows(last.0, next.0)
}

/// The number of diffs [`script`] builds for `edit`, found without building them.
fn diffs_in<K>(edit: &Edit<K>) -> usize {
    [
        edit.removed
            .chunk_by(|last, next| follows(*last, *next))
            .count(),
        edit.moved.chunk_by(moved_join).count(),
        edit.inserted.chunk_by(inserted_join).count(),
        edit.changed
            .chunk_by(|last, next| follows(*last, *next))
            .count(),
    ]
    .into_iter()
    .fold(0_usize, usize::saturating_add)
}

/// The row at `position`.
fn row(position: usize) -> Row {
    u32::try_from(position)
        .ok()
        .and_then(|number| Row::new(number).ok())
        .expect("a list holds at most the largest row's number of rows")
}

/// The count of `rows` rows.
fn count(rows: usize) -> RowCount {
    u32::try_from(rows)
        .ok()
        .and_then(|number| RowCount::new(number).ok())
        .expect("a run is not empty and a list holds at most the largest row's number of rows")
}

/// The first row of a run, which is never empty.
const fn head<T>(run: &[T]) -> &T {
    run.first().expect("a run holds a row")
}

/// The rows of a list in the order they have now, as ranges of the numbers they had when moving
/// began. A move cuts a run out and puts it back, so the list is held as a few ranges whose
/// number grows with the moves and not with the rows.
struct Order {
    /// Half-open ranges, in the order of the list.
    ranges: Vec<(usize, usize)>,
}

impl Order {
    /// The order of `rows` rows no move has touched.
    fn new(rows: usize) -> Self {
        Self {
            ranges: vec![(0, rows)],
        }
    }

    /// Takes the rows numbered `first` up to `past` out. They lie side by side in the list.
    /// Returns the position of the first of them.
    fn cut(&mut self, first: usize, past: usize) -> usize {
        let mut kept = Vec::with_capacity(self.ranges.len().saturating_add(1));
        let mut before = 0_usize;
        let mut seen = false;
        for &(start, end) in &self.ranges {
            if end <= first || start >= past {
                kept.push((start, end));
                if !seen {
                    before = before.saturating_add(end.saturating_sub(start));
                }
                continue;
            }
            if start < first {
                kept.push((start, first));
                if !seen {
                    before = before.saturating_add(first.saturating_sub(start));
                }
            }
            seen = true;
            if end > past {
                kept.push((past, end));
            }
        }
        self.ranges = kept;
        before
    }

    /// The position of the row numbered `number`.
    fn position(&self, number: usize) -> usize {
        let mut before = 0_usize;
        for &(start, end) in &self.ranges {
            if (start..end).contains(&number) {
                return before.saturating_add(number.saturating_sub(start));
            }
            before = before.saturating_add(end.saturating_sub(start));
        }
        unreachable!("every row of the list is in a range")
    }

    /// Puts the rows numbered `first` up to `past` in at `position`.
    fn put(&mut self, position: usize, first: usize, past: usize) {
        let mut placed = Vec::with_capacity(self.ranges.len().saturating_add(2));
        let mut before = 0_usize;
        let mut done = false;
        for &(start, end) in &self.ranges {
            let length = end.saturating_sub(start);
            if !done && position < before.saturating_add(length) {
                let cut = start.saturating_add(position.saturating_sub(before));
                if cut > start {
                    placed.push((start, cut));
                }
                placed.push((first, past));
                if cut < end {
                    placed.push((cut, end));
                }
                done = true;
            } else {
                placed.push((start, end));
            }
            before = before.saturating_add(length);
        }
        if !done {
            placed.push((first, past));
        }
        self.ranges = placed;
    }
}

/// The moves of `edit` as diffs, over a list that holds `stays` rows once the removed ones are
/// gone.
///
/// The moved rows are taken in their new order, and each run goes right after the row that
/// precedes it in the new order, which has already found its place: it is a row that is not
/// moved or one an earlier run carried. Each run's positions are read from the list the earlier
/// runs left.
fn moves<K>(
    removed: &[usize],
    moved: &[(usize, usize)],
    inserted: &[(usize, Id<K>)],
    stays: usize,
) -> Vec<ListDiff<K>> {
    // The number a row has once the removed rows are gone.
    let trimmed = |old: usize| old.saturating_sub(removed.partition_point(|gone| *gone < old));
    // Where each moved row goes among the staying rows in their new order, which is its new
    // position less the inserted rows before it.
    let target =
        |new: usize| new.saturating_sub(inserted.partition_point(|(place, _)| *place < new));
    let targets: Vec<usize> = moved.iter().map(|(_, new)| target(*new)).collect();
    let mut numbers: Vec<usize> = moved.iter().map(|(old, _)| trimmed(*old)).collect();
    numbers.sort_unstable();
    // For each moved row in the old order, the rows that rest in place before it.
    let gaps: Vec<usize> = numbers
        .iter()
        .enumerate()
        .map(|(rank, number)| number.saturating_sub(rank))
        .collect();
    // The number of the row that rests in place and is at `slot` in the new order: the one with
    // that rank among the resting rows, which keep their order, then past the moved rows before it.
    let resting_at = |slot: usize| {
        let rank = slot.saturating_sub(targets.partition_point(|other| *other < slot));
        rank.saturating_add(gaps.partition_point(|gap| *gap <= rank))
    };

    let mut order = Order::new(stays);
    let mut diffs = Vec::new();
    let mut done = 0_usize;
    for run in moved.chunk_by(moved_join) {
        let &(old, new) = head(run);
        let first = trimmed(old);
        let past = first.saturating_add(run.len());
        let slot = target(new);
        let from = order.cut(first, past);
        let to = slot.checked_sub(1).map_or(0, |before| {
            // The row before is the last row of the run before this one when that is moved
            // too, and a resting row otherwise.
            let carried = done.checked_sub(1).and_then(|last| {
                let (old_last, _) = moved.get(last)?;
                (targets.get(last) == Some(&before)).then(|| trimmed(*old_last))
            });
            let after = carried.unwrap_or_else(|| resting_at(before));
            order.position(after).saturating_add(1)
        });
        order.put(to, first, past);
        diffs.push(ListDiff::Moved(
            Moved::new(row(from), count(run.len()), row(to))
                .expect("a run that is not in place has another place to go to"),
        ));
        done = done.saturating_add(run.len());
    }
    diffs
}

/// The diffs of `edit`, which turns a list into `new`, or a reset to `new` when they would be
/// more than `diffs_most`.
///
/// The diffs are, in this order: removals from the highest run to the lowest, so that the places
/// of the runs below are as they were; moves, each place read from the list the earlier moves
/// left; insertions from the lowest run up, at their places in `new`; then changes, in `new`.
/// Rows side by side make one run, and moved rows make one run when they were side by side in
/// both lists, in the same order. The diffs need not be the fewest.
///
/// They are counted before they are built, so that a long edit is refused without reckoning a
/// position: reckoning the positions of the moves costs at most `diffs_most` squared whatever the
/// lengths, beside work that grows with the rows the edit names. The identifiers of `new` are
/// copied into the diffs or the reset, once each.
///
/// # Panics
///
/// When a row in `edit.moved` already lies where it is going, since a move to the place it is in
/// is not a diff, and when `new` is longer than the largest row number. An edit made by
/// [`compare`](crate::views::compare::compare) from lists within that length never does.
#[must_use]
pub fn script<K>(edit: Edit<K>, new: &[Id<K>], diffs_most: usize) -> Script<K> {
    if diffs_in(&edit) > diffs_most {
        return Script::Reset(
            Reset::new(new.to_vec())
                .expect("a list holds at most the largest row's number of rows"),
        );
    }
    let Edit {
        removed,
        moved,
        inserted,
        changed,
    } = edit;
    let mut diffs = Vec::new();
    for run in removed.chunk_by(|last, next| follows(*last, *next)).rev() {
        diffs.push(ListDiff::Removed(
            Removed::new(row(*head(run)), count(run.len())).expect("a run lies inside the list"),
        ));
    }
    let stays = new.len().saturating_sub(inserted.len());
    diffs.extend(moves(&removed, &moved, &inserted, stays));
    for run in inserted.chunk_by(inserted_join) {
        let (at, _) = head(run);
        let ids: Vec<Id<K>> = run.iter().map(|(_, id)| *id).collect();
        diffs.push(ListDiff::Inserted(
            Inserted::new(row(*at), ids.try_into().expect("a run holds an identifier"))
                .expect("a run lies inside the list"),
        ));
    }
    for run in changed.chunk_by(|last, next| follows(*last, *next)) {
        diffs.push(ListDiff::Changed(
            Changed::new(row(*head(run)), count(run.len())).expect("a run lies inside the list"),
        ));
    }
    Script::Diffs(diffs)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use zganda_domain::diff::apply;

    use super::*;
    use crate::views::compare::{Stale, compare};

    fn ids(raws: &[u64]) -> Vec<Id<()>> {
        raws.iter()
            .map(|raw| Id::from_raw(*raw).expect("a test identifier is not zero"))
            .collect()
    }

    /// The diffs from `old` to `new`, after checking that they give `new`.
    fn diffs_between(before: &[u64], after: &[u64]) -> Vec<ListDiff<()>> {
        let (old, new) = (ids(before), ids(after));
        let edit = compare(&old, &new, Stale::Named(&BTreeSet::new()));
        let Script::Diffs(diffs) = script(edit, &new, 256) else {
            panic!("a short edit is not a reset");
        };
        let mut list = old;
        for diff in &diffs {
            apply(&mut list, diff).expect("each diff fits the list before it");
        }
        assert_eq!(list, new, "the diffs give the new list");
        diffs
    }

    fn moved(from: u32, run: u32, to: u32) -> ListDiff<()> {
        ListDiff::Moved(
            Moved::new(
                Row::new(from).unwrap(),
                RowCount::new(run).unwrap(),
                Row::new(to).unwrap(),
            )
            .unwrap(),
        )
    }

    fn removed(at: u32, run: u32) -> ListDiff<()> {
        ListDiff::Removed(Removed::new(Row::new(at).unwrap(), RowCount::new(run).unwrap()).unwrap())
    }

    fn changed(at: u32, run: u32) -> ListDiff<()> {
        ListDiff::Changed(Changed::new(Row::new(at).unwrap(), RowCount::new(run).unwrap()).unwrap())
    }

    fn inserted(at: u32, raws: &[u64]) -> ListDiff<()> {
        ListDiff::Inserted(
            Inserted::new(Row::new(at).unwrap(), ids(raws).try_into().unwrap()).unwrap(),
        )
    }

    #[test]
    fn a_run_removed_is_one_diff() {
        let diffs = diffs_between(&[1, 2, 3, 4, 5, 6], &[1, 4, 5, 6]);
        assert_eq!(diffs.len(), 1, "rows 1 and 2 leave together");
    }

    #[test]
    fn runs_inserted_at_the_head_the_middle_and_the_tail() {
        assert_eq!(diffs_between(&[1, 2], &[7, 8, 1, 2]).len(), 1, "head");
        assert_eq!(diffs_between(&[1, 2], &[1, 7, 8, 2]).len(), 1, "middle");
        assert_eq!(diffs_between(&[1, 2], &[1, 2, 7, 8]).len(), 1, "tail");
    }

    #[test]
    fn one_row_moved_up_or_down() {
        assert_eq!(
            diffs_between(&[1, 2, 3, 4], &[1, 4, 2, 3]),
            vec![moved(3, 1, 1)],
            "the last row moves up"
        );
        assert_eq!(
            diffs_between(&[1, 2, 3, 4], &[2, 3, 4, 1]),
            vec![moved(0, 1, 3)],
            "the first row moves down"
        );
    }

    #[test]
    fn two_moves_that_cross() {
        assert_eq!(
            diffs_between(&[1, 2, 3, 4, 5, 6], &[4, 2, 3, 1, 5, 6]),
            vec![moved(3, 1, 0), moved(1, 1, 3)],
            "the fourth row goes to the head, then the first goes to the fourth place"
        );
        drop(diffs_between(
            &[1, 2, 3, 4, 5, 6, 7],
            &[3, 1, 2, 7, 5, 6, 4],
        ));
    }

    #[test]
    fn a_changed_run() {
        let old = ids(&[1, 2, 3, 4]);
        let stale = BTreeSet::from([old[1], old[2]]);
        let edit = compare(&old, &old, Stale::Named(&stale));
        let Script::Diffs(diffs) = script(edit, &old, 256) else {
            panic!("not a reset");
        };
        assert_eq!(diffs, vec![changed(1, 2)], "rows 1 and 2 change together");
    }

    #[test]
    fn all_four_at_once() {
        let old = ids(&[1, 2, 3, 4, 5, 6, 7, 8]);
        let new = ids(&[8, 9, 2, 3, 10, 11, 1, 5, 7]);
        let stale = BTreeSet::from([old[1]]);
        let edit = compare(&old, &new, Stale::Named(&stale));
        let Script::Diffs(diffs) = script(edit, &new, 256) else {
            panic!("not a reset");
        };
        assert_eq!(
            diffs,
            vec![
                removed(5, 1),
                removed(3, 1),
                moved(5, 1, 0),
                moved(1, 1, 3),
                inserted(1, &[9]),
                inserted(4, &[10, 11]),
                changed(2, 1),
            ],
            "removals from the highest, moves, insertions from the lowest, then the change"
        );
        let mut list = old;
        for diff in &diffs {
            apply(&mut list, diff).unwrap();
        }
        assert_eq!(list, new);
    }

    #[test]
    fn a_block_of_a_thousand_neighbours_that_moves_is_one_diff() {
        let old: Vec<u64> = (1..=3000).collect();
        let new: Vec<u64> = (1..=1000).chain(2001..=3000).chain(1001..=2000).collect();
        assert_eq!(diffs_between(&old, &new).len(), 1, "one move, not a reset");
    }

    #[test]
    fn more_diffs_than_the_bound_is_one_reset() {
        let old = ids(&(1..=1000).collect::<Vec<_>>());
        let new = ids(&(1..=1000).rev().collect::<Vec<_>>());
        let edit = compare(&old, &new, Stale::Every);
        let Script::Reset(reset) = script(edit, &new, 256) else {
            panic!("a reversal is a reset");
        };
        assert_eq!(reset.ids(), new.as_slice(), "the reset holds the new list");
    }

    #[test]
    fn an_empty_edit_sends_nothing() {
        let list = ids(&[1, 2, 3]);
        let edit = compare(&list, &list, Stale::Named(&BTreeSet::new()));
        let Script::Diffs(diffs) = script(edit, &list, 256) else {
            panic!("not a reset");
        };
        assert!(diffs.is_empty(), "nothing differs");
        let nothing = compare::<()>(&[], &[], Stale::Every);
        let Script::Diffs(none) = script(nothing, &[], 0) else {
            panic!("not a reset");
        };
        assert!(none.is_empty(), "two empty lists differ in nothing");
    }

    /// `n` scattered single insertions into a list of `2n` rows.
    fn scattered(n: u64) -> (Vec<Id<()>>, Vec<Id<()>>) {
        let old: Vec<u64> = (1..=n.saturating_mul(2)).collect();
        let mut new = Vec::new();
        for pair in old.chunks(2) {
            new.extend_from_slice(pair);
            new.push(1000_u64.saturating_add(pair[0]));
        }
        (ids(&old), ids(&new))
    }

    #[test]
    fn the_count_of_diffs_agrees_with_the_diffs_built_at_the_bound() {
        for (n, reset) in [(256_u64, false), (257, true)] {
            let (old, new) = scattered(n);
            let edit = compare(&old, &new, Stale::Named(&BTreeSet::new()));
            let counted = diffs_in(&edit);
            assert_eq!(
                counted,
                usize::try_from(n).unwrap(),
                "one run per insertion, {n}"
            );
            match script(edit, &new, 256) {
                Script::Diffs(diffs) => {
                    assert!(!reset, "{n} insertions fit");
                    assert_eq!(diffs.len(), counted, "built as counted");
                }
                Script::Reset(_) => assert!(reset, "{n} insertions are a reset"),
            }
        }
    }

    #[test]
    fn scattered_single_moves_are_one_diff_each_and_apply() {
        let spacing = 77_usize;
        let shift = 25_usize;
        for moves in [255_usize, 256, 257] {
            let raw_old: Vec<u64> = (1..=20_000).collect();
            let mut raw_new = raw_old.clone();
            for step in 0..moves {
                let at = step
                    .saturating_mul(spacing)
                    .saturating_add(shift.saturating_mul(2));
                let row = raw_new.remove(at);
                raw_new.insert(at.saturating_sub(shift), row);
            }
            let (old, new) = (ids(&raw_old), ids(&raw_new));
            let edit = compare(&old, &new, Stale::Named(&BTreeSet::new()));
            assert_eq!(diffs_in(&edit), moves, "one diff for each move");
            match script(edit, &new, 256) {
                Script::Diffs(diffs) => {
                    assert!(moves <= 256, "within the bound");
                    let mut list = old;
                    for diff in &diffs {
                        apply(&mut list, diff).unwrap();
                    }
                    assert_eq!(list, new, "{moves} moves apply");
                }
                Script::Reset(_) => assert!(moves > 256, "past the bound"),
            }
        }
    }
}
