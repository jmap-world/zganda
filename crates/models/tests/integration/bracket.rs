// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Each bracket, read with the meaning Qt gives its call, edits a list as the diff does.

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::diff::ListDiff;
    use zganda_domain::id::Id;
    use zganda_models::bracket::{Bracket, bracket};
    use zganda_models::ids::Ids;
    use zganda_testkit::generators::diff::list_and_fitting_diffs;

    fn index(row: i32) -> usize {
        usize::try_from(row).expect("a row Qt is given is not negative")
    }

    /// Edits `list` as Qt understands `b`: `inserted` are the rows an insertion adds and `reset`
    /// the list a reset puts in place. A move places rows `first..=last` before the row
    /// `destination` of the list as it was before the move.
    fn apply_bracket(list: &mut Vec<Id<()>>, b: Bracket, inserted: &[Id<()>], reset: &[Id<()>]) {
        match b {
            Bracket::Insert { first, last } => {
                assert_eq!(
                    (index(first)..=index(last)).count(),
                    inserted.len(),
                    "an insertion brackets as many rows as it inserts",
                );
                drop(list.splice(index(first)..index(first), inserted.iter().copied()));
            }
            Bracket::Remove { first, last } => drop(list.drain(index(first)..=index(last))),
            Bracket::Move {
                first,
                last,
                destination,
            } => {
                let run = index(first)..=index(last);
                let before = index(destination);
                let just_past = index(last).checked_add(1).expect("a short list's row");
                assert!(
                    !run.contains(&before) && before != just_past,
                    "Qt refuses a destination inside the run or just past it",
                );
                let moved: Vec<Id<()>> = list[run.clone()].to_vec();
                let mut after = Vec::with_capacity(list.len());
                for (row, id) in list.iter().enumerate() {
                    if row == before {
                        after.extend_from_slice(&moved);
                    }
                    if !run.contains(&row) {
                        after.push(*id);
                    }
                }
                if before == list.len() {
                    after.extend_from_slice(&moved);
                }
                *list = after;
            }
            Bracket::Change { first, last } => assert!(
                first <= last && index(last) < list.len(),
                "a change names rows of the list",
            ),
            Bracket::Reset => *list = reset.to_vec(),
        }
    }

    proptest! {
        #[test]
        fn qt_meaning_of_each_bracket_equals_apply((start, diffs) in list_and_fitting_diffs()) {
            let mut qt = start.clone();
            let mut ids = Ids::new(start);
            for diff in &diffs {
                let (inserted, reset): (Vec<Id<()>>, Vec<Id<()>>) = match diff {
                    ListDiff::Inserted(insertion) => {
                        (insertion.ids().iter().copied().collect(), Vec::new())
                    }
                    ListDiff::Reset(replacement) => (Vec::new(), replacement.ids().to_vec()),
                    ListDiff::Removed(_) | ListDiff::Moved(_) | ListDiff::Changed(_) => {
                        (Vec::new(), Vec::new())
                    }
                };
                let b = bracket(ids.len(), diff);
                apply_bracket(&mut qt, b, &inserted, &reset);
                ids.apply(diff);
                prop_assert_eq!(ids.as_slice(), qt.as_slice(), "after {:?}, bracketed as {:?}", diff, b);
            }
        }
    }
}
