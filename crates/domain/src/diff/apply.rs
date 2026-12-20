// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The law of views: how each diff edits the state it applies to.
//!
//! Each function checks that the diff fits before it edits anything, so a diff that does not fit
//! leaves the state as it was.

use super::{AggregateDiff, DiffError, ListDiff, Presence, RecordDiff};
use crate::id::Id;
use crate::number::{Count, ROW_MAX, Row, RowCount};
use crate::problems::Problems;

/// The error of a diff that does not fit.
fn does_not_fit() -> Problems<DiffError> {
    Problems::from(DiffError::DoesNotFit)
}

/// The index of `row` in a list.
fn index(row: Row) -> Result<usize, Problems<DiffError>> {
    usize::try_from(row.get()).map_err(|_too_wide| does_not_fit())
}

/// The indices `start..end` of the run of `count` rows from `at`.
fn run(at: Row, count: RowCount) -> Result<(usize, usize), Problems<DiffError>> {
    let start = index(at)?;
    let len = usize::try_from(count.get()).map_err(|_too_wide| does_not_fit())?;
    let end = start.checked_add(len).ok_or_else(does_not_fit)?;
    Ok((start, end))
}

/// Whether a list of `len` rows with `added` more rows is at most [`ROW_MAX`] rows long.
fn grown_fits(len: usize, added: usize) -> bool {
    len.checked_add(added)
        .and_then(|total| u32::try_from(total).ok())
        .is_some_and(|total| total <= ROW_MAX)
}

/// Applies `diff` to the identifiers `list`.
///
/// An insertion fits when its row is at most the list's length and the list stays at most
/// [`ROW_MAX`] rows long. A removal, a change and a move's
/// source run fit when they lie inside the list, and a move fits when its run, placed at its
/// target, also lies inside the list. A reset always fits.
///
/// # Errors
///
/// [`DiffError::DoesNotFit`] when the diff does not fit `list`, which is then left untouched.
pub fn apply<K>(list: &mut Vec<Id<K>>, diff: &ListDiff<K>) -> Result<(), Problems<DiffError>> {
    match diff {
        ListDiff::Inserted(inserted) => {
            let at = index(inserted.at())?;
            if at > list.len() || !grown_fits(list.len(), inserted.ids().len().get()) {
                return Err(does_not_fit());
            }
            let tail = list.split_off(at);
            list.extend(inserted.ids().iter().copied());
            list.extend(tail);
        }
        ListDiff::Removed(removed) => {
            let (start, end) = run(removed.at(), removed.count())?;
            if end > list.len() {
                return Err(does_not_fit());
            }
            drop(list.drain(start..end));
        }
        ListDiff::Moved(moved) => {
            let (from, end) = run(moved.from(), moved.count())?;
            let (to, end_after) = run(moved.to(), moved.count())?;
            let len = end.checked_sub(from).ok_or_else(does_not_fit)?;
            // Both runs lie inside the span from the first row either touches to the last, so
            // that span lies inside the list exactly when the move fits. Within it, the run
            // trades places with the rows between its source and its target.
            let span = list
                .get_mut(from.min(to)..end.max(end_after))
                .ok_or_else(does_not_fit)?;
            if from < to {
                span.rotate_left(len);
            } else {
                span.rotate_right(len);
            }
        }
        ListDiff::Changed(changed) => {
            let (_start, end) = run(changed.at(), changed.count())?;
            if end > list.len() {
                return Err(does_not_fit());
            }
        }
        ListDiff::Reset(reset) => {
            list.clear();
            list.extend_from_slice(reset.ids());
        }
    }
    Ok(())
}

/// Applies `diff` to the presence `state` of a record.
///
/// # Errors
///
/// [`DiffError::DoesNotFit`] when `diff` is a change and the record is absent; `state` is then
/// left untouched.
pub fn apply_record(state: &mut Presence, diff: RecordDiff) -> Result<(), Problems<DiffError>> {
    match diff {
        RecordDiff::Changed => match state {
            Presence::Present => Ok(()),
            Presence::Absent => Err(does_not_fit()),
        },
        RecordDiff::Reset(presence) => {
            *state = presence;
            Ok(())
        }
    }
}

/// Applies `diff` to the count `state` of an aggregate. A reset always fits.
pub const fn apply_aggregate(state: &mut Count, diff: AggregateDiff) {
    match diff {
        AggregateDiff::Reset(count) => *state = count,
    }
}

#[cfg(test)]
mod tests {
    use nonempty_collections::NEVec;

    use super::*;
    use crate::diff::{Changed, Inserted, Moved, Removed, Reset};

    fn row(number: u32) -> Row {
        Row::new(number).expect("a test row is at most the largest")
    }

    fn count(number: u32) -> RowCount {
        RowCount::new(number).expect("a test count is from one to the most")
    }

    fn ids(raws: &[u64]) -> Vec<Id<()>> {
        raws.iter()
            .map(|raw| Id::from_raw(*raw).expect("a test identifier is not zero"))
            .collect()
    }

    fn moved(from: u32, run: u32, to: u32) -> ListDiff<()> {
        ListDiff::Moved(Moved::new(row(from), count(run), row(to)).expect("a test move is valid"))
    }

    #[test]
    fn a_list_may_grow_to_row_max_rows_and_no_further() {
        let most = usize::try_from(ROW_MAX).expect("the largest row fits in a usize");
        assert!(grown_fits(most - 1, 1), "one short of the most, plus one");
        assert!(
            grown_fits(0, most),
            "the most rows inserted into an empty list"
        );
        assert!(!grown_fits(most, 1), "one past the most");
        assert!(
            !grown_fits(1, most),
            "one past the most, the other way round"
        );
        assert!(!grown_fits(usize::MAX, 1), "a length that overflows");
    }

    #[test]
    fn moving_the_first_two_of_five_to_row_3() {
        let mut list = ids(&[10, 11, 12, 13, 14]);
        assert_eq!(apply(&mut list, &moved(0, 2, 3)), Ok(()), "the move fits");
        assert_eq!(
            list,
            ids(&[12, 13, 14, 10, 11]),
            "the first moved row is at row 3 afterwards",
        );
    }

    #[test]
    fn moving_the_last_two_of_five_to_row_0() {
        let mut list = ids(&[10, 11, 12, 13, 14]);
        assert_eq!(apply(&mut list, &moved(3, 2, 0)), Ok(()), "the move fits");
        assert_eq!(
            list,
            ids(&[13, 14, 10, 11, 12]),
            "the first moved row is at row 0 afterwards",
        );
    }

    #[test]
    fn moving_to_the_last_row() {
        let mut list = ids(&[10, 11, 12, 13, 14]);
        assert_eq!(
            apply(&mut list, &moved(0, 1, 4)),
            Ok(()),
            "a move to the last row fits"
        );
        assert_eq!(list, ids(&[11, 12, 13, 14, 10]), "the moved row is last");

        let before = ids(&[10, 11, 12, 13, 14]);
        let mut wide = before.clone();
        assert_eq!(
            apply(&mut wide, &moved(0, 2, 4)),
            Err(does_not_fit()),
            "two rows placed at row 4 of five would end past the list",
        );
        assert_eq!(wide, before, "a move that does not fit changes nothing");
        assert_eq!(
            apply(&mut wide, &moved(0, 2, 3)),
            Ok(()),
            "two rows placed at row 3 of five end on the last row",
        );
    }

    #[test]
    fn a_move_whose_source_run_passes_the_end_does_not_fit() {
        let before = ids(&[10, 11, 12]);
        let mut list = before.clone();
        assert_eq!(
            apply(&mut list, &moved(2, 2, 0)),
            Err(does_not_fit()),
            "rows 2 and 3 of three",
        );
        assert_eq!(list, before, "nothing moved");
    }

    #[test]
    fn an_insert_past_the_end_does_not_fit_and_changes_nothing() {
        let before = ids(&[10, 11]);
        let mut list = before.clone();
        let one = NEVec::try_from_vec(ids(&[20])).expect("one identifier is not empty");
        let past = ListDiff::Inserted(Inserted::new(row(3), one.clone()).expect("a valid insert"));
        assert_eq!(apply(&mut list, &past), Err(does_not_fit()), "row 3 of two");
        assert_eq!(list, before, "the list is untouched");

        let at_end = ListDiff::Inserted(Inserted::new(row(2), one).expect("a valid insert"));
        assert_eq!(apply(&mut list, &at_end), Ok(()), "row 2 of two is the end");
        assert_eq!(list, ids(&[10, 11, 20]), "inserted at the end");
    }

    #[test]
    fn a_removal_and_a_change_fit_only_inside_the_list() {
        let mut list = ids(&[10, 11, 12]);
        let past = ListDiff::Changed(Changed::new(row(1), count(3)).expect("a valid change"));
        assert_eq!(
            apply(&mut list, &past),
            Err(does_not_fit()),
            "rows 1 to 3 of three"
        );
        let inside = ListDiff::Changed(Changed::new(row(1), count(2)).expect("a valid change"));
        assert_eq!(apply(&mut list, &inside), Ok(()), "rows 1 and 2 of three");
        assert_eq!(list, ids(&[10, 11, 12]), "a change keeps the rows");

        let off_end = ListDiff::Removed(Removed::new(row(2), count(2)).expect("a valid removal"));
        assert_eq!(
            apply(&mut list, &off_end),
            Err(does_not_fit()),
            "rows 2 and 3 of three"
        );
        assert_eq!(list, ids(&[10, 11, 12]), "the list is untouched");
        let first = ListDiff::Removed(Removed::new(row(0), count(2)).expect("a valid removal"));
        assert_eq!(apply(&mut list, &first), Ok(()), "rows 0 and 1 of three");
        assert_eq!(list, ids(&[12]), "the first two rows are gone");
    }

    #[test]
    fn a_reset_always_fits() {
        let mut list = ids(&[10, 11, 12]);
        let empty = ListDiff::Reset(Reset::new(Vec::new()).expect("an empty list is valid"));
        assert_eq!(apply(&mut list, &empty), Ok(()), "a reset to nothing");
        assert_eq!(list, Vec::new(), "the list is empty");
        let full = ListDiff::Reset(Reset::new(ids(&[20, 21])).expect("a list of two is valid"));
        assert_eq!(apply(&mut list, &full), Ok(()), "a reset of an empty list");
        assert_eq!(list, ids(&[20, 21]), "the list is the one given");

        let mut presence = Presence::Absent;
        assert_eq!(
            apply_record(&mut presence, RecordDiff::Reset(Presence::Present)),
            Ok(()),
            "a record reset fits an absent record",
        );
        assert_eq!(presence, Presence::Present, "the record is present");

        let mut total = Count::new(5);
        apply_aggregate(&mut total, AggregateDiff::Reset(Count::new(0)));
        assert_eq!(total, Count::new(0), "the count is the one given");
    }

    #[test]
    fn a_record_change_fits_only_when_present() {
        let mut present = Presence::Present;
        assert_eq!(
            apply_record(&mut present, RecordDiff::Changed),
            Ok(()),
            "a present record can change",
        );
        assert_eq!(present, Presence::Present, "and stays present");
        let mut absent = Presence::Absent;
        assert_eq!(
            apply_record(&mut absent, RecordDiff::Changed),
            Err(does_not_fit()),
            "an absent record cannot change",
        );
        assert_eq!(absent, Presence::Absent, "and stays absent");
    }
}
