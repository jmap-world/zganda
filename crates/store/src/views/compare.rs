// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The difference between two lists of identifiers, as positions.

use core::fmt;
use std::collections::{BTreeSet, HashMap};

use zganda_domain::id::Id;

use crate::views::edit::Edit;

/// Which staying rows are marked changed.
pub enum Stale<'a, K> {
    /// The rows of these identifiers.
    Named(&'a BTreeSet<Id<K>>),
    /// Every staying row.
    Every,
}

impl<K> Clone for Stale<'_, K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K> Copy for Stale<'_, K> {}

/// Written by hand so that it asks nothing of `K` and shows only how many rows are named.
impl<K> fmt::Debug for Stale<'_, K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Named(named) => f.debug_tuple("Named").field(&named.len()).finish(),
            Self::Every => f.write_str("Every"),
        }
    }
}

impl<K> Stale<'_, K> {
    /// Whether the row of `id` is marked changed.
    fn marks(self, id: Id<K>) -> bool {
        match self {
            Self::Named(named) => named.contains(&id),
            Self::Every => true,
        }
    }
}

/// The places in `numbers`, all different, of one longest increasing subsequence, ascending.
///
/// Patience sorting: each place is laid on the first pile whose top is not below its number, and
/// remembers the top of the pile before. That takes `O(n log n)` time and `O(n)` memory.
#[must_use]
pub fn longest_increasing(numbers: &[usize]) -> Vec<usize> {
    // The place of the lowest number that ends an increasing run of each length.
    let mut tops: Vec<usize> = Vec::new();
    // For each place, the place before it in the run it ends.
    let mut before: Vec<Option<usize>> = Vec::with_capacity(numbers.len());
    for (place, number) in numbers.iter().enumerate() {
        let pile =
            tops.partition_point(|top| numbers.get(*top).is_some_and(|other| other < number));
        before.push(
            pile.checked_sub(1)
                .and_then(|lower| tops.get(lower).copied()),
        );
        match tops.get_mut(pile) {
            Some(top) => *top = place,
            None => tops.push(place),
        }
    }
    let mut run = Vec::with_capacity(tops.len());
    let mut next = tops.last().copied();
    while let Some(place) = next {
        run.push(place);
        next = before.get(place).copied().flatten();
    }
    run.reverse();
    run
}

/// The edit from `old` to `new`, each a list of different identifiers.
///
/// A row in both that lies on a longest increasing subsequence of its old positions, read in the
/// new order, keeps its place; the other rows in both are moved. Time is linear but for the
/// subsequence, and so is memory.
#[must_use]
pub fn compare<K>(old: &[Id<K>], new: &[Id<K>], stale: Stale<'_, K>) -> Edit<K> {
    let mut was: HashMap<Id<K>, usize> = HashMap::with_capacity(old.len());
    for (place, id) in old.iter().enumerate() {
        let _: Option<usize> = was.insert(*id, place);
    }
    let mut stays_old = vec![false; old.len()];
    // The staying rows: position in the old sequence, position in the new.
    let mut stays: Vec<(usize, usize)> = Vec::new();
    let mut inserted = Vec::new();
    for (place, id) in new.iter().enumerate() {
        match was.get(id) {
            Some(&old_place) => {
                stays.push((old_place, place));
                if let Some(seen) = stays_old.get_mut(old_place) {
                    *seen = true;
                }
            }
            None => inserted.push((place, *id)),
        }
    }
    let removed = stays_old
        .iter()
        .enumerate()
        .filter_map(|(place, seen)| (!seen).then_some(place))
        .collect();
    let old_places: Vec<usize> = stays.iter().map(|(old_place, _)| *old_place).collect();
    let mut resting = longest_increasing(&old_places).into_iter().peekable();
    let mut moved = Vec::new();
    for (index, stay) in stays.iter().enumerate() {
        if resting.next_if_eq(&index).is_none() {
            moved.push(*stay);
        }
    }
    let changed = stays
        .iter()
        .filter(|(_, place)| new.get(*place).is_some_and(|id| stale.marks(*id)))
        .map(|(_, place)| *place)
        .collect();
    Edit {
        removed,
        moved,
        inserted,
        changed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_increasing_subsequence_of_literal_lists() {
        assert_eq!(longest_increasing(&[]), Vec::<usize>::new(), "empty");
        assert_eq!(longest_increasing(&[7]), vec![0], "one number");
        assert_eq!(longest_increasing(&[1, 2, 3]), vec![0, 1, 2], "sorted");
        assert_eq!(longest_increasing(&[3, 2, 1]).len(), 1, "descending");
        assert_eq!(
            longest_increasing(&[1, 3, 2, 4, 5]),
            vec![0, 2, 3, 4],
            "four places, not the run of three"
        );
        assert_eq!(longest_increasing(&[5, 1, 2, 0, 3]), vec![1, 2, 4], "a gap");
    }
}

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::diff::{ListDiff, apply};

    use super::*;
    use crate::views::edit::{Script, script};

    const UNIVERSE: u64 = 40;

    /// The old list, the new list and the stale identifiers.
    type Case = (Vec<Id<()>>, Vec<Id<()>>, BTreeSet<Id<()>>);

    fn ids(raws: &[u64]) -> Vec<Id<()>> {
        raws.iter()
            .map(|raw| Id::from_raw(*raw).expect("a test identifier is not zero"))
            .collect()
    }

    /// Two sequences of different identifiers drawn from one small universe, so that they share
    /// some, and a set of identifiers marked stale.
    fn shuffled() -> impl Strategy<Value = Case> {
        let some = || {
            proptest::sample::subsequence((1..=UNIVERSE).collect::<Vec<_>>(), 0..=40).prop_shuffle()
        };
        (some(), some(), some())
            .prop_map(|(old, new, stale)| (ids(&old), ids(&new), ids(&stale).into_iter().collect()))
    }

    /// A list in order, edited by a few moves of blocks of rows, removals and insertions, as a
    /// user's list changes, and a set of identifiers marked stale.
    fn edited() -> impl Strategy<Value = Case> {
        let drawn =
            proptest::collection::vec((0_u8..3, 0_usize..60, 1_usize..6, 0_usize..60), 0..6);
        (
            0_u64..=UNIVERSE,
            drawn,
            proptest::sample::subsequence((1..=UNIVERSE).collect::<Vec<_>>(), 0..=40),
        )
            .prop_map(|(length, steps, stale)| {
                let old: Vec<u64> = (1..=length).collect();
                let mut new = old.clone();
                let mut fresh = 100_u64;
                for (kind, at, rows, to) in steps {
                    let start = at.min(new.len());
                    let end = start.saturating_add(rows).min(new.len());
                    match kind {
                        0 => {
                            let block: Vec<u64> = new.drain(start..end).collect();
                            let place = to.min(new.len());
                            drop(new.splice(place..place, block));
                        }
                        1 => drop(new.drain(start..end)),
                        _ => {
                            for offset in 0..rows {
                                new.insert(start.saturating_add(offset).min(new.len()), fresh);
                                fresh = fresh.saturating_add(1);
                            }
                        }
                    }
                }
                (ids(&old), ids(&new), ids(&stale).into_iter().collect())
            })
    }

    fn cases() -> impl Strategy<Value = Case> {
        prop_oneof![shuffled(), edited()]
    }

    /// The identifiers at the rows each `Changed` of `diffs` covers when it is applied to `list`,
    /// after every diff before it.
    fn changed_ids(mut list: Vec<Id<()>>, diffs: &[ListDiff<()>]) -> Vec<Id<()>> {
        let mut covered = Vec::new();
        for diff in diffs {
            if let ListDiff::Changed(run) = diff {
                let at = usize::try_from(run.at().get()).unwrap();
                let rows = usize::try_from(run.count().get()).unwrap();
                covered.extend_from_slice(&list[at..at.saturating_add(rows)]);
            }
            apply(&mut list, diff).unwrap();
        }
        covered
    }

    proptest! {
        #[test]
        fn the_script_gives_the_new_sequence(
            (old, new, stale) in cases(),
            most in prop_oneof![0_usize..12, Just(usize::MAX)],
        ) {
            let edit = compare(&old, &new, Stale::Named(&stale));
            let mut list = old;
            match script(edit, &new, most) {
                Script::Diffs(diffs) => {
                    for diff in &diffs {
                        prop_assert!(apply(&mut list, diff).is_ok(), "each diff fits");
                    }
                }
                Script::Reset(reset) => list = reset.ids().to_vec(),
            }
            prop_assert_eq!(list, new);
        }

        #[test]
        fn the_changes_name_the_stale_rows_in_both_and_no_others((old, new, stale) in cases()) {
            let edit = compare(&old, &new, Stale::Named(&stale));
            let Script::Diffs(diffs) = script(edit, &new, usize::MAX) else {
                return Err(TestCaseError::fail("not a reset"));
            };
            let mut covered = changed_ids(old.clone(), &diffs);
            covered.sort_unstable();
            let want: Vec<Id<()>> = stale
                .iter()
                .filter(|id| old.contains(id) && new.contains(id))
                .copied()
                .collect();
            prop_assert_eq!(covered, want);
        }

        #[test]
        fn a_row_in_both_is_never_removed_or_inserted((old, new, stale) in cases()) {
            let edit = compare(&old, &new, Stale::Named(&stale));
            for (_, id) in &edit.inserted {
                prop_assert!(!old.contains(id), "an inserted row is new");
            }
            let gone: Vec<usize> = old
                .iter()
                .enumerate()
                .filter(|(_, id)| !new.contains(id))
                .map(|(place, _)| place)
                .collect();
            prop_assert_eq!(edit.removed, gone, "exactly the rows absent from the new list");
        }

        #[test]
        fn the_diffs_are_within_the_bound_or_one_reset((old, new, stale) in cases(), most in 0_usize..12) {
            let edit = compare(&old, &new, Stale::Named(&stale));
            match script(edit, &new, most) {
                Script::Diffs(diffs) => prop_assert!(diffs.len() <= most),
                Script::Reset(reset) => prop_assert_eq!(reset.ids(), new.as_slice()),
            }
        }

        #[test]
        fn stale_rows_are_changed_and_no_others((old, new, stale) in cases()) {
            let named = compare(&old, &new, Stale::Named(&stale));
            let want: Vec<usize> = new
                .iter()
                .enumerate()
                .filter(|(_, id)| old.contains(id) && stale.contains(id))
                .map(|(place, _)| place)
                .collect();
            prop_assert_eq!(named.changed, want);
            let every = compare(&old, &new, Stale::Every);
            let all: Vec<usize> = new
                .iter()
                .enumerate()
                .filter(|(_, id)| old.contains(id))
                .map(|(place, _)| place)
                .collect();
            prop_assert_eq!(every.changed, all);
        }

        #[test]
        fn equal_sequences_send_only_changes((old, _new, stale) in cases()) {
            let edit = compare(&old, &old, Stale::Named(&stale));
            prop_assert!(edit.removed.is_empty() && edit.moved.is_empty() && edit.inserted.is_empty());
            let Script::Diffs(diffs) = script(edit, &old, usize::MAX) else {
                return Err(TestCaseError::fail("not a reset"));
            };
            for diff in diffs {
                prop_assert!(matches!(diff, ListDiff::Changed(_)));
            }
        }

        #[test]
        fn the_subsequence_is_increasing_and_as_long_as_any(numbers in proptest::sample::subsequence((0..30_usize).collect::<Vec<_>>(), 0..=30).prop_shuffle()) {
            let places = longest_increasing(&numbers);
            let picked: Vec<usize> = places.iter().map(|p| numbers[*p]).collect();
            prop_assert!(places.windows(2).all(|w| w[0] < w[1]));
            prop_assert!(picked.windows(2).all(|w| w[0] < w[1]));
            // The length by the quadratic method.
            let mut best = vec![1_usize; numbers.len()];
            for i in 0..numbers.len() {
                for j in 0..i {
                    if numbers[j] < numbers[i] { best[i] = best[i].max(best[j].saturating_add(1)); }
                }
            }
            prop_assert_eq!(places.len(), best.into_iter().max().unwrap_or(0));
        }
    }
}
