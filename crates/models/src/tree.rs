// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Flat rows that name their parent, shown as a tree.
//!
//! A view shows the tree as a list: each row in tree order with its depth, whether it has
//! children and whether they are shown. [`TreeState`] keeps the flat list of an eager view and
//! that visible list, and turns each change to the first into diffs of the second, so that the
//! same replay serves a list and a tree.
//!
//! Rows arrive in any order, a server may name a parent it does not list, and parents may form a
//! cycle. A row whose parent is not listed, and every row on a cycle of parents, is shown at the
//! top level; a cycle is reported for the caller to log. Siblings keep the order of the flat list.

use core::fmt;
use std::collections::{BTreeMap, BTreeSet};

use zganda_domain::diff::ListDiff;
use zganda_domain::entity::Mailbox;
use zganda_domain::id::Id;

use crate::between::diffs_between;
use crate::bracket::{end, index, length};
use crate::eager::{EagerDiff, EagerList};

/// A row that names the row it sits under.
pub trait Parented<K> {
    /// The row this one sits under, or `None` at the top of the tree.
    fn parent(&self) -> Option<Id<K>>;
}

impl Parented<Self> for Mailbox {
    fn parent(&self) -> Option<Id<Self>> {
        Self::parent(self)
    }
}

/// A row of the visible list.
pub struct TreeRow<K> {
    /// The row's identifier.
    pub id: Id<K>,
    /// How many rows it sits under; 0 at the top level.
    pub depth: u32,
    /// Whether any row sits directly under it, shown or not.
    pub has_children: bool,
    /// Whether the rows under it are shown. A new row is expanded.
    pub expanded: bool,
}

/// Written by hand, as [`Id`]'s traits are, so that it asks nothing of `K`.
impl<K> Clone for TreeRow<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K> Copy for TreeRow<K> {}

impl<K> PartialEq for TreeRow<K> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.depth == other.depth
            && self.has_children == other.has_children
            && self.expanded == other.expanded
    }
}

impl<K> Eq for TreeRow<K> {}

impl<K> fmt::Debug for TreeRow<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TreeRow")
            .field("id", &self.id)
            .field("depth", &self.depth)
            .field("has_children", &self.has_children)
            .field("expanded", &self.expanded)
            .finish()
    }
}

/// Rows whose parents form one or more cycles. They cannot be shown as a tree, so they are shown
/// at the top level; the caller logs it, since the store is meant to prevent it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CycleFound {
    /// How many rows lie on a cycle.
    pub rows: usize,
}

/// What one change did to the visible list. A view that drops it parts from the tree.
#[must_use = "the visible list changed, and a view must be told how"]
pub struct Arranged<K> {
    /// The diffs of the visible list, to be replayed in order.
    pub diffs: Vec<ListDiff<K>>,
    /// The rows, in the list after the diffs, whose depth, children, expansion or content
    /// changed, in rising order. A row the diffs insert is not among them.
    pub changed: Vec<usize>,
    /// The rows on a cycle of parents after a change to the flat list, if any.
    pub cycle: Option<CycleFound>,
}

impl<K> Arranged<K> {
    /// A change that changed nothing.
    const fn nothing() -> Self {
        Self {
            diffs: Vec::new(),
            changed: Vec::new(),
            cycle: None,
        }
    }
}

/// Written by hand so that it asks nothing of `K`.
impl<K> fmt::Debug for Arranged<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Arranged")
            .field("diffs", &self.diffs)
            .field("changed", &self.changed)
            .field("cycle", &self.cycle)
            .finish()
    }
}

/// The flat list of an eager view whose rows name their parent, and the visible list that shows
/// it as a tree.
///
/// Each change recomputes the whole arrangement, in `O(n log n)` for `n` flat rows, and finds the
/// diffs between the visible lists before and after it with [`diffs_between`]. The list is an
/// eager one, so `n` is at most [`EAGER_MOST`](crate::eager::EAGER_MOST).
pub struct TreeState<K, R: Parented<K>> {
    flat: EagerList<K, R>,
    /// The rows whose children are hidden. Only listed rows are kept, so the set is bounded by
    /// the list.
    collapsed: BTreeSet<Id<K>>,
    visible: Vec<TreeRow<K>>,
}

impl<K, R: Parented<K>> TreeState<K, R> {
    /// An empty tree.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            flat: EagerList::new(),
            collapsed: BTreeSet::new(),
            visible: Vec::new(),
        }
    }

    /// The visible rows, in tree order.
    #[must_use]
    pub fn rows(&self) -> &[TreeRow<K>] {
        &self.visible
    }

    /// The content of the visible row `row`, or `None` past the end.
    #[must_use]
    pub fn content(&self, row: usize) -> Option<&R> {
        let shown = self.visible.get(row)?;
        self.flat.get(shown.id)
    }

    /// The content of the row `id` names, visible or under a collapsed row, or `None` when the
    /// flat list does not hold it.
    #[must_use]
    pub fn get(&self, id: Id<K>) -> Option<&R> {
        self.flat.get(id)
    }

    /// Edits the flat list by `change` and gives what that did to the visible list. A row whose
    /// content changed may have a new parent, and moves under it.
    ///
    /// # Panics
    ///
    /// When `change` does not fit the flat list, as [`EagerList::apply`] does.
    pub fn apply(&mut self, change: EagerDiff<K, R>) -> Arranged<K> {
        let touched: BTreeSet<Id<K>> = match &change.diff {
            ListDiff::Changed(changed) => {
                let start = index(changed.at());
                let after = end(start, length(changed.count()));
                self.flat
                    .ids()
                    .get(start..after)
                    .unwrap_or_default()
                    .iter()
                    .copied()
                    .collect()
            }
            ListDiff::Reset(reset) => reset.ids().iter().copied().collect(),
            ListDiff::Inserted(_) | ListDiff::Removed(_) | ListDiff::Moved(_) => BTreeSet::new(),
        };
        self.flat.apply(change);
        let flat = &self.flat;
        self.collapsed.retain(|id| flat.get(*id).is_some());
        let (arranged, cycle) = self.rearrange(&touched);
        Arranged {
            cycle: (cycle > 0).then_some(CycleFound { rows: cycle }),
            ..arranged
        }
    }

    /// Hides the rows under the visible row `row`. Nothing changes when `row` is past the end or
    /// already collapsed. No parent changes, so no cycle is reported.
    ///
    /// A row with no children can be collapsed too: it shows as not expanded, and a child that
    /// arrives later stays hidden until the row is expanded, as the user left it.
    pub fn collapse(&mut self, row: usize) -> Arranged<K> {
        match self.visible.get(row) {
            Some(shown) if self.collapsed.insert(shown.id) => self.rearrange(&BTreeSet::new()).0,
            Some(_) | None => Arranged::nothing(),
        }
    }

    /// Shows the rows under the visible row `row`. Nothing changes when `row` is past the end or
    /// already expanded. No parent changes, so no cycle is reported.
    pub fn expand(&mut self, row: usize) -> Arranged<K> {
        match self.visible.get(row) {
            Some(shown) if self.collapsed.remove(&shown.id) => self.rearrange(&BTreeSet::new()).0,
            Some(_) | None => Arranged::nothing(),
        }
    }

    /// Recomputes the visible list and gives the diffs to it, with no cycle, and how many rows
    /// lie on a cycle. `touched` names the rows whose content changed.
    fn rearrange(&mut self, touched: &BTreeSet<Id<K>>) -> (Arranged<K>, usize) {
        let (visible, cycle) = arrange(&self.flat, &self.collapsed);
        let before: Vec<Id<K>> = self.visible.iter().map(|shown| shown.id).collect();
        let now: Vec<Id<K>> = visible.iter().map(|shown| shown.id).collect();
        let diffs = diffs_between(&before, &now);
        let was: BTreeMap<Id<K>, TreeRow<K>> = self
            .visible
            .iter()
            .map(|shown| (shown.id, *shown))
            .collect();
        let changed = visible
            .iter()
            .enumerate()
            .filter(|(_, shown)| {
                was.get(&shown.id)
                    .is_some_and(|old| old != *shown || touched.contains(&shown.id))
            })
            .map(|(row, _)| row)
            .collect();
        self.visible = visible;
        let arranged = Arranged {
            diffs,
            changed,
            cycle: None,
        };
        (arranged, cycle)
    }
}

impl<K, R: Parented<K>> Default for TreeState<K, R> {
    fn default() -> Self {
        Self::new()
    }
}

/// Written by hand so that it asks nothing of `K` or `R` and never shows a row's content, which
/// may be private: it gives only the counts.
impl<K, R: Parented<K>> fmt::Debug for TreeState<K, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TreeState")
            .field("rows", &self.flat.len())
            .field("visible", &self.visible.len())
            .field("collapsed", &self.collapsed.len())
            .finish()
    }
}

/// Whether each row, given the index of its listed parent, lies on a cycle of parents.
///
/// Each row has at most one parent, so following parents from any row either leaves the list or
/// comes back to a row already seen. Each row is walked once: `O(n)`.
fn on_cycle(parents: &[Option<usize>]) -> Vec<bool> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Seen {
        Not,
        OnPath,
        Done,
    }
    let mut seen = vec![Seen::Not; parents.len()];
    let mut cycle = vec![false; parents.len()];
    let mut path = Vec::new();
    for start in 0..parents.len() {
        let mut next = Some(start);
        while let Some(row) = next {
            let state = seen
                .get_mut(row)
                .expect("a parent's index is a row of the list");
            match *state {
                Seen::Not => {
                    *state = Seen::OnPath;
                    path.push(row);
                    next = parents.get(row).copied().flatten();
                }
                Seen::OnPath => {
                    // The walk came back to a row of its own path: the rows from there on form
                    // a cycle.
                    let first = path
                        .iter()
                        .rposition(|walked| *walked == row)
                        .expect("a row on the path is in it");
                    for walked in path.get(first..).unwrap_or_default() {
                        if let Some(flag) = cycle.get_mut(*walked) {
                            *flag = true;
                        }
                    }
                    next = None;
                }
                Seen::Done => next = None,
            }
        }
        for walked in &path {
            if let Some(state) = seen.get_mut(*walked) {
                *state = Seen::Done;
            }
        }
        path.clear();
    }
    cycle
}

/// The visible rows of `flat` with the rows under `collapsed` hidden, and how many rows lie on a
/// cycle of parents. Roots are rows whose parent is not listed and rows on a cycle; each row is
/// followed by the rows under it, depth first, siblings in the order of the flat list.
fn arrange<K, R: Parented<K>>(
    flat: &EagerList<K, R>,
    collapsed: &BTreeSet<Id<K>>,
) -> (Vec<TreeRow<K>>, usize) {
    let ids = flat.ids();
    let place: BTreeMap<Id<K>, usize> =
        ids.iter().enumerate().map(|(row, id)| (*id, row)).collect();
    let parents: Vec<Option<usize>> = ids
        .iter()
        .map(|id| {
            let parent = flat
                .get(*id)
                .expect("an eager list holds content for every row")
                .parent()?;
            place.get(&parent).copied()
        })
        .collect();
    let cycle = on_cycle(&parents);
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];
    let mut roots = Vec::new();
    for (row, parent) in parents.iter().enumerate() {
        let looped = cycle.get(row).copied().unwrap_or_default();
        match parent.and_then(|up| children.get_mut(up)) {
            Some(siblings) if !looped => siblings.push(row),
            Some(_) | None => roots.push(row),
        }
    }
    let mut visible = Vec::with_capacity(ids.len());
    let mut stack: Vec<(usize, u32)> = roots.iter().rev().map(|root| (*root, 0)).collect();
    while let Some((row, depth)) = stack.pop() {
        let id = *ids
            .get(row)
            .expect("a row on the stack is a row of the list");
        let below = children.get(row).map_or(&[][..], Vec::as_slice);
        let expanded = !collapsed.contains(&id);
        visible.push(TreeRow {
            id,
            depth,
            has_children: !below.is_empty(),
            expanded,
        });
        if expanded {
            let deeper = depth
                .checked_add(1)
                .expect("a tree of at most EAGER_MOST rows is less deep than u32::MAX");
            stack.extend(below.iter().rev().map(|child| (*child, deeper)));
        }
    }
    let looped = cycle.iter().filter(|flag| **flag).count();
    (visible, looped)
}

#[cfg(test)]
mod tests {
    use nonempty_collections::NEVec;
    use zganda_domain::diff::{Changed, Inserted, Removed, Reset, apply};
    use zganda_domain::entity::{MailboxParts, Subscription};
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::{Row, RowCount, SortOrder};
    use zganda_domain::text::MailboxName;

    use super::*;

    /// A test row: its parent's number, or none.
    struct Node(Option<u64>);

    impl Parented<()> for Node {
        fn parent(&self) -> Option<Id<()>> {
            self.0.map(id)
        }
    }

    fn id(raw: u64) -> Id<()> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    fn row(number: u32) -> Row {
        Row::new(number).expect("a test row is at most the largest")
    }

    fn one() -> RowCount {
        RowCount::new(1).expect("one row")
    }

    fn reset(rows: &[(u64, Option<u64>)]) -> EagerDiff<(), Node> {
        EagerDiff {
            diff: ListDiff::Reset(
                Reset::new(rows.iter().map(|(raw, _)| id(*raw)).collect())
                    .expect("a test list is short"),
            ),
            rows: rows.iter().map(|(raw, up)| (id(*raw), Node(*up))).collect(),
        }
    }

    fn insert(at: u32, raw: u64, up: Option<u64>) -> EagerDiff<(), Node> {
        EagerDiff {
            diff: ListDiff::Inserted(
                Inserted::new(row(at), NEVec::new(id(raw))).expect("one identifier"),
            ),
            rows: vec![(id(raw), Node(up))],
        }
    }

    /// Each visible row as its identifier's number and its depth.
    fn shown(tree: &TreeState<(), Node>) -> Vec<(u64, u32)> {
        tree.rows()
            .iter()
            .map(|shown| (shown.id.get().get(), shown.depth))
            .collect()
    }

    /// The visible identifiers, rebuilt from `before` by the diffs of each of `steps`.
    fn replayed(before: &[TreeRow<()>], steps: &[&Arranged<()>]) -> Vec<Id<()>> {
        let mut list: Vec<Id<()>> = before.iter().map(|shown| shown.id).collect();
        for step in steps {
            for diff in &step.diffs {
                apply(&mut list, diff).expect("each diff fits the visible list before it");
            }
        }
        list
    }

    fn visible_ids(tree: &TreeState<(), Node>) -> Vec<Id<()>> {
        tree.rows().iter().map(|shown| shown.id).collect()
    }

    #[test]
    fn a_mailbox_names_its_parent() {
        let parent: Id<Mailbox> = Id::from_raw(1).expect("a test identifier is not zero");
        let mailbox = Mailbox::new(MailboxParts {
            id: Id::from_raw(2).expect("a test identifier is not zero"),
            account: Id::from_raw(3).expect("a test identifier is not zero"),
            parent: Some(parent),
            name: MailboxName::typed("Archive").expect("a short name is a mailbox name"),
            role: None,
            sort_order: SortOrder::new(0),
            rights: MailboxRights::all(),
            subscription: Subscription::Subscribed,
        })
        .expect("a mailbox under another");
        assert_eq!(
            Parented::parent(&mailbox),
            Some(parent),
            "the tree places a mailbox under the parent it names",
        );
    }

    #[test]
    fn the_debug_forms_show_the_arrangement() {
        let shown = TreeRow {
            id: id(4),
            depth: 1,
            has_children: false,
            expanded: true,
        };
        assert_eq!(
            format!("{shown:?}"),
            "TreeRow { id: Id(4), depth: 1, has_children: false, expanded: true }",
            "a row's place in the tree",
        );
        assert_eq!(
            format!("{:?}", Arranged::<()>::nothing()),
            "Arranged { diffs: [], changed: [], cycle: None }",
            "what a change did",
        );
    }

    #[test]
    fn a_row_is_found_by_its_identifier_under_a_collapsed_row_too() {
        let mut tree = TreeState::new();
        drop(tree.apply(reset(&[(1, None), (2, Some(1))])));
        drop(tree.collapse(0));
        assert_eq!(shown(&tree), [(1, 0)], "the child is hidden");
        assert_eq!(
            tree.get(id(2)).and_then(|node| node.0),
            Some(1),
            "it is listed"
        );
        assert!(tree.get(id(3)).is_none(), "no such row is listed");
    }

    #[test]
    fn a_child_before_its_parent_nests_when_the_parent_arrives() {
        let mut tree = TreeState::new();
        let first = tree.apply(reset(&[(2, Some(1))]));
        assert_eq!(shown(&tree), [(2, 0)], "the child alone is at the top");
        assert_eq!(first.cycle, None, "no cycle");
        let before = tree.rows().to_vec();
        let arrived = tree.apply(insert(1, 1, None));
        assert_eq!(
            shown(&tree),
            [(1, 0), (2, 1)],
            "the child nests under its parent"
        );
        assert_eq!(
            replayed(&before, &[&arrived]),
            visible_ids(&tree),
            "the diffs agree"
        );
        assert_eq!(arrived.changed, [1], "the child's depth changed");
        assert!(
            tree.rows()
                .first()
                .is_some_and(|parent| parent.has_children)
        );
    }

    #[test]
    fn a_parent_removed_leaves_its_children_at_the_top() {
        let mut tree = TreeState::new();
        drop(tree.apply(reset(&[(1, None), (2, Some(1)), (3, Some(1))])));
        assert_eq!(
            shown(&tree),
            [(1, 0), (2, 1), (3, 1)],
            "two children under one parent"
        );
        let before = tree.rows().to_vec();
        let removed = tree.apply(EagerDiff {
            diff: ListDiff::Removed(Removed::new(row(0), one()).expect("one row")),
            rows: Vec::new(),
        });
        assert_eq!(
            shown(&tree),
            [(2, 0), (3, 0)],
            "the children are at the top"
        );
        assert_eq!(
            replayed(&before, &[&removed]),
            visible_ids(&tree),
            "the diffs agree"
        );
        assert_eq!(removed.changed, [0, 1], "both children's depth changed");
    }

    #[test]
    fn a_two_row_cycle_shows_both_at_the_top_and_is_reported() {
        let mut tree = TreeState::new();
        let arranged = tree.apply(reset(&[(1, Some(2)), (2, Some(1)), (3, Some(1))]));
        assert_eq!(
            shown(&tree),
            [(1, 0), (3, 1), (2, 0)],
            "both rows of the cycle are at the top; a row under one of them nests",
        );
        assert_eq!(
            arranged.cycle,
            Some(CycleFound { rows: 2 }),
            "the cycle is reported"
        );
        let collapsed = tree.collapse(0);
        assert_eq!(collapsed.cycle, None, "collapsing changes no parent");
    }

    #[test]
    fn collapsing_removes_the_descendants_and_expanding_inserts_them() {
        let mut tree = TreeState::new();
        drop(tree.apply(reset(&[(1, None), (2, Some(1)), (3, Some(2)), (4, None)])));
        let before = tree.rows().to_vec();
        let collapsed = tree.collapse(0);
        assert_eq!(
            shown(&tree),
            [(1, 0), (4, 0)],
            "the rows under 1 are hidden"
        );
        assert!(
            matches!(collapsed.diffs.as_slice(), [ListDiff::Removed(removed)]
                if removed.at() == row(1) && removed.count().get() == 2),
            "one removal of the two rows under 1: {collapsed:?}",
        );
        assert_eq!(collapsed.changed, [0], "row 0 is no longer expanded");
        assert!(tree.rows().first().is_some_and(|parent| !parent.expanded));
        assert_eq!(
            tree.collapse(0).diffs,
            [],
            "collapsing twice changes nothing"
        );
        let expanded = tree.expand(0);
        assert!(
            matches!(expanded.diffs.as_slice(), [ListDiff::Inserted(inserted)]
                if inserted.at() == row(1) && inserted.ids().len().get() == 2),
            "one insertion of the two rows under 1: {expanded:?}",
        );
        assert_eq!(expanded.changed, [0], "row 0 is expanded again");
        assert_eq!(tree.rows(), before.as_slice(), "the tree is as it was");
        assert_eq!(
            tree.expand(9).diffs,
            [],
            "a row past the end changes nothing"
        );
    }

    #[test]
    fn a_collapsed_leaf_hides_a_child_that_arrives_later() {
        let mut tree = TreeState::new();
        drop(tree.apply(reset(&[(1, None)])));
        let collapsed = tree.collapse(0);
        assert_eq!(collapsed.changed, [0], "the leaf is no longer expanded");
        drop(tree.apply(insert(1, 2, Some(1))));
        assert_eq!(shown(&tree), [(1, 0)], "the new child stays hidden");
        assert!(
            tree.rows()
                .first()
                .is_some_and(|parent| parent.has_children && !parent.expanded),
            "the row now has a child, not shown",
        );
    }

    #[test]
    fn a_collapsed_row_that_leaves_and_returns_is_expanded() {
        let mut tree = TreeState::new();
        drop(tree.apply(reset(&[(1, None), (2, Some(1))])));
        drop(tree.collapse(0));
        drop(tree.apply(EagerDiff {
            diff: ListDiff::Removed(Removed::new(row(0), one()).expect("one row")),
            rows: Vec::new(),
        }));
        drop(tree.apply(insert(0, 1, None)));
        assert_eq!(shown(&tree), [(1, 0), (2, 1)], "a new row is expanded");
        assert!(tree.rows().first().is_some_and(|parent| parent.expanded));
    }

    #[test]
    fn a_changed_parent_moves_the_row() {
        let mut tree = TreeState::new();
        drop(tree.apply(reset(&[(1, None), (2, None), (3, Some(1)), (4, Some(3))])));
        assert_eq!(shown(&tree), [(1, 0), (3, 1), (4, 2), (2, 0)]);
        let before = tree.rows().to_vec();
        let moved = tree.apply(EagerDiff {
            diff: ListDiff::Changed(Changed::new(row(2), one()).expect("one row")),
            rows: vec![(id(3), Node(Some(2)))],
        });
        assert_eq!(
            shown(&tree),
            [(1, 0), (2, 0), (3, 1), (4, 2)],
            "3 and the row under it move under 2",
        );
        assert_eq!(
            replayed(&before, &[&moved]),
            visible_ids(&tree),
            "the diffs agree"
        );
        assert!(
            moved
                .diffs
                .iter()
                .all(|diff| matches!(diff, ListDiff::Moved(_))),
            "the rows move rather than leave and return: {moved:?}",
        );
        assert_eq!(
            moved.changed,
            [0, 1, 2],
            "1 lost its child, 2 gained one, 3 changed"
        );
        assert_eq!(
            format!("{tree:?}"),
            "TreeState { rows: 4, visible: 4, collapsed: 0 }",
            "the debug form gives counts and no content",
        );
    }
}
