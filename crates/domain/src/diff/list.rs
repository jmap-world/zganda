// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Diffs of a list of rows.
//!
//! Each variant of [`ListDiff`] holds a struct of its own, since the fields of an `enum`'s variant
//! are always public: the struct's constructor is the one way to build the variant, so a run of
//! no rows, a run past the largest row and a move that moves nothing cannot be represented.

use core::fmt;

use nonempty_collections::NEVec;

use super::DiffError;
use crate::id::Id;
use crate::number::{ROW_MAX, Row, RowCount};
use crate::problems::Problems;

/// How a list of identifiers of a `K` changes.
///
/// The traits are written by hand, as [`Id`]'s are, so that none of them asks anything of `K`.
pub enum ListDiff<K> {
    /// Identifiers are inserted at a row.
    Inserted(Inserted<K>),
    /// A run of rows is removed.
    Removed(Removed),
    /// A run of rows moves to another row.
    Moved(Moved),
    /// The entities of a run of rows changed; the rows stay where they are.
    Changed(Changed),
    /// The whole list is replaced.
    Reset(Reset<K>),
}

/// Identifiers inserted at a row, ending at or before [`ROW_MAX`].
pub struct Inserted<K> {
    at: Row,
    ids: NEVec<Id<K>>,
}

/// A run of rows removed, ending at or before [`ROW_MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Removed {
    at: Row,
    count: RowCount,
}

/// A run of rows moved to another row. Both the run and its place afterwards end at or before
/// [`ROW_MAX`], and the run starts at a row other than its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Moved {
    from: Row,
    count: RowCount,
    to: Row,
}

/// A run of rows whose entities changed, ending at or before [`ROW_MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Changed {
    at: Row,
    count: RowCount,
}

/// The whole list, of at most [`ROW_MAX`] identifiers, that replaces the old one.
pub struct Reset<K> {
    ids: Vec<Id<K>>,
}

/// Whether a run of `count` rows from `at` ends at or before [`ROW_MAX`].
fn run_fits(at: Row, count: RowCount) -> bool {
    count.row_after(at).is_some()
}

/// Whether `len` identifiers are at most [`ROW_MAX`].
fn at_most_row_max(len: usize) -> bool {
    u32::try_from(len).is_ok_and(|narrow| narrow <= ROW_MAX)
}

impl<K> Inserted<K> {
    /// The identifiers `ids` inserted so that the first is at row `at`.
    ///
    /// # Errors
    ///
    /// [`DiffError::PastRowMax`] when the inserted identifiers would end past [`ROW_MAX`], which
    /// is the case whenever there are more than [`ROW_MAX`] of them.
    pub fn new(at: Row, ids: NEVec<Id<K>>) -> Result<Self, Problems<DiffError>> {
        let fits = u32::try_from(ids.len().get())
            .ok()
            .and_then(|len| RowCount::new(len).ok())
            .is_some_and(|count| run_fits(at, count));
        if !fits {
            return Err(Problems::from(DiffError::PastRowMax));
        }
        Ok(Self { at, ids })
    }

    /// The row the first inserted identifier has.
    #[must_use]
    pub const fn at(&self) -> Row {
        self.at
    }

    /// The identifiers inserted, in their order in the list.
    #[must_use]
    pub const fn ids(&self) -> &NEVec<Id<K>> {
        &self.ids
    }
}

impl Removed {
    /// The run of `count` rows from row `at`, removed.
    ///
    /// # Errors
    ///
    /// [`DiffError::PastRowMax`] when the run ends past [`ROW_MAX`].
    pub fn new(at: Row, count: RowCount) -> Result<Self, Problems<DiffError>> {
        if !run_fits(at, count) {
            return Err(Problems::from(DiffError::PastRowMax));
        }
        Ok(Self { at, count })
    }

    /// The first row removed.
    #[must_use]
    pub const fn at(self) -> Row {
        self.at
    }

    /// How many rows are removed.
    #[must_use]
    pub const fn count(self) -> RowCount {
        self.count
    }
}

impl Moved {
    /// The run of `count` rows from row `from`, moved so that its first row is at row `to`
    /// afterwards.
    ///
    /// The target is a row of the list after the move, not before it: moving rows 0 and 1 of five
    /// to row 3 leaves them last.
    ///
    /// # Errors
    ///
    /// [`DiffError::MovesNothing`] when `from` is `to`, and [`DiffError::PastRowMax`] when the
    /// run, before or after the move, ends past [`ROW_MAX`]. Both are reported when both hold.
    pub fn new(from: Row, count: RowCount, to: Row) -> Result<Self, Problems<DiffError>> {
        let mut errors = Vec::new();
        if from == to {
            errors.push(DiffError::MovesNothing);
        }
        if !run_fits(from, count) || !run_fits(to, count) {
            errors.push(DiffError::PastRowMax);
        }
        Problems::from_vec(errors).map_or(Ok(Self { from, count, to }), Err)
    }

    /// The first row of the run before the move.
    #[must_use]
    pub const fn from(self) -> Row {
        self.from
    }

    /// How many rows move.
    #[must_use]
    pub const fn count(self) -> RowCount {
        self.count
    }

    /// The row the first moved row has after the move.
    #[must_use]
    pub const fn to(self) -> Row {
        self.to
    }
}

impl Changed {
    /// The run of `count` rows from row `at`, whose entities changed.
    ///
    /// # Errors
    ///
    /// [`DiffError::PastRowMax`] when the run ends past [`ROW_MAX`].
    pub fn new(at: Row, count: RowCount) -> Result<Self, Problems<DiffError>> {
        if !run_fits(at, count) {
            return Err(Problems::from(DiffError::PastRowMax));
        }
        Ok(Self { at, count })
    }

    /// The first row that changed.
    #[must_use]
    pub const fn at(self) -> Row {
        self.at
    }

    /// How many rows changed.
    #[must_use]
    pub const fn count(self) -> RowCount {
        self.count
    }
}

impl<K> Reset<K> {
    /// The list `ids`, which may be empty, replacing the old one.
    ///
    /// # Errors
    ///
    /// [`DiffError::PastRowMax`] when there are more than [`ROW_MAX`] identifiers.
    pub fn new(ids: Vec<Id<K>>) -> Result<Self, Problems<DiffError>> {
        if !at_most_row_max(ids.len()) {
            return Err(Problems::from(DiffError::PastRowMax));
        }
        Ok(Self { ids })
    }

    /// The identifiers of the new list, in order.
    #[must_use]
    pub fn ids(&self) -> &[Id<K>] {
        &self.ids
    }
}

impl<K> Clone for ListDiff<K> {
    fn clone(&self) -> Self {
        match self {
            Self::Inserted(inserted) => Self::Inserted(inserted.clone()),
            Self::Removed(removed) => Self::Removed(*removed),
            Self::Moved(moved) => Self::Moved(*moved),
            Self::Changed(changed) => Self::Changed(*changed),
            Self::Reset(reset) => Self::Reset(reset.clone()),
        }
    }
}

impl<K> PartialEq for ListDiff<K> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Inserted(left), Self::Inserted(right)) => left == right,
            (Self::Removed(left), Self::Removed(right)) => left == right,
            (Self::Moved(left), Self::Moved(right)) => left == right,
            (Self::Changed(left), Self::Changed(right)) => left == right,
            (Self::Reset(left), Self::Reset(right)) => left == right,
            (
                Self::Inserted(_)
                | Self::Removed(_)
                | Self::Moved(_)
                | Self::Changed(_)
                | Self::Reset(_),
                _,
            ) => false,
        }
    }
}

impl<K> Eq for ListDiff<K> {}

impl<K> fmt::Debug for ListDiff<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inserted(inserted) => f.debug_tuple("Inserted").field(inserted).finish(),
            Self::Removed(removed) => f.debug_tuple("Removed").field(removed).finish(),
            Self::Moved(moved) => f.debug_tuple("Moved").field(moved).finish(),
            Self::Changed(changed) => f.debug_tuple("Changed").field(changed).finish(),
            Self::Reset(reset) => f.debug_tuple("Reset").field(reset).finish(),
        }
    }
}

impl<K> Clone for Inserted<K> {
    fn clone(&self) -> Self {
        Self {
            at: self.at,
            ids: self.ids.clone(),
        }
    }
}

impl<K> PartialEq for Inserted<K> {
    fn eq(&self, other: &Self) -> bool {
        self.at == other.at && self.ids == other.ids
    }
}

impl<K> Eq for Inserted<K> {}

impl<K> fmt::Debug for Inserted<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Inserted")
            .field("at", &self.at)
            .field("ids", &self.ids)
            .finish()
    }
}

impl<K> Clone for Reset<K> {
    fn clone(&self) -> Self {
        Self {
            ids: self.ids.clone(),
        }
    }
}

impl<K> PartialEq for Reset<K> {
    fn eq(&self, other: &Self) -> bool {
        self.ids == other.ids
    }
}

impl<K> Eq for Reset<K> {}

impl<K> fmt::Debug for Reset<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reset").field("ids", &self.ids).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::NumberError;

    fn row(number: u32) -> Row {
        Row::new(number).expect("a test row is at most the largest")
    }

    fn count(number: u32) -> RowCount {
        RowCount::new(number).expect("a test count is from one to the most")
    }

    #[test]
    fn a_move_to_its_own_row_cannot_be_built() {
        assert_eq!(
            Moved::new(row(2), count(1), row(2)),
            Err(Problems::from(DiffError::MovesNothing)),
            "a move to the row it starts from moves nothing",
        );
        assert_eq!(
            Moved::new(row(ROW_MAX), count(2), row(ROW_MAX))
                .map_err(|problems| problems.iter().copied().collect::<Vec<_>>()),
            Err(vec![DiffError::MovesNothing, DiffError::PastRowMax]),
            "both faults are reported",
        );
    }

    #[test]
    fn a_zero_count_cannot_be_built() {
        assert_eq!(
            RowCount::new(0),
            Err(Problems::from(NumberError::Zero)),
            "a run of no rows has no count, so no diff of no rows can be built",
        );
    }

    #[test]
    fn a_run_past_row_max_cannot_be_built() {
        assert!(
            Removed::new(row(ROW_MAX - 1), count(1)).is_ok(),
            "a run whose exclusive end is ROW_MAX is built",
        );
        assert_eq!(
            Removed::new(row(ROW_MAX), count(1)),
            Err(Problems::from(DiffError::PastRowMax)),
            "a removal that ends past the largest row",
        );
        assert_eq!(
            Changed::new(row(ROW_MAX), count(1)),
            Err(Problems::from(DiffError::PastRowMax)),
            "a change that ends past the largest row",
        );
        assert_eq!(
            Moved::new(row(0), count(2), row(ROW_MAX - 1)),
            Err(Problems::from(DiffError::PastRowMax)),
            "a move whose target run ends past the largest row",
        );
        assert_eq!(
            Moved::new(row(ROW_MAX - 1), count(2), row(0)),
            Err(Problems::from(DiffError::PastRowMax)),
            "a move whose source run ends past the largest row",
        );
        let id: Id<()> = Id::from_raw(1).expect("a test identifier is not zero");
        assert_eq!(
            Inserted::new(row(ROW_MAX), NEVec::new(id)),
            Err(Problems::from(DiffError::PastRowMax)),
            "an insertion that ends past the largest row",
        );
        assert_eq!(
            Inserted::new(row(ROW_MAX - 1), NEVec::new(id)).map(|inserted| inserted.at()),
            Ok(row(ROW_MAX - 1)),
            "an insertion whose exclusive end is ROW_MAX",
        );
    }

    #[test]
    fn a_diff_gives_back_what_it_was_built_from() {
        let moved = Moved::new(row(0), count(2), row(3)).expect("a move of two rows forward");
        assert_eq!(
            (moved.from(), moved.count(), moved.to()),
            (row(0), count(2), row(3)),
            "a move keeps its parts",
        );
        let ids: Vec<Id<()>> = vec![Id::from_raw(4).expect("a test identifier is not zero")];
        let reset = Reset::new(ids.clone()).expect("one identifier is a list");
        assert_eq!(reset.ids(), ids.as_slice(), "a reset keeps its list");
        assert_eq!(
            ListDiff::Reset(reset.clone()),
            ListDiff::Reset(reset),
            "a diff equals its copy",
        );
    }

    fn one(raw: u64) -> NEVec<Id<()>> {
        NEVec::new(Id::from_raw(raw).expect("a test identifier is not zero"))
    }

    fn inserted(at: u32, raw: u64) -> Inserted<()> {
        Inserted::new(row(at), one(raw)).expect("a short insertion is valid")
    }

    fn reset(raw: u64) -> Reset<()> {
        Reset::new(one(raw).into()).expect("one identifier is a list")
    }

    #[test]
    fn an_insertion_equals_another_only_at_the_same_row_with_the_same_identifiers() {
        assert_eq!(
            inserted(1, 7),
            inserted(1, 7),
            "the same row and identifiers"
        );
        assert_ne!(inserted(1, 7), inserted(2, 7), "another row");
        assert_ne!(inserted(1, 7), inserted(1, 8), "other identifiers");
    }

    #[test]
    fn diffs_are_equal_when_their_kind_and_their_fields_are() {
        let removed = |at| ListDiff::<()>::Removed(Removed::new(row(at), count(1)).unwrap());
        let moved = |to| ListDiff::<()>::Moved(Moved::new(row(0), count(1), row(to)).unwrap());
        let changed = |at| ListDiff::<()>::Changed(Changed::new(row(at), count(1)).unwrap());
        let pairs = [
            (
                ListDiff::Inserted(inserted(1, 7)),
                ListDiff::Inserted(inserted(2, 7)),
            ),
            (removed(1), removed(2)),
            (moved(1), moved(2)),
            (changed(1), changed(2)),
            (ListDiff::Reset(reset(7)), ListDiff::Reset(reset(8))),
        ];
        for (diff, other) in pairs {
            assert_eq!(diff, diff.clone(), "{diff:?} equals itself");
            assert_ne!(diff, other, "{diff:?} differs from {other:?}");
        }
        assert_ne!(removed(1), changed(1), "two kinds over the same run differ");
    }

    #[test]
    fn debug_writes_each_kind_with_its_fields() {
        assert_eq!(
            format!("{:?}", ListDiff::Inserted(inserted(1, 7))),
            "Inserted(Inserted { at: Row(1), ids: [Id(7)] })",
            "an insertion",
        );
        assert_eq!(
            format!("{:?}", ListDiff::Reset(reset(7))),
            "Reset(Reset { ids: [Id(7)] })",
            "a reset",
        );
    }
}
