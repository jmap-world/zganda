// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The tree arrangement, after any sequence of changes, collapses and expansions, equals one
//! computed from scratch, and its diffs rebuild it from the list before.

#[cfg(test)]
mod props {
    use std::collections::{BTreeMap, BTreeSet};

    use nonempty_collections::NEVec;
    use proptest::prelude::*;
    use zganda_domain::diff::{Changed, Inserted, ListDiff, Moved, Removed, Reset, apply};
    use zganda_domain::id::Id;
    use zganda_domain::number::{Row, RowCount};
    use zganda_models::between::diffs_between;
    use zganda_models::eager::EagerDiff;
    use zganda_models::tree::{Arranged, CycleFound, Parented, TreeRow, TreeState};

    /// The most rows of a drawn forest.
    const MOST_ROWS: usize = 40;

    /// The largest identifier drawn: a little more than the most rows, so that some parents are
    /// not listed.
    const LARGEST_ID: u64 = 48;

    /// The most steps drawn after the starting forest.
    const MOST_STEPS: usize = 24;

    /// The flat list: each row's identifier and the parent it names.
    type Flat = Vec<(Id<()>, Option<Id<()>>)>;

    /// What a step did to the flat list.
    enum Taken {
        /// The change it made, and the row whose content it changed, if any.
        Change(EagerDiff<(), Node>, Option<Id<()>>),
        /// The step is not a change to the flat list, or cannot be taken.
        Skipped,
    }

    /// A row of the forest: the parent it names, listed or not.
    struct Node(Option<Id<()>>);

    impl Parented<()> for Node {
        fn parent(&self) -> Option<Id<()>> {
            self.0
        }
    }

    /// One drawn step. Row numbers are scaled into the list when the step is taken, so that a
    /// shrunk case still fits.
    #[derive(Debug, Clone)]
    enum Step {
        Insert {
            at: u32,
            id: Id<()>,
            parent: Option<Id<()>>,
        },
        Remove {
            at: u32,
            count: u32,
        },
        Reparent {
            at: u32,
            parent: Option<Id<()>>,
        },
        Move {
            from: u32,
            to: u32,
        },
        Collapse(u32),
        Expand(u32),
    }

    fn id() -> impl Strategy<Value = Id<()>> {
        (1..=LARGEST_ID).prop_map(|raw| Id::from_raw(raw).expect("a drawn identifier is not zero"))
    }

    fn step() -> impl Strategy<Value = Step> {
        prop_oneof![
            (any::<u32>(), id(), proptest::option::of(id()))
                .prop_map(|(at, id, parent)| Step::Insert { at, id, parent }),
            (any::<u32>(), 1..=3_u32).prop_map(|(at, count)| Step::Remove { at, count }),
            (any::<u32>(), proptest::option::of(id()))
                .prop_map(|(at, parent)| Step::Reparent { at, parent }),
            (any::<u32>(), any::<u32>()).prop_map(|(from, to)| Step::Move { from, to }),
            any::<u32>().prop_map(Step::Collapse),
            any::<u32>().prop_map(Step::Expand),
        ]
    }

    /// A forest of distinct identifiers, each naming a parent among the drawn identifiers or
    /// none, so that absent parents and cycles both occur.
    fn forest() -> impl Strategy<Value = Flat> {
        proptest::collection::vec((id(), proptest::option::of(id())), 0..=MOST_ROWS).prop_map(
            |drawn| {
                let mut seen = BTreeSet::new();
                drawn
                    .into_iter()
                    .filter(|(row, _)| seen.insert(*row))
                    .collect()
            },
        )
    }

    /// `raw` scaled into `0..=most`.
    fn scaled(raw: u32, most: usize) -> usize {
        let wide = usize::try_from(raw).expect("a u32 fits in a usize");
        wide.checked_rem(most.checked_add(1).expect("a short list's length"))
            .expect("one more than a length is not zero")
    }

    fn row(index: usize) -> Row {
        Row::new(u32::try_from(index).expect("a short list's row")).expect("a short list's row")
    }

    fn count(rows: usize) -> RowCount {
        RowCount::new(u32::try_from(rows).expect("a short run")).expect("a run of at least one row")
    }

    /// Whether following parents from `row` comes back to it.
    fn loops(flat: &[(Id<()>, Option<Id<()>>)], row: Id<()>) -> bool {
        let parent_of = |of: Id<()>| {
            flat.iter()
                .find(|(listed, _)| *listed == of)
                .and_then(|(_, parent)| *parent)
        };
        let mut next = parent_of(row);
        for _ in 0..flat.len() {
            match next {
                Some(up) if up == row => return true,
                Some(up) => next = parent_of(up),
                None => return false,
            }
        }
        false
    }

    /// Pushes `row` at `depth` to `out`, then, when it is expanded, the rows under it.
    fn walk(
        row: Id<()>,
        depth: u32,
        below: &dyn Fn(Option<Id<()>>) -> Vec<Id<()>>,
        collapsed: &BTreeSet<Id<()>>,
        out: &mut Vec<TreeRow<()>>,
    ) {
        let children = below(Some(row));
        let expanded = !collapsed.contains(&row);
        out.push(TreeRow {
            id: row,
            depth,
            has_children: !children.is_empty(),
            expanded,
        });
        if expanded {
            let deeper = depth.checked_add(1).expect("a short tree is shallow");
            for child in children {
                walk(child, deeper, below, collapsed, out);
            }
        }
    }

    /// The arrangement computed from scratch: roots are rows whose parent is not listed and rows
    /// on a cycle; each row is followed by the rows under it, depth first, in flat order;
    /// collapsed rows hide the rows under them. Gives the rows and how many lie on a cycle.
    fn arrange_from_scratch(
        flat: &[(Id<()>, Option<Id<()>>)],
        collapsed: &BTreeSet<Id<()>>,
    ) -> (Vec<TreeRow<()>>, usize) {
        let under = |row: Id<()>, parent: Option<Id<()>>| {
            if loops(flat, row) {
                return None;
            }
            parent.filter(|up| flat.iter().any(|(listed, _)| listed == up))
        };
        let below = |of: Option<Id<()>>| -> Vec<Id<()>> {
            flat.iter()
                .filter(|(row, parent)| under(*row, *parent) == of)
                .map(|(row, _)| *row)
                .collect()
        };
        let mut out = Vec::new();
        for root in below(None) {
            walk(root, 0, &below, collapsed, &mut out);
        }
        let looped = flat.iter().filter(|(row, _)| loops(flat, *row)).count();
        (out, looped)
    }

    fn ids(rows: &[TreeRow<()>]) -> Vec<Id<()>> {
        rows.iter().map(|shown| shown.id).collect()
    }

    /// The change to the flat list a step asks for, applied to `flat`, with the row whose
    /// content changed.
    fn flat_change(flat: &mut Flat, step: &Step) -> Taken {
        let len = flat.len();
        let change = |diff, rows, touched| Taken::Change(EagerDiff { diff, rows }, touched);
        match *step {
            Step::Insert {
                at: raw,
                id,
                parent,
            } => {
                if flat.iter().any(|(listed, _)| *listed == id) {
                    return Taken::Skipped;
                }
                let at = scaled(raw, len);
                flat.insert(at, (id, parent));
                let inserted = Inserted::new(row(at), NEVec::new(id)).expect("one row");
                change(ListDiff::Inserted(inserted), vec![(id, Node(parent))], None)
            }
            Step::Remove {
                at: raw,
                count: drawn,
            } => {
                let Some(last) = len.checked_sub(1) else {
                    return Taken::Skipped;
                };
                let at = scaled(raw, last);
                let room = len
                    .checked_sub(at)
                    .expect("a row of the list is before its end");
                let rows = usize::try_from(drawn).expect("a short run").min(room);
                drop(flat.drain(at..at.checked_add(rows).expect("a short run")));
                let removed = Removed::new(row(at), count(rows)).expect("a run");
                change(ListDiff::Removed(removed), Vec::new(), None)
            }
            Step::Reparent { at: raw, parent } => {
                let Some(last) = len.checked_sub(1) else {
                    return Taken::Skipped;
                };
                let at = scaled(raw, last);
                let Some(entry) = flat.get_mut(at) else {
                    return Taken::Skipped;
                };
                entry.1 = parent;
                let id = entry.0;
                let changed = Changed::new(row(at), count(1)).expect("one row");
                change(
                    ListDiff::Changed(changed),
                    vec![(id, Node(parent))],
                    Some(id),
                )
            }
            Step::Move {
                from: raw_from,
                to: raw_to,
            } => {
                let Some(last) = len.checked_sub(1) else {
                    return Taken::Skipped;
                };
                let from = scaled(raw_from, last);
                let to = scaled(raw_to, last);
                if from == to {
                    return Taken::Skipped;
                }
                let moving = flat.remove(from);
                flat.insert(to, moving);
                let moved = Moved::new(row(from), count(1), row(to)).expect("a move");
                change(ListDiff::Moved(moved), Vec::new(), None)
            }
            Step::Collapse(_) | Step::Expand(_) => Taken::Skipped,
        }
    }

    /// The rows of `after` whose identifier was shown in `before` and whose depth, children or
    /// expansion differ there, or whose content changed.
    fn expected_changed(
        before: &[TreeRow<()>],
        after: &[TreeRow<()>],
        touched: Option<Id<()>>,
    ) -> Vec<usize> {
        let was: BTreeMap<Id<()>, TreeRow<()>> =
            before.iter().map(|shown| (shown.id, *shown)).collect();
        after
            .iter()
            .enumerate()
            .filter(|(_, shown)| {
                was.get(&shown.id)
                    .is_some_and(|old| old != *shown || touched == Some(shown.id))
            })
            .map(|(row, _)| row)
            .collect()
    }

    fn replay(before: &[TreeRow<()>], arranged: &Arranged<()>) -> Vec<Id<()>> {
        let mut list = ids(before);
        for diff in &arranged.diffs {
            apply(&mut list, diff).expect("each diff fits the visible list before it");
        }
        list
    }

    proptest! {
        // Each case arranges the whole tree again after every step to compare with, so the fast
        // group runs half the usual cases. The environment's count replaces this one.
        #![proptest_config(ProptestConfig::with_cases(128))]

        #[test]
        fn the_arrangement_after_any_steps_equals_the_reference(
            start in forest(),
            steps in proptest::collection::vec(step(), 0..=MOST_STEPS),
        ) {
            let mut flat = start;
            let mut collapsed: BTreeSet<Id<()>> = BTreeSet::new();
            let mut tree: TreeState<(), Node> = TreeState::new();
            let first = tree.apply(EagerDiff {
                diff: ListDiff::Reset(
                    Reset::new(flat.iter().map(|(row, _)| *row).collect()).expect("a short list"),
                ),
                rows: flat.iter().map(|(row, parent)| (*row, Node(*parent))).collect(),
            });
            let (start_rows, start_looped) = arrange_from_scratch(&flat, &collapsed);
            prop_assert_eq!(replay(&[], &first), ids(&start_rows));
            prop_assert_eq!(tree.rows(), start_rows.as_slice());
            prop_assert_eq!(
                first.cycle,
                (start_looped > 0).then_some(CycleFound { rows: start_looped }),
            );
            for step in &steps {
                let before = tree.rows().to_vec();
                let (arranged, touched, from_flat) = if let Step::Collapse(raw) = *step {
                    let at = scaled(raw, before.len());
                    if let Some(shown) = before.get(at) {
                        let _: bool = collapsed.insert(shown.id);
                    }
                    (tree.collapse(at), None, false)
                } else if let Step::Expand(raw) = *step {
                    let at = scaled(raw, before.len());
                    if let Some(shown) = before.get(at) {
                        let _: bool = collapsed.remove(&shown.id);
                    }
                    (tree.expand(at), None, false)
                } else if let Taken::Change(change, touched) = flat_change(&mut flat, step) {
                    let listed: BTreeSet<Id<()>> = flat.iter().map(|(row, _)| *row).collect();
                    collapsed.retain(|row| listed.contains(row));
                    (tree.apply(change), touched, true)
                } else {
                    continue;
                };
                let (reference, looped) = arrange_from_scratch(&flat, &collapsed);
                prop_assert_eq!(replay(&before, &arranged), ids(&reference), "after {:?}", step);
                prop_assert_eq!(tree.rows(), reference.as_slice(), "after {:?}", step);
                prop_assert_eq!(
                    &arranged.changed,
                    &expected_changed(&before, &reference, touched),
                    "after {:?}",
                    step,
                );
                let cycle = (from_flat && looped > 0).then_some(CycleFound { rows: looped });
                prop_assert_eq!(arranged.cycle, cycle, "after {:?}", step);
                for (at, shown) in reference.iter().enumerate() {
                    let parent = flat
                        .iter()
                        .find(|(row, _)| *row == shown.id)
                        .and_then(|(_, parent)| *parent);
                    prop_assert_eq!(
                        tree.content(at).map(Parented::parent),
                        Some(parent),
                        "the content of row {}",
                        at,
                    );
                }
            }
        }

        #[test]
        fn diffs_between_applied_to_old_gives_new(
            old_drawn in proptest::collection::vec((id(), any::<u32>()), 0..=MOST_ROWS),
            new_drawn in proptest::collection::vec((id(), any::<u32>()), 0..=MOST_ROWS),
        ) {
            /// The distinct identifiers of `drawn`, in the order of the numbers drawn with them.
            fn distinct(mut drawn: Vec<(Id<()>, u32)>) -> Vec<Id<()>> {
                let mut seen = BTreeSet::new();
                drawn.retain(|(row, _)| seen.insert(*row));
                drawn.sort_by_key(|(_, key)| *key);
                drawn.into_iter().map(|(row, _)| row).collect()
            }
            let old = distinct(old_drawn);
            let new = distinct(new_drawn);
            let mut list = old.clone();
            for diff in diffs_between(&old, &new) {
                prop_assert!(apply(&mut list, &diff).is_ok(), "{:?} fits {:?}", diff, list);
            }
            prop_assert_eq!(list, new);
        }
    }
}
