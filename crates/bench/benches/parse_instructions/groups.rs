// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The benchmark and its group. Gungraun's macros make public items with no documentation; in a
//! private module they cannot be reached from outside the binary, so `missing_docs` does not ask
//! for any.

use std::hint::black_box;

use gungraun::{
    Callgrind, EventKind, LibraryBenchmarkConfig, library_benchmark, library_benchmark_group,
};
use zganda_domain::{PlaceholderCount, PlaceholderError};

#[library_benchmark]
fn parse_a_ten_digit_count() -> Result<PlaceholderCount, PlaceholderError> {
    black_box(PlaceholderCount::parse(black_box("4294967295")))
}

// The limit is the count measured on Linux arm64 (149 instructions, the same on every run of one
// build), plus about 10 %; Gungraun fails the run when the count passes it. A new compiler
// release or another architecture may move the count: then measure again and set the limit the
// same way. The limit sits on the group, which holds this one benchmark: written on the function,
// the configuration becomes generated code that the crate's lints reject.
library_benchmark_group!(
    name = parse;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 164)]));
    benchmarks = parse_a_ten_digit_count
);
