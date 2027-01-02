// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The mailbox tree as Qt has been told of it, which steps toward the tree one diff at a time.
//!
//! A [`TreeState`] gives the whole new arrangement at once, with the diffs from the old one.
//! Qt must see the rows change one diff at a time, each between its two calls, and reads
//! `rowCount` and `data` in between. So [`ShownTree`] keeps the identifiers Qt has been told
//! of apart from the tree: they follow the diffs one by one, and each row's values are read from
//! the tree by identifier.

use core::fmt;
use std::collections::BTreeMap;

use zganda_domain::diff::ListDiff;
use zganda_domain::entity::Mailbox;
use zganda_domain::id::Id;
use zganda_models::bracket::{Bracket, bracket};
use zganda_models::ids::Ids;
use zganda_models::tree::{Arranged, TreeRow, TreeState};

use crate::model::roles::Value;
use crate::model::row::MailboxRow;
use crate::model::tree_roles::TreeRole;

/// The mailbox tree, and the rows of it Qt has been told of.
pub struct ShownTree {
    /// The tree after every change made so far.
    tree: TreeState<Mailbox, MailboxRow>,
    /// The identifiers Qt has been told of, in row order: the tree's visible rows once every
    /// diff of the last change is replayed.
    shown: Ids<Mailbox>,
    /// Each visible row of the tree, by identifier, as its place in the tree's rows.
    place: BTreeMap<Id<Mailbox>, usize>,
}

impl Default for ShownTree {
    fn default() -> Self {
        Self {
            tree: TreeState::new(),
            shown: Ids::new(Vec::new()),
            place: BTreeMap::new(),
        }
    }
}

impl ShownTree {
    /// How many rows Qt has been told of.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.shown.len()
    }

    /// Whether Qt has been told of no row.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }

    /// Whether Qt has been told of every diff of the last change: the rows shown are the tree's.
    #[must_use]
    pub fn caught_up(&self) -> bool {
        self.shown.len() == self.tree.rows().len()
            && self
                .shown
                .as_slice()
                .iter()
                .zip(self.tree.rows())
                .all(|(shown, row)| *shown == row.id)
    }

    /// Changes the tree by `change`, which gives the diffs from the rows shown, and finds each
    /// visible row's place in the new tree. The rows shown are unchanged until each diff is
    /// stepped through.
    pub fn arrange(
        &mut self,
        change: impl FnOnce(&mut TreeState<Mailbox, MailboxRow>) -> Arranged<Mailbox>,
    ) -> Arranged<Mailbox> {
        let arranged = change(&mut self.tree);
        self.place = self
            .tree
            .rows()
            .iter()
            .enumerate()
            .map(|(at, row)| (row.id, at))
            .collect();
        arranged
    }

    /// The Qt call that brackets `diff` applied to the rows shown.
    ///
    /// # Panics
    ///
    /// When `diff` does not fit the rows shown, as [`bracket`] does.
    #[must_use]
    pub fn bracket(&self, diff: &ListDiff<Mailbox>) -> Bracket {
        bracket(self.shown.len(), diff)
    }

    /// Applies `diff` to the rows shown.
    ///
    /// # Panics
    ///
    /// When `diff` does not fit the rows shown, which the tree's diffs always do.
    pub fn step(&mut self, diff: &ListDiff<Mailbox>) {
        self.shown.apply(diff);
    }

    /// The identifier at the row `row` Qt has been told of. `None` past the end.
    #[must_use]
    pub fn id(&self, row: usize) -> Option<Id<Mailbox>> {
        self.shown.get(row)
    }

    /// The row Qt has been told `id` is at, if it is told of it.
    #[must_use]
    pub fn row_of(&self, id: Id<Mailbox>) -> Option<usize> {
        self.shown.as_slice().iter().position(|shown| *shown == id)
    }

    /// The value of `role` at the row `row` Qt has been told of, where `selected` is the
    /// selected mailbox: from the tree, or the role's empty value for a row a diff not yet
    /// replayed removes. `None` past the end.
    #[must_use]
    pub fn value(
        &self,
        row: usize,
        role: TreeRole,
        selected: Option<Id<Mailbox>>,
    ) -> Option<Value> {
        let id = self.shown.get(row)?;
        Some(role.value(self.at(id), selected == Some(id)))
    }

    /// The tree's row and mailbox of `id`, if the tree shows it.
    fn at(&self, id: Id<Mailbox>) -> Option<(&TreeRow<Mailbox>, &MailboxRow)> {
        let at = *self.place.get(&id)?;
        Some((self.tree.rows().get(at)?, self.tree.content(at)?))
    }

    /// The name of the mailbox `id`, visible or under a collapsed row, if the tree has it and it
    /// could be read.
    #[must_use]
    pub fn name(&self, id: Id<Mailbox>) -> Option<&str> {
        let MailboxRow(read) = self.tree.get(id)?;
        read.as_ref().ok().map(|mailbox| mailbox.name().as_str())
    }

    /// The tree's visible rows.
    #[must_use]
    pub fn rows(&self) -> &[TreeRow<Mailbox>] {
        self.tree.rows()
    }
}

/// Written by hand so that it never shows a mailbox, whose name is private: it gives the counts.
impl fmt::Debug for ShownTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShownTree")
            .field("tree", &self.tree)
            .field("shown", &self.shown.len())
            .field("place", &self.place.len())
            .finish()
    }
}
