// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The benchmark and its group. Gungraun's macros make public items with no documentation; in a
//! private module they cannot be reached from outside the binary, so `missing_docs` does not ask
//! for any.

use std::hint::black_box;

use gungraun::{library_benchmark, library_benchmark_group};
use zganda_domain::{PlaceholderCount, PlaceholderError};

#[library_benchmark]
fn parse_a_ten_digit_count() -> Result<PlaceholderCount, PlaceholderError> {
    black_box(PlaceholderCount::parse(black_box("4294967295")))
}

library_benchmark_group!(name = parse, benchmarks = [parse_a_ten_digit_count]);
