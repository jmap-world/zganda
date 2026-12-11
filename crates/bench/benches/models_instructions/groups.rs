// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The benchmarks and their group. Gungraun's macros make public items with no documentation; in
//! a private module they cannot be reached from outside the binary, so `missing_docs` does not ask
//! for any.
//!
//! Each benchmark takes the list built by its setup, which Gungraun does not count, and returns
//! it, so that dropping a million identifiers is not counted either.

use std::hint::black_box;

use gungraun::{library_benchmark, library_benchmark_group};
use zganda_domain::id::Id;
use zganda_models::list::Lookup;

use crate::fixture::{
    Arrivals, BATCH, Mail, Million, ask_window, bracket_and_apply, drain_into, filled, held,
    insert_at, million, move_back, move_far, remove_at,
};

// A list whose rows from row 1,000 are asked for, and the answer to the asks.
fn asked() -> (Million, Vec<(Id<Mail>, u64)>) {
    let mut state = million();
    let answer = ask_window(&mut state, 1_000);
    (state, answer)
}

// The macro refuses a doc comment on these functions. Each pair of diffs leaves the list as it
// was, so what is counted is the work of one diff of each kind.
#[library_benchmark(setup = million)]
fn bracket_and_apply_insert_at_0(mut state: Million) -> Million {
    bracket_and_apply(&mut state, &insert_at(0));
    bracket_and_apply(&mut state, &remove_at(0));
    state
}

#[library_benchmark(setup = million)]
fn bracket_and_apply_move_far(mut state: Million) -> Million {
    bracket_and_apply(&mut state, &move_far());
    bracket_and_apply(&mut state, &move_back());
    state
}

#[library_benchmark(setup = held)]
fn lookup_hit(mut state: Million) -> Million {
    let (found, ask) = state.lookup(black_box(500_010));
    assert!(matches!(found, Lookup::Loaded(_)), "the row is held");
    let _: bool = black_box(ask);
    state
}

#[library_benchmark(setup = million)]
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
    drain_into(&inbox, &mut state);
    drop(deliverer);
    state
}

// No instruction limit is set yet: a limit comes from the first record of Linux counts, as the
// `parse_instructions` group's does, and sits on the group.
library_benchmark_group!(
    name = item_model_state;
    benchmarks =
        bracket_and_apply_insert_at_0,
        bracket_and_apply_move_far,
        lookup_hit,
        lookup_miss,
        answer_batch_of_64,
        drain_slice_of_64_diffs
);
