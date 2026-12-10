// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
    let narrow = u32::try_from(number).expect("a row of a short list fits in 32 bits");
    Row::new(narrow).expect("a row of a short list is at most the largest row")
}

fn row_count(number: usize) -> RowCount {
    let narrow = u32::try_from(number).expect("a count of a short list fits in 32 bits");
    RowCount::new(narrow).expect("a count of a short list is from one to the most")
}

/// `raw` scaled into `0..=most`.
fn scaled(raw: u32, most: usize) -> usize {
    let wide = usize::try_from(raw).expect("a 32-bit number fits in a usize");
    let span = most
        .checked_add(1)
        .expect("a short list's length is far from the most");
    wide.checked_rem(span)
        .expect("a span of one or more is not zero")
}

/// The identifiers `ids` inserted at `at`, or the first identifier drawn when none were.
fn insert(at: usize, ids: Vec<Id<()>>, fallback: Id<()>) -> ListDiff<()> {
    let some = NEVec::try_from_vec(ids).unwrap_or_else(|| NEVec::new(fallback));
    ListDiff::Inserted(
        Inserted::new(row(at), some).expect("a short insertion ends before the most"),
    )
}

/// The diff that `raw` asks for, scaled to fit a list of `len` identifiers, and the list's length
/// after it. A step that cannot fit, such as a removal from an empty list, becomes another kind
/// of step that does.
fn fitting_step(len: usize, raw: RawStep, fallback: Id<()>) -> (ListDiff<()>, usize) {
    let (step, first, second, third, ids) = raw;
    let after_reset = ids.len();
    let after_insert = len
        .checked_add(after_reset.max(1))
        .expect("a short list stays short");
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
        room.checked_sub(1).expect("a run has room for one row"),
    )
    .checked_add(1)
    .expect("a count of a short list is far from the most");
    let after_remove = len.checked_sub(count).expect("a run lies inside the list");
    match step {
        StepKind::Insert => (insert(scaled(first, len), ids, fallback), after_insert),
        StepKind::Remove => (
            ListDiff::Removed(
                Removed::new(row(at), row_count(count)).expect("a short run ends before the most"),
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
                    .expect("a short move to another row is valid");
                (ListDiff::Moved(moved), len)
            }
        }
        StepKind::Reset => (reset(ids), after_reset),
    }
}

fn changed(at: usize, count: usize) -> ListDiff<()> {
    ListDiff::Changed(
        Changed::new(row(at), row_count(count)).expect("a short run ends before the most"),
    )
}

fn reset(ids: Vec<Id<()>>) -> ListDiff<()> {
    ListDiff::Reset(Reset::new(ids).expect("a short list is at most the most rows"))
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
                let (diff, after) = fitting_step(len, raw, fallback);
                diffs.push(diff);
                len = after;
            }
            (start, diffs)
        })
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
