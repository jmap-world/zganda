// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The state of a list whose rows all arrive with their content.
//!
//! A small list, such as the mailboxes of an account, is cheaper to hold whole than to ask for
//! row by row: each diff comes with the content of every row it adds or changes, so a lookup
//! never shows a placeholder.

use core::fmt;
use std::collections::BTreeMap;

use zganda_domain::diff::ListDiff;
use zganda_domain::id::Id;
use zganda_domain::view::EAGER_ROWS_MOST;

use crate::bracket::{Bracket, bracket, end, index, length};
use crate::ids::Ids;

/// The most rows an eager list holds.
///
/// Such a view is small by its nature; a list longer than this is a bug in whoever opened it
/// eager, and should be shown lazily. It is the domain's number, so that the store, which ends a
/// view that would pass it, and this list agree.
pub const EAGER_MOST: usize = EAGER_ROWS_MOST;

/// A change to an eager list, with the content of every row it inserts, changes or resets the
/// list to.
pub struct EagerDiff<K, R> {
    /// The change to the list's identifiers.
    pub diff: ListDiff<K>,
    /// The content of each row the diff inserts, changes or resets the list to.
    pub rows: Vec<(Id<K>, R)>,
}

/// Written by hand so that it asks nothing of `K` or `R` and never shows a row's content, which
/// may be private.
impl<K, R> fmt::Debug for EagerDiff<K, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EagerDiff")
            .field("diff", &self.diff)
            .field("rows", &self.rows.len())
            .finish()
    }
}

/// The state of a list shown eagerly: its identifiers and the content of every row.
pub struct EagerList<K, R> {
    ids: Ids<K>,
    rows: BTreeMap<Id<K>, R>,
}

impl<K, R> EagerList<K, R> {
    /// An empty list.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ids: Ids::new(Vec::new()),
            rows: BTreeMap::new(),
        }
    }

    /// How many rows the list has.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.ids.len()
    }

    /// Whether the list has no rows.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// The identifiers, in row order.
    #[must_use]
    pub const fn ids(&self) -> &[Id<K>] {
        self.ids.as_slice()
    }

    /// The identifier and content at `row`, or `None` past the list's end.
    ///
    /// # Panics
    ///
    /// When the row has no content, which [`apply`](Self::apply) never allows.
    #[must_use]
    pub fn row(&self, row: usize) -> Option<(Id<K>, &R)> {
        self.ids.get(row).map(|id| {
            let content = self
                .rows
                .get(&id)
                .expect("an eager list holds content for every row");
            (id, content)
        })
    }

    /// The content of the row `id` names, or `None` when it is not listed.
    #[must_use]
    pub fn get(&self, id: Id<K>) -> Option<&R> {
        self.rows.get(&id)
    }

    /// The Qt call that brackets `diff` applied to this list.
    ///
    /// # Panics
    ///
    /// When `diff` does not fit the list, as [`bracket`] does.
    #[must_use]
    pub fn bracket(&self, diff: &ListDiff<K>) -> Bracket {
        bracket(self.len(), diff)
    }

    /// Edits the list by `change`, holding the content it brings and forgetting the content of
    /// the rows it removes. Content for a row the diff does not insert, change or reset to is not
    /// kept.
    ///
    /// # Panics
    ///
    /// When the diff does not fit the list, when a row it inserts, changes or resets to has no
    /// content in `change`, or when the list ends longer than [`EAGER_MOST`]: each is a bug in
    /// whoever sent the change.
    pub fn apply(&mut self, change: EagerDiff<K, R>) {
        let EagerDiff { diff, rows } = change;
        let mut brought: BTreeMap<Id<K>, R> = rows.into_iter().collect();
        let needed: Vec<Id<K>> = match &diff {
            ListDiff::Inserted(inserted) => inserted.ids().iter().copied().collect(),
            ListDiff::Changed(changed) => {
                let start = index(changed.at());
                let after = end(start, length(changed.count()));
                self.ids
                    .as_slice()
                    .get(start..after)
                    .unwrap_or_default()
                    .to_vec()
            }
            ListDiff::Removed(removed) => {
                let start = index(removed.at());
                let after = end(start, length(removed.count()));
                for id in self.ids.as_slice().get(start..after).unwrap_or_default() {
                    drop(self.rows.remove(id));
                }
                Vec::new()
            }
            ListDiff::Reset(reset) => {
                self.rows.clear();
                reset.ids().to_vec()
            }
            ListDiff::Moved(_) => Vec::new(),
        };
        // A run that does not fit was skipped above; this call stops the program for it.
        self.ids.apply(&diff);
        assert!(
            self.len() <= EAGER_MOST,
            "an eager list of {} rows passes EAGER_MOST",
            self.len(),
        );
        for id in needed {
            let content = brought
                .remove(&id)
                .expect("a change brings content for every row it inserts, changes or resets to");
            drop(self.rows.insert(id, content));
        }
    }
}

impl<K, R> Default for EagerList<K, R> {
    fn default() -> Self {
        Self::new()
    }
}

/// Written by hand so that it asks nothing of `K` or `R` and never shows a row's content, which
/// may be private: it gives only the count.
impl<K, R> fmt::Debug for EagerList<K, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EagerList")
            .field("rows", &self.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use nonempty_collections::NEVec;
    use zganda_domain::diff::{Changed, Inserted, Removed, Reset};
    use zganda_domain::number::{Row, RowCount};

    use super::*;

    fn id(raw: u64) -> Id<()> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    fn row(number: u32) -> Row {
        Row::new(number).expect("a test row is at most the largest")
    }

    fn reset(raws: core::ops::RangeInclusive<u64>) -> EagerDiff<(), u64> {
        let ids: Vec<Id<()>> = raws.clone().map(id).collect();
        EagerDiff {
            diff: ListDiff::Reset(Reset::new(ids).expect("a test list is short")),
            rows: raws.map(|raw| (id(raw), raw)).collect(),
        }
    }

    #[test]
    fn an_eager_list_holds_content_for_every_row() {
        let mut list: EagerList<(), u64> = EagerList::new();
        list.apply(reset(1..=3));
        list.apply(EagerDiff {
            diff: ListDiff::Inserted(
                Inserted::new(row(1), NEVec::new(id(9))).expect("one identifier"),
            ),
            rows: vec![(id(9), 90)],
        });
        list.apply(EagerDiff {
            diff: ListDiff::Changed(
                Changed::new(row(0), RowCount::new(1).expect("one row")).expect("a short change"),
            ),
            rows: vec![(id(1), 10)],
        });
        list.apply(EagerDiff {
            diff: ListDiff::Removed(
                Removed::new(row(2), RowCount::new(1).expect("one row")).expect("a short removal"),
            ),
            rows: Vec::new(),
        });
        assert_eq!(list.ids(), &[id(1), id(9), id(3)], "the rows in order");
        assert_eq!(
            list.row(0),
            Some((id(1), &10)),
            "the changed row's new content"
        );
        assert_eq!(list.row(1), Some((id(9), &90)), "the inserted row");
        assert_eq!(list.row(3), None, "no row past the end");
        assert_eq!(list.get(id(2)), None, "the removed row's content is gone");
        assert_eq!(list.get(id(3)), Some(&3), "content by identifier");
        assert_eq!(
            format!("{list:?}"),
            "EagerList { rows: 3 }",
            "the debug form gives the count and no content",
        );
    }

    #[test]
    fn the_models_eager_bound_is_the_domains() {
        assert_eq!(
            EAGER_MOST, EAGER_ROWS_MOST,
            "the store and the model hold an eager list to one number"
        );
    }

    #[test]
    fn is_empty_agrees_with_the_length() {
        let mut list: EagerList<(), u64> = EagerList::new();
        assert!(list.is_empty(), "a new list has no rows");
        list.apply(reset(1..=2));
        assert!(!list.is_empty(), "a list of two rows is not empty");
    }

    #[test]
    fn a_diff_debug_form_counts_the_rows_and_shows_no_content() {
        let change: EagerDiff<(), &str> = EagerDiff {
            diff: ListDiff::Inserted(
                Inserted::new(row(0), NEVec::new(id(1))).expect("one identifier"),
            ),
            rows: vec![(id(1), "private subject")],
        };
        let shown = format!("{change:?}");
        assert!(shown.starts_with("EagerDiff {"), "names the type: {shown}");
        assert!(shown.contains("rows: 1"), "counts the rows: {shown}");
        assert!(!shown.contains("private"), "shows no content: {shown}");
    }

    #[test]
    #[should_panic(expected = "brings content")]
    fn an_eager_insert_without_content_stops() {
        let mut list: EagerList<(), u64> = EagerList::new();
        list.apply(EagerDiff {
            diff: ListDiff::Inserted(
                Inserted::new(row(0), NEVec::new(id(1))).expect("one identifier"),
            ),
            rows: Vec::new(),
        });
    }

    #[test]
    #[should_panic(expected = "EAGER_MOST")]
    fn an_eager_list_past_its_bound_stops() {
        let past = u64::try_from(EAGER_MOST).expect("the bound fits in a u64") + 1;
        let mut list: EagerList<(), u64> = EagerList::new();
        list.apply(reset(1..=past));
    }
}
