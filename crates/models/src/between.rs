// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The diffs that turn one list of identifiers into another.
//!
//! A state that recomputes its whole list, as the tree arrangement does, still has to tell its
//! view what changed as diffs, because a reset destroys every delegate and returns the view to
//! the top. [`diffs_between`] finds those diffs from the list before and the list after.

use std::collections::{BTreeMap, BTreeSet};

use nonempty_collections::NEVec;
use zganda_domain::diff::{Inserted, ListDiff, Moved, Removed};
use zganda_domain::id::Id;
use zganda_domain::number::{Row, RowCount};

/// The row at `index`.
fn row(index: usize) -> Row {
    u32::try_from(index)
        .ok()
        .and_then(|narrow| Row::new(narrow).ok())
        .expect("a row of a list of at most ROW_MAX identifiers is at most ROW_MAX")
}

/// The count of `rows` rows, which is at least one.
fn count(rows: usize) -> RowCount {
    u32::try_from(rows)
        .ok()
        .and_then(|narrow| RowCount::new(narrow).ok())
        .expect("a run of a list of at most ROW_MAX identifiers holds from one to ROW_MAX rows")
}

/// The index after `index`.
const fn after(index: usize) -> usize {
    index
        .checked_add(1)
        .expect("an index of a list is less than usize::MAX")
}

/// The diffs that turn `old` into `new`, each fitting the list the diffs before it leave.
///
/// The removals come first, from the end of the list so that each leaves the rows before it in
/// place; then the insertions, each run placed after the identifier that precedes it in `new`;
/// then moves of single rows. The rows that move are those outside a longest run of rows already
/// in the order of `new`, so a list whose rows mostly keep their order gives few moves.
///
/// Both lists hold each identifier at most once, as a view's list does; a list that repeats one
/// is a bug in whoever built it.
///
/// The cost is `O(n log n)` to find the removals, insertions and the rows that stay, and `O(n)`
/// for each move, which is what applying the move to a list costs the view in any case.
///
/// # Panics
///
/// When a list is longer than `ROW_MAX`, or repeats an identifier.
#[must_use]
pub fn diffs_between<K>(old: &[Id<K>], new: &[Id<K>]) -> Vec<ListDiff<K>> {
    let kept: BTreeSet<Id<K>> = new.iter().copied().collect();
    let had: BTreeSet<Id<K>> = old.iter().copied().collect();
    let mut diffs = Vec::new();
    removals(old, &kept, &mut diffs);
    let survivors = old.iter().copied().filter(|id| kept.contains(id));
    let mut list = insertions(survivors, new, &had, &mut diffs);
    moves(&mut list, new, &mut diffs);
    diffs
}

/// The removal of the rows `start..end`, of which there is at least one.
fn removed<K>(start: usize, end: usize) -> ListDiff<K> {
    let rows = end.checked_sub(start).expect("a run ends after it starts");
    ListDiff::Removed(Removed::new(row(start), count(rows)).expect("a run of a list fits ROW_MAX"))
}

/// Pushes the removal of each run of `old` whose identifiers `kept` does not hold, the last run
/// first.
fn removals<K>(old: &[Id<K>], kept: &BTreeSet<Id<K>>, diffs: &mut Vec<ListDiff<K>>) {
    // The end, one past its last row, of the run of rows to remove being walked, if any.
    let mut run_end: Option<usize> = None;
    for (index, id) in old.iter().enumerate().rev() {
        match (kept.contains(id), run_end) {
            (true, Some(end)) => {
                diffs.push(removed(after(index), end));
                run_end = None;
            }
            (false, None) => run_end = Some(after(index)),
            (true, None) | (false, Some(_)) => {}
        }
    }
    if let Some(end) = run_end {
        diffs.push(removed(0, end));
    }
}

/// Appends `run` to `list`, when there is one, and pushes its insertion.
fn place<K>(run: Option<Vec<Id<K>>>, list: &mut Vec<Id<K>>, diffs: &mut Vec<ListDiff<K>>) {
    if let Some(ids) = run.and_then(NEVec::try_from_vec) {
        let at = row(list.len());
        list.extend(ids.iter().copied());
        diffs.push(ListDiff::Inserted(
            Inserted::new(at, ids).expect("an insertion into a list fits ROW_MAX"),
        ));
    }
}

/// Pushes the insertion of each run of `new` whose identifiers `had` does not hold, placed after
/// the identifier that precedes the run in `new`, and gives the list that results from
/// `survivors`, the rows left after the removals.
fn insertions<K>(
    survivors: impl Iterator<Item = Id<K>>,
    new: &[Id<K>],
    had: &BTreeSet<Id<K>>,
    diffs: &mut Vec<ListDiff<K>>,
) -> Vec<Id<K>> {
    // Each run of new identifiers, by the surviving identifier before it, or `None` at the start.
    // A run ends at the next survivor, so no two runs share a key.
    let mut runs: BTreeMap<Option<Id<K>>, Vec<Id<K>>> = BTreeMap::new();
    let mut anchor = None;
    for id in new {
        if had.contains(id) {
            anchor = Some(*id);
        } else {
            runs.entry(anchor).or_default().push(*id);
        }
    }
    let mut list = Vec::with_capacity(new.len());
    place(runs.remove(&None), &mut list, diffs);
    for id in survivors {
        list.push(id);
        place(runs.remove(&Some(id)), &mut list, diffs);
    }
    list
}

/// The indices of `values` that form a longest strictly rising run, in order.
fn longest_rising(values: &[usize]) -> Vec<usize> {
    // `tails[n]` is the value and index of the smallest last value of a rising run of `n + 1`.
    let mut tails: Vec<(usize, usize)> = Vec::new();
    let mut before: Vec<Option<usize>> = Vec::with_capacity(values.len());
    for (index, value) in values.iter().copied().enumerate() {
        let length = tails.partition_point(|&(tail, _)| tail < value);
        before.push(
            length
                .checked_sub(1)
                .and_then(|shorter| tails.get(shorter))
                .map(|&(_, previous)| previous),
        );
        if let Some(slot) = tails.get_mut(length) {
            *slot = (value, index);
        } else {
            tails.push((value, index));
        }
    }
    let mut run = Vec::with_capacity(tails.len());
    let mut next = tails.last().map(|&(_, index)| index);
    while let Some(index) = next {
        run.push(index);
        next = before.get(index).copied().flatten();
    }
    run.reverse();
    run
}

/// The row of `id` in `list`.
fn position<K>(list: &[Id<K>], id: Id<K>) -> usize {
    list.iter()
        .position(|listed| *listed == id)
        .expect("the list holds every identifier of the target list")
}

/// Pushes the single-row moves that turn `list` into `new`, which holds the same identifiers.
///
/// Rows outside a longest run already in `new`'s order are placed, in `new`'s order, each just
/// after the row before it in `new`. Rows that are not yet placed keep their place, so once every
/// one is placed each row follows the row before it in `new`, and the list is `new`.
fn moves<K>(list: &mut Vec<Id<K>>, new: &[Id<K>], diffs: &mut Vec<ListDiff<K>>) {
    let target: BTreeMap<Id<K>, usize> = new
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, index))
        .collect();
    let targets: Vec<usize> = list
        .iter()
        .map(|id| {
            *target
                .get(id)
                .expect("after the insertions the list holds the target's identifiers")
        })
        .collect();
    let stay: BTreeSet<Id<K>> = longest_rising(&targets)
        .into_iter()
        .filter_map(|index| list.get(index).copied())
        .collect();
    let mut previous: Option<Id<K>> = None;
    for id in new.iter().copied() {
        if !stay.contains(&id) {
            let from = position(list, id);
            let to = previous.map_or(0, |before| {
                let at = position(list, before);
                if from < at { at } else { after(at) }
            });
            if from != to {
                diffs.push(ListDiff::Moved(
                    Moved::new(row(from), count(1), row(to)).expect("a move within a list"),
                ));
                let moving = list.remove(from);
                list.insert(to, moving);
            }
        }
        previous = Some(id);
    }
}

#[cfg(test)]
mod tests {
    use zganda_domain::diff::apply;

    use super::*;

    fn ids(raws: &[u64]) -> Vec<Id<()>> {
        raws.iter()
            .map(|raw| Id::from_raw(*raw).expect("a test identifier is not zero"))
            .collect()
    }

    #[test]
    fn diffs_between_two_permutations_rebuild_the_second() {
        let old = ids(&[1, 2, 3, 4, 5, 6]);
        let new = ids(&[6, 2, 3, 5, 4, 1]);
        let diffs = diffs_between(&old, &new);
        assert!(
            diffs.iter().all(|diff| matches!(diff, ListDiff::Moved(_))),
            "a permutation needs only moves: {diffs:?}",
        );
        assert_eq!(
            diffs.len(),
            3,
            "2, 3 and one of 4 and 5 keep their order, so three rows move: {diffs:?}",
        );
        let mut list = old;
        for diff in &diffs {
            apply(&mut list, diff).expect("each diff fits the list before it");
        }
        assert_eq!(list, new, "the diffs rebuild the second list");
    }

    #[test]
    fn removals_and_insertions_come_before_moves() {
        let old = ids(&[1, 2, 3, 4]);
        let new = ids(&[9, 4, 1, 8]);
        let diffs = diffs_between(&old, &new);
        let mut list = old;
        for diff in &diffs {
            apply(&mut list, diff).expect("each diff fits the list before it");
        }
        assert_eq!(list, new, "the diffs rebuild the second list");
        assert!(
            matches!(diffs.first(), Some(ListDiff::Removed(_))),
            "2 and 3 leave first, as one run: {diffs:?}",
        );
        assert_eq!(diffs.len(), 4, "one removal, two insertions and one move");
    }

    /// Every ordering of `rest` after `prefix`, pushed to `all`.
    fn orderings(prefix: &mut Vec<u64>, rest: &[u64], all: &mut Vec<Vec<u64>>) {
        if rest.is_empty() {
            all.push(prefix.clone());
        }
        for (at, raw) in rest.iter().enumerate() {
            let mut others = rest.to_vec();
            let _: u64 = others.remove(at);
            prefix.push(*raw);
            orderings(prefix, &others, all);
            let _: Option<u64> = prefix.pop();
        }
    }

    /// The length of a longest strictly rising run of `values`, by the plain quadratic search.
    fn rising_length(values: &[u64]) -> usize {
        let mut ending: Vec<usize> = Vec::with_capacity(values.len());
        for (at, value) in values.iter().enumerate() {
            let longest_before = values
                .iter()
                .zip(&ending)
                .take(at)
                .filter(|(earlier, _)| *earlier < value)
                .map(|(_, length)| *length)
                .max()
                .unwrap_or(0);
            ending.push(after(longest_before));
        }
        ending.into_iter().max().unwrap_or(0)
    }

    #[test]
    fn a_permutation_moves_only_the_rows_outside_a_longest_rising_run() {
        let raws = [1, 2, 3, 4, 5];
        let mut all = Vec::new();
        orderings(&mut Vec::new(), &raws, &mut all);
        let old = ids(&raws);
        for order in &all {
            let diffs = diffs_between(&old, &ids(order));
            assert_eq!(
                diffs.len(),
                raws.len()
                    .checked_sub(rising_length(order))
                    .expect("a run is no longer than its list"),
                "no fewer single-row moves rebuild {order:?}: {diffs:?}",
            );
        }
    }

    #[test]
    fn equal_lists_give_no_diffs() {
        let list = ids(&[3, 1, 2]);
        assert!(diffs_between(&list, &list).is_empty(), "nothing changed");
    }
}
