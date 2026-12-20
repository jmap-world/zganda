// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for list diffs.

use nonempty_collections::NEVec;
use proptest::prelude::*;
use zganda_domain::diff::{Changed, Inserted, ListDiff, Moved, Removed, Reset};
use zganda_domain::id::Id;
use zganda_domain::number::{Row, RowCount};

use super::id::id;

/// The most identifiers a starting list, an insertion or a reset holds. Lists stay short, so that
/// runs often reach both ends of the list and a failing case shrinks to something readable.
const MOST_IDS: usize = 6;

/// The most steps drawn after the starting list.
const MOST_STEPS: usize = 24;

/// The most rows a run of [`long_list_and_fitting_diffs`] covers, and the most identifiers one of
/// its insertions holds. Runs stay short beside the list, so that a step leaves most of the list
/// as it was and the next step still finds a long list.
const MOST_RUN: usize = 64;

/// The largest row or count number [`list_and_any_diff`] draws, a little past the longest list
/// drawn, so that some diffs fit and some do not.
const LARGEST_NUMBER: u32 = 9;

/// Which kind of diff a step asks for.
#[derive(Debug, Clone, Copy)]
enum StepKind {
    Insert,
    Remove,
    Move,
    Change,
    Reset,
}

/// One step as drawn: a kind, three numbers that are scaled to fit the list, and identifiers for
/// an insertion or a reset.
type RawStep = (StepKind, u32, u32, u32, Vec<Id<()>>);

fn step_kind() -> impl Strategy<Value = StepKind> {
    prop_oneof![
        Just(StepKind::Insert),
        Just(StepKind::Remove),
        Just(StepKind::Move),
        Just(StepKind::Change),
        Just(StepKind::Reset),
    ]
}

fn row(number: usize) -> Row {
    let narrow = u32::try_from(number).expect("a row of a drawn list fits in 32 bits");
    Row::new(narrow).expect("a row of a drawn list is at most the largest row")
}

fn row_count(number: usize) -> RowCount {
    let narrow = u32::try_from(number).expect("a count of a drawn list fits in 32 bits");
    RowCount::new(narrow).expect("a count of a drawn list is from one to the most")
}

/// `raw` scaled into `0..=most`.
fn scaled(raw: u32, most: usize) -> usize {
    let wide = usize::try_from(raw).expect("a 32-bit number fits in a usize");
    let span = most
        .checked_add(1)
        .expect("a drawn list's length is far from the most");
    wide.checked_rem(span)
        .expect("a span of one or more is not zero")
}

/// The identifiers `ids` inserted at `at`, or the first identifier drawn when none were.
fn insert(at: usize, ids: Vec<Id<()>>, fallback: Id<()>) -> ListDiff<()> {
    let some = NEVec::try_from_vec(ids).unwrap_or_else(|| NEVec::new(fallback));
    ListDiff::Inserted(
        Inserted::new(row(at), some).expect("an insertion into a drawn list ends before the most"),
    )
}

/// The diff that `raw` asks for, scaled to fit a list of `len` identifiers with runs of at most
/// `most_run` rows, and the list's length after it. A step that cannot fit, such as a removal
/// from an empty list, becomes another kind of step that does.
fn fitting_step(
    len: usize,
    most_run: usize,
    raw: RawStep,
    fallback: Id<()>,
) -> (ListDiff<()>, usize) {
    let (step, first, second, third, ids) = raw;
    let after_reset = ids.len();
    let after_insert = len
        .checked_add(after_reset.max(1))
        .expect("a drawn list stays far from the most");
    let Some(last) = len.checked_sub(1) else {
        return match step {
            StepKind::Reset => (reset(ids), after_reset),
            StepKind::Insert | StepKind::Remove | StepKind::Move | StepKind::Change => {
                (insert(0, ids, fallback), after_insert)
            }
        };
    };
    let at = scaled(first, last);
    let room = len
        .checked_sub(at)
        .expect("a row of the list is before its end");
    let count = scaled(
        second,
        room.min(most_run)
            .checked_sub(1)
            .expect("a run has room for one row"),
    )
    .checked_add(1)
    .expect("a count of a drawn list is far from the most");
    let after_remove = len.checked_sub(count).expect("a run lies inside the list");
    match step {
        StepKind::Insert => (insert(scaled(first, len), ids, fallback), after_insert),
        StepKind::Remove => (
            ListDiff::Removed(
                Removed::new(row(at), row_count(count))
                    .expect("a run of a drawn list ends before the most"),
            ),
            after_remove,
        ),
        StepKind::Change => (changed(at, count), len),
        StepKind::Move => {
            let to = scaled(third, after_remove);
            if to == at {
                // A target equal to the source moves nothing, and none other exists when the run
                // covers the whole list; the rows are marked as changed instead.
                (changed(at, count), len)
            } else {
                let moved = Moved::new(row(at), row_count(count), row(to))
                    .expect("a move within a drawn list to another row is valid");
                (ListDiff::Moved(moved), len)
            }
        }
        StepKind::Reset => (reset(ids), after_reset),
    }
}

fn changed(at: usize, count: usize) -> ListDiff<()> {
    ListDiff::Changed(
        Changed::new(row(at), row_count(count))
            .expect("a run of a drawn list ends before the most"),
    )
}

fn reset(ids: Vec<Id<()>>) -> ListDiff<()> {
    ListDiff::Reset(Reset::new(ids).expect("a drawn list is at most the most rows"))
}

/// A starting list of identifiers and a sequence of list diffs, each built by its constructor to
/// fit the list as the diffs before it leave it.
///
/// Each step is drawn as a kind and three numbers, which are then scaled into the rows the list
/// has at that point, so that a shrunk case still fits.
///
/// # Panics
///
/// When a constructor refuses a diff of a short list, which it must accept. The test that draws
/// the value then fails, instead of the value being left out.
pub fn list_and_fitting_diffs() -> impl Strategy<Value = (Vec<Id<()>>, Vec<ListDiff<()>>)> {
    let ids = || proptest::collection::vec(id::<()>(), 0..=MOST_IDS);
    let raw_step = (step_kind(), any::<u32>(), any::<u32>(), any::<u32>(), ids());
    (
        ids(),
        proptest::collection::vec(raw_step, 0..=MOST_STEPS),
        id::<()>(),
    )
        .prop_map(|(start, raw_steps, fallback)| {
            let mut len = start.len();
            let mut diffs = Vec::with_capacity(raw_steps.len());
            for raw in raw_steps {
                let (diff, after) = fitting_step(len, usize::MAX, raw, fallback);
                diffs.push(diff);
                len = after;
            }
            (start, diffs)
        })
}

/// A starting list of up to `most_rows` identifiers and a sequence of list diffs, each built by
/// its constructor to fit the list as the diffs before it leave it, as
/// [`list_and_fitting_diffs`] fits them.
///
/// Only the starting length is drawn: the list is the identifiers `1..=len`, so a list of a
/// million rows costs one number to draw and shrinks by shrinking that number. Each step's rows
/// are drawn over the whole list and its runs cover at most 64 rows. An insertion holds up to 64
/// identifiers and a reset up to `most_rows`, each numbered past every one used before, so no
/// identifier is listed twice. A view's list holds each identifier once, and its models rely on
/// that.
///
/// # Panics
///
/// When a constructor refuses a diff of a list of at most `most_rows` rows and a few thousand
/// more, which it must accept while `most_rows` is far below the largest row. The test that draws
/// the value then fails, instead of the value being left out.
pub fn long_list_and_fitting_diffs(
    most_rows: u32,
) -> impl Strategy<Value = (Vec<Id<()>>, Vec<ListDiff<()>>)> {
    let fresh = || 0..=MOST_RUN;
    let raw_step = (
        step_kind(),
        any::<u32>(),
        any::<u32>(),
        any::<u32>(),
        fresh(),
    );
    (
        0..=most_rows,
        proptest::collection::vec(raw_step, 0..=MOST_STEPS),
    )
        .prop_map(move |(drawn_len, raw_steps)| {
            let most_len = usize::try_from(most_rows).expect("a 32-bit length fits in a usize");
            let start: Vec<Id<()>> = (1..=u64::from(drawn_len)).map(numbered).collect();
            let mut len = start.len();
            let mut next = u64::from(drawn_len)
                .checked_add(1)
                .expect("a 32-bit length is far from the largest identifier");
            let mut diffs = Vec::with_capacity(raw_steps.len());
            for (step, first, second, third, how_many) in raw_steps {
                // A reset puts a new list in place, as long as a starting list may be, so that a
                // case goes on with a long list after it. The third number gives a move its
                // target, which a reset has none of, so it is free to give the length.
                let fresh_len = match step {
                    StepKind::Reset => scaled(third, most_len),
                    StepKind::Insert | StepKind::Remove | StepKind::Move | StepKind::Change => {
                        how_many
                    }
                };
                let wide = u64::try_from(fresh_len).expect("a drawn length fits in 64 bits");
                let past_ids = next
                    .checked_add(wide)
                    .expect("identifiers are far from the largest");
                let ids: Vec<Id<()>> = (next..past_ids).map(numbered).collect();
                // The fallback, used when an insertion drew no identifiers, takes the number
                // after them, so that it too is used once.
                let fallback = numbered(past_ids);
                next = past_ids
                    .checked_add(1)
                    .expect("identifiers are far from the largest");
                let (diff, after) =
                    fitting_step(len, MOST_RUN, (step, first, second, third, ids), fallback);
                diffs.push(diff);
                len = after;
            }
            (start, diffs)
        })
}

/// The identifier numbered `raw`, which is not zero.
fn numbered(raw: u64) -> Id<()> {
    Id::from_raw(raw).expect("identifiers are numbered from one")
}

/// Whether no identifier appears twice in `list`.
#[must_use]
pub fn ids_unique(list: &[Id<()>]) -> bool {
    let mut sorted = list.to_vec();
    sorted.sort_unstable();
    sorted.windows(2).all(|pair| pair.first() != pair.last())
}

/// A list of up to six identifiers and any list diff over rows and counts up to nine, which may
/// or may not fit the list.
///
/// # Panics
///
/// When a constructor refuses a diff of small rows, which it must accept. The test that draws the
/// value then fails, instead of the value being left out.
pub fn list_and_any_diff() -> impl Strategy<Value = (Vec<Id<()>>, ListDiff<()>)> {
    let ids = || proptest::collection::vec(id::<()>(), 0..=MOST_IDS);
    let small = || 0..=LARGEST_NUMBER;
    let count = || 1..=LARGEST_NUMBER;
    let small_row = |number: u32| Row::new(number).expect("a small number is a row");
    let small_count = |number: u32| RowCount::new(number).expect("a small number is a count");
    let diff = prop_oneof![
        (small(), proptest::collection::vec(id::<()>(), 1..=MOST_IDS)).prop_map(
            move |(at, drawn)| {
                let some = NEVec::try_from_vec(drawn).expect("one or more identifiers were drawn");
                ListDiff::Inserted(
                    Inserted::new(small_row(at), some).expect("a short insertion is valid"),
                )
            }
        ),
        (small(), count()).prop_map(move |(at, run)| ListDiff::Removed(
            Removed::new(small_row(at), small_count(run)).expect("a short run is valid")
        )),
        (small(), count(), small()).prop_map(move |(from, run, drawn_to)| {
            // A target equal to the source is moved one row on, since such a move is not valid.
            let to = if drawn_to == from {
                from.saturating_add(1)
            } else {
                drawn_to
            };
            ListDiff::Moved(
                Moved::new(small_row(from), small_count(run), small_row(to))
                    .expect("a short move to another row is valid"),
            )
        }),
        (small(), count()).prop_map(move |(at, run)| ListDiff::Changed(
            Changed::new(small_row(at), small_count(run)).expect("a short run is valid")
        )),
        ids().prop_map(|drawn| ListDiff::Reset(
            Reset::new(drawn).expect("a short list is at most the most rows")
        )),
    ];
    (ids(), diff)
}
