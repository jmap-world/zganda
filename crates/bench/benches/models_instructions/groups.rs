// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The benchmarks and their group. Gungraun's macros make public items with no documentation; in
//! a private module they cannot be reached from outside the binary, so `missing_docs` does not ask
//! for any.
//!
//! Each benchmark takes the list built by its setup, which Gungraun does not count, and returns
//! it, so that dropping a million identifiers is not counted either.

use std::hint::black_box;

use gungraun::{
    Callgrind, EventKind, LibraryBenchmarkConfig, library_benchmark, library_benchmark_group,
};
use zganda_domain::diff::ListDiff;
use zganda_domain::id::Id;
use zganda_models::delivery::DRAIN_SLICE;
use zganda_models::list::{ASKED_MOST, Lookup};

use crate::fixture::{
    Arrivals, BATCH, Mail, Million, ask_window, bracket_and_apply, change_all, drain_into, filled,
    full, held, insert_at, million, move_back, move_far, remove_at,
};

// A list whose rows from row 1,000 are asked for, and the answer to the asks.
fn asked() -> (Million, Vec<(Id<Mail>, u64)>) {
    let mut state = million();
    let answer = ask_window(&mut state, 1_000);
    (state, answer)
}

// A list and the diffs to apply to it, built in setup so that only their application is counted.
type Diffs = (Million, [ListDiff<Mail>; 2]);

fn inserting() -> Diffs {
    (million(), [insert_at(0), remove_at(0)])
}

fn moving() -> Diffs {
    (million(), [move_far(), move_back()])
}

// The macro refuses a doc comment on these functions. Each pair of diffs leaves the list as it
// was, so what is counted is the work of one diff of each kind.
#[library_benchmark(setup = inserting)]
fn bracket_and_apply_insert_at_0((mut state, diffs): Diffs) -> Million {
    for diff in &diffs {
        bracket_and_apply(&mut state, diff);
    }
    state
}

#[library_benchmark(setup = moving)]
fn bracket_and_apply_move_far((mut state, diffs): Diffs) -> Million {
    for diff in &diffs {
        bracket_and_apply(&mut state, diff);
    }
    state
}

#[library_benchmark(setup = held)]
fn lookup_hit(mut state: Million) -> Million {
    let (found, ask) = state.lookup(black_box(500_010));
    assert!(matches!(found, Lookup::Loaded(_)), "the row is held");
    let _: bool = black_box(ask);
    state
}

// A list whose ask set is full, with no request scheduled: a row looked up now is a first ask that
// also drops the oldest ask, as in a long scroll.
fn asks_full() -> Million {
    let mut state = million();
    for at in (100_000..).take(ASKED_MOST.get()) {
        let (found, _): (Lookup<'_, u64>, bool) = state.lookup(at);
        let _: &Lookup<'_, u64> = black_box(&found);
    }
    drop(black_box(state.take_request()));
    state
}

// The first ask for a row not held, which is what a delegate newly shown does, with the ask set
// full. The `lookup_miss` wall-time benchmark measures the same path.
#[library_benchmark(setup = asks_full)]
fn lookup_miss(mut state: Million) -> Million {
    let (found, ask) = state.lookup(black_box(750_000));
    assert!(matches!(found, Lookup::Placeholder), "the row is not held");
    let _: bool = black_box(ask);
    state
}

#[library_benchmark(setup = asked)]
fn answer_batch_of_64((mut state, answer): (Million, Vec<(Id<Mail>, u64)>)) -> Million {
    assert_eq!(
        answer.len(),
        usize::try_from(BATCH).expect("64 fits usize"),
        "a full batch"
    );
    drop(black_box(state.answer(black_box(answer))));
    state
}

// The list is built here and not in `filled`, so that both come from setup functions of no
// arguments.
fn fresh() -> (Million, Arrivals) {
    (million(), filled())
}

#[library_benchmark(setup = fresh)]
fn drain_slice_of_64_diffs((mut state, (deliverer, inbox)): (Million, Arrivals)) -> Million {
    const {
        assert!(
            DRAIN_SLICE == 64,
            "the benchmark is named for a slice of 64"
        );
    };
    drain_into(&inbox, &mut state);
    drop(deliverer);
    state
}

fn full_and_changing() -> (Million, ListDiff<Mail>) {
    (full(), change_all())
}

#[library_benchmark(setup = full_and_changing)]
fn changed_whole_list_of_a_million((mut state, diff): (Million, ListDiff<Mail>)) -> Million {
    bracket_and_apply(&mut state, &diff);
    state
}

// Each limit is the count measured on Linux arm64 (the same on every run of one build), plus
// about 10 %; Gungraun fails the run when a count passes its limit. A new compiler release or
// another architecture may move the counts: then measure again and set the limits the same way.
// The counts differ by six orders of magnitude, so each benchmark has a group of its own and a
// limit of its own. A limit sits on a group: written on the function, the configuration becomes
// generated code that the crate's lints reject.
library_benchmark_group!(
    name = apply_insert;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 3_300_000)]));
    benchmarks = bracket_and_apply_insert_at_0
);

library_benchmark_group!(
    name = apply_move;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 2_350_000)]));
    benchmarks = bracket_and_apply_move_far
);

library_benchmark_group!(
    name = look_up_held;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 100)]));
    benchmarks = lookup_hit
);

library_benchmark_group!(
    name = look_up_missing;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 12_000)]));
    benchmarks = lookup_miss
);

library_benchmark_group!(
    name = answer;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 98_000)]));
    benchmarks = answer_batch_of_64
);

library_benchmark_group!(
    name = drain;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 53_000_000)]));
    benchmarks = drain_slice_of_64_diffs
);

library_benchmark_group!(
    name = change_whole;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 50_000_000)]));
    benchmarks = changed_whole_list_of_a_million
);
