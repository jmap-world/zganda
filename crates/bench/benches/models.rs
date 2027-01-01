// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Times the pure state of an item model on a list of a million rows: what the GUI thread does
//! for a diff, for a row Qt asks for, for the answer to a request and for one slice of a drain.

#![forbid(unsafe_code)]

use std::hint::black_box;
use std::time::{Duration, Instant};

use criterion::{Criterion, criterion_group, criterion_main};
use zganda_models::delivery::DRAIN_SLICE;
use zganda_models::list::Lookup;

use fixture::{
    BATCH, ROWS, ask_window, bracket_and_apply, change_all, drain_into, fill, fill_cache, filled,
    full, held, insert_at, million, move_back, move_far, remove_at,
};

#[path = "models_instructions/fixture.rs"]
pub mod fixture;

// Each iteration applies a diff and then the diff that undoes it, so that the list keeps its
// size and the next iteration measures the same work.
fn insert_at_0(c: &mut Criterion) {
    let mut state = million();
    let (insert, remove) = (insert_at(0), remove_at(0));
    let _: &mut Criterion = c.bench_function("bracket_and_apply_insert_at_0", |b| {
        b.iter(|| {
            bracket_and_apply(&mut state, &insert);
            bracket_and_apply(&mut state, &remove);
        });
    });
}

fn move_far_down(c: &mut Criterion) {
    let mut state = million();
    let (there, back) = (move_far(), move_back());
    let _: &mut Criterion = c.bench_function("bracket_and_apply_move_far", |b| {
        b.iter(|| {
            bracket_and_apply(&mut state, &there);
            bracket_and_apply(&mut state, &back);
        });
    });
}

fn lookup_of_a_held_row(c: &mut Criterion) {
    let mut state = held();
    let _: &mut Criterion = c.bench_function("lookup_hit", |b| {
        b.iter(|| {
            let (found, ask) = state.lookup(black_box(500_010));
            assert!(matches!(found, Lookup::Loaded(_)), "the row is held");
            ask
        });
    });
}

// Measures the first ask for a row not held, which is what a delegate newly shown does. Each
// iteration looks up a row not asked for before, so the ask set is full and the oldest ask is
// dropped, as in a long scroll. The request is taken, untimed, after each lookup so that the next
// ask is again the first since a request, which is the one that schedules.
fn lookup_of_a_row_not_held(c: &mut Criterion) {
    let mut state = million();
    let mut next = 600_000_usize;
    let _: &mut Criterion = c.bench_function("lookup_miss", |b| {
        b.iter_custom(|iterations| {
            let mut spent = Duration::ZERO;
            for _ in 0..iterations {
                let started = Instant::now();
                let (found, ask) = state.lookup(black_box(next));
                spent = spent.saturating_add(started.elapsed());
                assert!(matches!(found, Lookup::Placeholder), "the row is not held");
                assert!(ask, "the first ask since a request schedules one");
                drop(black_box(state.take_request()));
                next = next.saturating_add(1);
                if next >= 900_000 {
                    next = 600_000;
                }
            }
            spent
        });
    });
}

// Asking for the rows is not timed: the clock covers `answer` alone. Each batch is a window of
// rows further on, so that none is held already, which would make `answer` take its short path.
// That holds because the cache is far smaller than the list: a window is long evicted before the
// walk returns to it.
fn answer_a_batch(c: &mut Criterion) {
    let mut state = million();
    let mut next = 0_u32;
    let _: &mut Criterion = c.bench_function("answer_batch_of_64", |b| {
        b.iter_custom(|iterations| {
            let mut spent = Duration::ZERO;
            for _ in 0..iterations {
                let answer = ask_window(&mut state, next);
                next = next.saturating_add(BATCH);
                if next >= ROWS.saturating_sub(BATCH) {
                    next = 0;
                }
                let started = Instant::now();
                drop(black_box(state.answer(black_box(answer))));
                spent = spent.saturating_add(started.elapsed());
            }
            spent
        });
    });
}

// Filling the inbox is not timed: the clock covers the drain, which replays a full slice of
// diffs into the list, alternating an insertion with the removal that undoes it.
fn drain_a_slice(c: &mut Criterion) {
    const {
        assert!(
            DRAIN_SLICE == 64,
            "the benchmark is named for a slice of 64"
        );
    };
    let mut state = million();
    let (deliverer, inbox) = filled();
    let _: &mut Criterion = c.bench_function("drain_slice_of_64_diffs", |b| {
        b.iter_custom(|iterations| {
            let mut spent = Duration::ZERO;
            for _ in 0..iterations {
                let started = Instant::now();
                drain_into(&inbox, &mut state);
                spent = spent.saturating_add(started.elapsed());
                fill(&deliverer);
            }
            spent
        });
    });
}

// Each iteration changes every row of a list whose cache is full of current rows. Making the
// cached rows current again is not timed.
fn change_of_a_whole_list(c: &mut Criterion) {
    let mut state = full();
    let diff = change_all();
    let _: &mut Criterion = c.bench_function("changed_whole_list_of_a_million", |b| {
        b.iter_custom(|iterations| {
            let mut spent = Duration::ZERO;
            for _ in 0..iterations {
                let started = Instant::now();
                bracket_and_apply(&mut state, &diff);
                spent = spent.saturating_add(started.elapsed());
                fill_cache(&mut state);
            }
            spent
        });
    });
}

criterion_group!(
    benches,
    insert_at_0,
    move_far_down,
    lookup_of_a_held_row,
    lookup_of_a_row_not_held,
    answer_a_batch,
    drain_a_slice,
    change_of_a_whole_list
);
criterion_main!(benches);
