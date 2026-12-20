// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The identifiers of a list's rows, in order.

use core::fmt;

use zganda_domain::diff::{ListDiff, apply};
use zganda_domain::id::Id;

/// The identifiers of a list's rows, in order: row `n` shows the entity `get(n)` names. Eight
/// bytes a row, the only memory of a model that grows with its list.
pub struct Ids<K>(Vec<Id<K>>);

impl<K> Ids<K> {
    /// The list `ids`, in row order.
    #[must_use]
    pub const fn new(ids: Vec<Id<K>>) -> Self {
        Self(ids)
    }

    /// How many rows the list has.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the list has no rows.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The identifier at `row`, or `None` past the list's end.
    #[must_use]
    pub fn get(&self, row: usize) -> Option<Id<K>> {
        self.0.get(row).copied()
    }

    /// The identifiers, in row order.
    #[must_use]
    pub const fn as_slice(&self) -> &[Id<K>] {
        self.0.as_slice()
    }

    /// Edits the list by `diff`.
    ///
    /// # Panics
    ///
    /// When `diff` does not fit the list: the list and its diffs have parted, which is a bug in
    /// whoever sent the diff.
    pub fn apply(&mut self, diff: &ListDiff<K>) {
        apply(&mut self.0, diff).expect("a diff sent to a list fits it");
    }
}

/// Written by hand, as [`Id`]'s traits are, so that it asks nothing of `K`.
impl<K> fmt::Debug for Ids<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Ids").field(&self.0).finish()
    }
}

#[cfg(test)]
mod tests {
    use zganda_domain::diff::{Removed, Reset};
    use zganda_domain::number::{Row, RowCount};

    use super::*;

    fn id(raw: u64) -> Id<()> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    #[test]
    fn a_list_gives_back_its_rows_in_order() {
        let ids = Ids::new(vec![id(4), id(9)]);
        assert_eq!(ids.len(), 2, "two rows");
        assert!(!ids.is_empty(), "a list of two rows is not empty");
        assert_eq!(ids.get(1), Some(id(9)), "row 1 is the second identifier");
        assert_eq!(ids.get(2), None, "no row past the end");
        assert_eq!(ids.as_slice(), &[id(4), id(9)], "the rows in order");
    }

    #[test]
    fn a_diff_edits_the_list() {
        let mut ids = Ids::new(vec![id(1), id(2), id(3)]);
        ids.apply(&ListDiff::Removed(
            Removed::new(
                Row::new(0).expect("row 0"),
                RowCount::new(2).expect("two rows"),
            )
            .expect("a short removal"),
        ));
        assert_eq!(ids.as_slice(), &[id(3)], "the first two rows are gone");
        ids.apply(&ListDiff::Reset(
            Reset::new(Vec::new()).expect("an empty list"),
        ));
        assert!(ids.is_empty(), "a reset to no rows empties the list");
        assert_eq!(
            format!("{ids:?}"),
            "Ids([])",
            "the debug form names the type"
        );
    }

    #[test]
    #[should_panic(expected = "a diff sent to a list fits it")]
    fn a_diff_that_does_not_fit_stops() {
        let mut ids = Ids::new(vec![id(1)]);
        ids.apply(&ListDiff::Removed(
            Removed::new(
                Row::new(1).expect("row 1"),
                RowCount::new(1).expect("one row"),
            )
            .expect("a short removal"),
        ));
    }
}
