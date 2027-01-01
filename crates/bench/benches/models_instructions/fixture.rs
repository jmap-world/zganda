// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The million-row list and the diffs the `models` and `models_instructions` benchmarks share.
//!
//! Both include this file, so that the wall times and the instruction counts measure the same
//! state and the same operations. Every function stops the program, with the reason, when a
//! number given to it does not fit the list: a benchmark with wrong inputs measures nothing.

use std::hint::black_box;

use zganda_domain::diff::{Changed, Inserted, ListDiff, Moved, Removed, Reset};
use zganda_domain::id::Id;
use zganda_domain::number::{Row, RowCount};
use zganda_models::between::diffs_between;
use zganda_models::bracket::Bracket;
use zganda_models::delivery::{DRAIN_SLICE, Deliverer, Drained, Inbox, delivery};
use zganda_models::list::{CACHE_ROWS, ListState, Lookup};
use zganda_models::port::Arrival;

/// The kind of entity the list holds. Only its type matters.
#[derive(Debug)]
pub struct Mail;

/// A list of a million rows whose content is one number.
pub type Million = ListState<Mail, u64>;

/// The rows of the list.
pub const ROWS: u32 = 1_000_000;

/// The rows one request handles.
pub const BATCH: u32 = 64;

/// What the reader thread sends a list, and the ends of the channel it goes through.
pub type Arrivals = (Deliverer<Arrival<Mail, u64>>, Inbox<Arrival<Mail, u64>>);

/// The identifier that `n` names.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn id(n: u64) -> Id<Mail> {
    Id::from_raw(n).expect("a benchmark identifier is not zero")
}

/// The row `n`.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn row(n: u32) -> Row {
    Row::new(n).expect("a benchmark row is within ROW_MAX")
}

/// A run of `n` rows.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn count(n: u32) -> RowCount {
    RowCount::new(n).expect("a benchmark run is within ROW_MAX")
}

/// The identifier of the list's row `n`: the rows are numbered from 1.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn row_id(n: u32) -> Id<Mail> {
    id(u64::from(n).saturating_add(1))
}

/// A list of [`ROWS`] rows, none held in the cache and none asked for.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn million() -> Million {
    let ids = (1..=u64::from(ROWS)).map(id).collect();
    let mut state = Million::new();
    let reset = Reset::new(ids).expect("a million identifiers fit a list");
    let _: bool = black_box(state.apply(&ListDiff::Reset(reset)));
    state
}

/// A diff that inserts one new row at row `at`. A list of one identifier before and two after
/// gives it, which keeps the benchmarks free of the domain's non-empty vector type.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn insert_at(at: u32) -> ListDiff<Mail> {
    let fresh = id(u64::from(ROWS).saturating_add(1));
    let after = id(u64::from(ROWS).saturating_add(2));
    let diffs = diffs_between(&[after], &[fresh, after]);
    let [ListDiff::Inserted(inserted)] = diffs.as_slice() else {
        unreachable!("one identifier before another is one insertion");
    };
    let moved = Inserted::new(row(at), inserted.ids().clone());
    ListDiff::Inserted(moved.expect("one identifier fits any row of the list"))
}

/// The diff that removes the row `at`, which undoes [`insert_at`].
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn remove_at(at: u32) -> ListDiff<Mail> {
    ListDiff::Removed(Removed::new(row(at), count(1)).expect("one row fits the list"))
}

/// The diff that moves the first row to the last place.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn move_far() -> ListDiff<Mail> {
    let last = ROWS.saturating_sub(1);
    ListDiff::Moved(Moved::new(row(0), count(1), row(last)).expect("the ends are different rows"))
}

/// The diff that undoes [`move_far`].
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn move_back() -> ListDiff<Mail> {
    let last = ROWS.saturating_sub(1);
    ListDiff::Moved(Moved::new(row(last), count(1), row(0)).expect("the ends are different rows"))
}

/// Looks up the [`BATCH`] rows from `first`, which asks for each, and returns the answer a
/// source would send for them.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn ask_window(state: &mut Million, first: u32) -> Vec<(Id<Mail>, u64)> {
    let rows = first..first.saturating_add(BATCH);
    for at in rows.clone() {
        let (found, _): (Lookup<'_, u64>, bool) =
            state.lookup(usize::try_from(at).expect("a row fits usize"));
        let _: &Lookup<'_, u64> = black_box(&found);
    }
    rows.map(|at| (row_id(at), u64::from(at))).collect()
}

/// Looks up and answers the first [`CACHE_ROWS`] rows, so that the cache is full of current rows
/// and nothing is asked for. It does the same on a list whose cached rows are all stale.
///
/// # Panics
///
/// When the numbers given do not fit the list.
pub fn fill_cache(state: &mut Million) {
    let rows = u32::try_from(CACHE_ROWS.get()).expect("the cache holds fewer rows than a u32");
    let batch = usize::try_from(BATCH).expect("64 fits usize");
    for first in (0..rows).step_by(batch) {
        let answer = ask_window(state, first);
        drop(state.answer(answer));
    }
    assert_eq!(state.cached_len(), CACHE_ROWS.get(), "the cache is full");
    assert_eq!(state.asked_len(), 0, "every ask is answered");
}

/// A list of [`ROWS`] rows with the cache full.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn full() -> Million {
    let mut state = million();
    fill_cache(&mut state);
    state
}

/// The diff that changes every row of the list.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn change_all() -> ListDiff<Mail> {
    ListDiff::Changed(Changed::new(row(0), count(ROWS)).expect("every row fits the list"))
}

/// Brackets a diff and applies it, as the model does between Qt's begin and end calls.
///
/// # Panics
///
/// When the numbers given do not fit the list.
pub fn bracket_and_apply(state: &mut Million, diff: &ListDiff<Mail>) {
    let _: Bracket = black_box(state.bracket(black_box(diff)));
    let _: bool = black_box(state.apply(black_box(diff)));
}

/// A list with the [`BATCH`] rows from row 500,000 held.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn held() -> Million {
    let mut state = million();
    let answer = ask_window(&mut state, 500_000);
    drop(state.answer(answer));
    state
}

/// Puts into `deliverer` a full drain slice of diffs that alternately insert a row in the middle
/// of the list and remove it again.
///
/// # Panics
///
/// When the numbers given do not fit the list.
pub fn fill(deliverer: &Deliverer<Arrival<Mail, u64>>) {
    let (insert, remove) = (insert_at(500_000), remove_at(500_000));
    for diff in [&insert, &remove].into_iter().cycle().take(DRAIN_SLICE) {
        deliverer
            .try_send(Arrival::Diff(diff.clone()), || ())
            .expect("the channel holds a slice");
    }
}

/// An inbox, and a deliverer that has filled it with a drain slice.
///
/// # Panics
///
/// When the numbers given do not fit the list.
#[must_use]
pub fn filled() -> Arrivals {
    let (deliverer, inbox) = delivery(DRAIN_SLICE);
    fill(&deliverer);
    (deliverer, inbox)
}

/// Passes the inbox's diffs to the list, a drain slice at most.
///
/// # Panics
///
/// When the numbers given do not fit the list.
pub fn drain_into(inbox: &Inbox<Arrival<Mail, u64>>, state: &mut Million) {
    let drained = black_box(inbox.drain(DRAIN_SLICE, |item| {
        if let Arrival::Diff(diff) = item {
            bracket_and_apply(state, &diff);
        }
    }));
    // A full slice leaves the channel empty but cannot know it, so it says that more may wait.
    assert!(matches!(drained, Drained::More), "the slice was full");
}
