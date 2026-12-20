// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The Qt call that brackets each change to a list.
//!
//! A model tells its views of a change by a pair of calls around it, such as `beginInsertRows`
//! and `endInsertRows`, or by `dataChanged` after it. [`bracket`] chooses the pair and its rows
//! from the diff and the length of the list before the diff, without touching Qt, so that the
//! choice is tested here and the shell only makes the calls.

use zganda_domain::diff::ListDiff;
use zganda_domain::number::{ROW_MAX, Row, RowCount};

/// The Qt call, with its rows, that brackets one diff. Rows are `i32`, as Qt's `int` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bracket {
    /// `beginInsertRows(first, last)` and `endInsertRows()`: rows `first..=last` are new.
    Insert {
        /// The first new row.
        first: i32,
        /// The last new row.
        last: i32,
    },
    /// `beginRemoveRows(first, last)` and `endRemoveRows()`: rows `first..=last` leave.
    Remove {
        /// The first row that leaves.
        first: i32,
        /// The last row that leaves.
        last: i32,
    },
    /// `beginMoveRows(first, last, destination)` and `endMoveRows()`: rows `first..=last` are
    /// placed before row `destination` of the list as it was before the move.
    Move {
        /// The first row of the run that moves.
        first: i32,
        /// The last row of the run that moves.
        last: i32,
        /// The row the run is placed before, counted in the list before the move; the row count
        /// when the run goes to the end.
        destination: i32,
    },
    /// `dataChanged(first, last)`: the content of rows `first..=last` changed.
    Change {
        /// The first row that changed.
        first: i32,
        /// The last row that changed.
        last: i32,
    },
    /// `beginResetModel()` and `endResetModel()`: the whole list is replaced.
    Reset,
}

/// The index of `row` in a list.
pub(crate) fn index(row: Row) -> usize {
    usize::try_from(row.get()).expect("a row of at most ROW_MAX fits in a usize")
}

/// The number of rows `count` names.
pub(crate) fn length(count: RowCount) -> usize {
    usize::try_from(count.get()).expect("a count of at most ROW_MAX fits in a usize")
}

/// `index` as Qt's `int`.
fn qt_row(index: usize) -> i32 {
    i32::try_from(index).expect("a row of a list of at most ROW_MAX rows fits in Qt's int")
}

/// The end, one past the last row, of the run of `count` rows from `start`.
pub(crate) const fn end(start: usize, count: usize) -> usize {
    start
        .checked_add(count)
        .expect("a run of at most ROW_MAX rows ends within a usize")
}

/// The first and the last row of the run `start..end`, which holds at least one row, as Qt's
/// `int`.
fn rows(start: usize, end: usize) -> (i32, i32) {
    let last = end
        .checked_sub(1)
        .expect("a run holds at least one row, so it ends after row 0");
    (qt_row(start), qt_row(last))
}

/// Stops the program, naming the diff, when a run that ends at `end` lies outside a list of `len`
/// rows: the list and its diffs have parted, which is a bug in whoever sent the diff.
fn check_fit(end: usize, len: usize, diff: &str) {
    assert!(
        end <= len,
        "{diff} reaching row {end} does not fit a list of {len} rows",
    );
}

/// The Qt call that brackets `diff` applied to a list of `len` rows.
///
/// A move's destination is Qt's: the row of the list before the move that the run is placed
/// before. The domain's target is the run's first row after the move, so a move down, whose
/// target lies past its source, gives the target plus the run's length.
///
/// # Panics
///
/// When `diff` does not fit a list of `len` rows, which `zganda_domain::diff::apply` would
/// refuse: the list and its diffs have parted, and nothing the model shows can be trusted.
#[must_use]
pub fn bracket<K>(len: usize, diff: &ListDiff<K>) -> Bracket {
    match diff {
        ListDiff::Inserted(inserted) => {
            let start = index(inserted.at());
            let count = inserted.ids().len().get();
            check_fit(start, len, "an insertion");
            let grown = end(len, count);
            assert!(
                u32::try_from(grown).is_ok_and(|rows| rows <= ROW_MAX),
                "an insertion of {count} rows does not fit a list of {len} rows: it passes ROW_MAX",
            );
            let (first, last) = rows(start, end(start, count));
            Bracket::Insert { first, last }
        }
        ListDiff::Removed(removed) => {
            let start = index(removed.at());
            let after = end(start, length(removed.count()));
            check_fit(after, len, "a removal");
            let (first, last) = rows(start, after);
            Bracket::Remove { first, last }
        }
        ListDiff::Moved(moved) => {
            let from = index(moved.from());
            let count = length(moved.count());
            let to = index(moved.to());
            check_fit(end(from.max(to), count), len, "a move");
            let destination = if to < from { to } else { end(to, count) };
            let (first, last) = rows(from, end(from, count));
            Bracket::Move {
                first,
                last,
                destination: qt_row(destination),
            }
        }
        ListDiff::Changed(changed) => {
            let start = index(changed.at());
            let after = end(start, length(changed.count()));
            check_fit(after, len, "a change");
            let (first, last) = rows(start, after);
            Bracket::Change { first, last }
        }
        ListDiff::Reset(_) => Bracket::Reset,
    }
}

#[cfg(test)]
mod tests {
    use nonempty_collections::NEVec;
    use zganda_domain::diff::{Inserted, Moved};
    use zganda_domain::id::Id;

    use super::*;

    fn row(number: u32) -> Row {
        Row::new(number).expect("a test row is at most the largest")
    }

    fn count(number: u32) -> RowCount {
        RowCount::new(number).expect("a test count is from one to the most")
    }

    fn moved(from: u32, rows: u32, to: u32) -> ListDiff<()> {
        ListDiff::Moved(Moved::new(row(from), count(rows), row(to)).expect("a test move"))
    }

    #[test]
    fn a_move_down_to_the_end_gives_the_row_count() {
        let (first, last, destination): (i32, i32, i32) = (0, 1, 5);
        let expected = Bracket::Move {
            first,
            last,
            destination,
        };
        assert_eq!(
            bracket(5, &moved(0, 2, 3)),
            expected,
            "Qt names the row the run goes before, in the list as it was: past the last",
        );
    }

    #[test]
    fn a_move_up_to_row_0_gives_0() {
        let (first, last, destination): (i32, i32, i32) = (3, 4, 0);
        let expected = Bracket::Move {
            first,
            last,
            destination,
        };
        assert_eq!(
            bracket(5, &moved(3, 2, 0)),
            expected,
            "a move up goes before the row it targets",
        );
    }

    #[test]
    fn an_insertion_at_the_end_brackets_its_rows() {
        let ids = NEVec::try_from_vec(vec![
            Id::from_raw(7).expect("a test identifier is not zero"),
            Id::from_raw(8).expect("a test identifier is not zero"),
        ])
        .expect("two identifiers");
        let diff: ListDiff<()> =
            ListDiff::Inserted(Inserted::new(row(3), ids).expect("a short insertion"));
        let (first, last): (i32, i32) = (3, 4);
        assert_eq!(
            bracket(3, &diff),
            Bracket::Insert { first, last },
            "the new rows are the ones the insertion names",
        );
    }

    #[test]
    #[should_panic(expected = "does not fit")]
    fn a_diff_that_does_not_fit_stops() {
        let _unfit: Bracket = bracket(4, &moved(0, 2, 3));
    }

    fn one_inserted_at(at: u32) -> ListDiff<()> {
        let id = Id::from_raw(1).expect("a test identifier is not zero");
        ListDiff::Inserted(Inserted::new(row(at), NEVec::new(id)).expect("one identifier"))
    }

    #[test]
    fn an_insertion_may_fill_the_list_to_row_max() {
        let len = usize::try_from(ROW_MAX - 1).expect("ROW_MAX fits in a usize");
        let first = i32::try_from(ROW_MAX - 1).expect("ROW_MAX fits in Qt's int");
        assert_eq!(
            bracket(len, &one_inserted_at(ROW_MAX - 1)),
            Bracket::Insert { first, last: first },
            "the list ends with ROW_MAX rows, the most it may have",
        );
    }

    #[test]
    #[should_panic(expected = "it passes ROW_MAX")]
    fn an_insertion_past_row_max_stops() {
        let len = usize::try_from(ROW_MAX).expect("ROW_MAX fits in a usize");
        let _unfit: Bracket = bracket(len, &one_inserted_at(ROW_MAX - 1));
    }
}
