// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The law of views, checked against a reference list edited by plain `Vec` operations.

#[cfg(test)]
mod models {
    use core::ops::Range;

    use proptest::prelude::*;
    use zganda_domain::diff::{ListDiff, apply};
    use zganda_domain::id::Id;
    use zganda_testkit::generators::diff::list_and_fitting_diffs;

    /// What a diff does to the reference list.
    enum Step {
        Insert { at: usize, ids: Vec<Id<()>> },
        Remove(Range<usize>),
        Move { run: Range<usize>, to: usize },
        Change(Range<usize>),
        Reset(Vec<Id<()>>),
    }

    fn index(number: u32) -> usize {
        usize::try_from(number).expect("a row fits in a usize")
    }

    fn range(at: u32, count: u32) -> Range<usize> {
        let start = index(at);
        let end = start
            .checked_add(index(count))
            .expect("a run of a short list ends near it");
        start..end
    }

    /// The step a diff asks of the reference, read through the diff's accessors.
    fn step(diff: &ListDiff<()>) -> Step {
        match diff {
            ListDiff::Inserted(inserted) => Step::Insert {
                at: index(inserted.at().get()),
                ids: inserted.ids().iter().copied().collect(),
            },
            ListDiff::Removed(removed) => {
                Step::Remove(range(removed.at().get(), removed.count().get()))
            }
            ListDiff::Moved(moved) => Step::Move {
                run: range(moved.from().get(), moved.count().get()),
                to: index(moved.to().get()),
            },
            ListDiff::Changed(changed) => {
                Step::Change(range(changed.at().get(), changed.count().get()))
            }
            ListDiff::Reset(reset) => Step::Reset(reset.ids().to_vec()),
        }
    }

    /// Edits the reference by `step`, in the plainest `Vec` operations.
    fn edit(reference: &mut Vec<Id<()>>, step: Step) {
        match step {
            Step::Insert { at, ids } => drop(reference.splice(at..at, ids)),
            Step::Remove(run) => drop(reference.drain(run)),
            Step::Move { run, to } => {
                let moved: Vec<Id<()>> = reference.drain(run).collect();
                drop(reference.splice(to..to, moved));
            }
            Step::Change(run) => assert!(run.end <= reference.len(), "a change lies in the list"),
            Step::Reset(ids) => *reference = ids,
        }
    }

    proptest! {
        #[test]
        fn apply_agrees_with_the_reference_after_every_step(
            (start, diffs) in list_and_fitting_diffs(),
        ) {
            let mut list = start.clone();
            let mut reference = start;
            for diff in &diffs {
                prop_assert_eq!(apply(&mut list, diff), Ok(()), "a fitting diff fits: {:?}", diff);
                edit(&mut reference, step(diff));
                prop_assert_eq!(&list, &reference, "after {:?}", diff);
            }
        }
    }
}

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::diff::apply;
    use zganda_testkit::generators::diff::list_and_any_diff;

    proptest! {
        #[test]
        fn a_diff_that_does_not_fit_leaves_the_list_untouched(
            (start, diff) in list_and_any_diff(),
        ) {
            let mut list = start.clone();
            if apply(&mut list, &diff).is_err() {
                prop_assert_eq!(list, start);
            }
        }
    }
}
