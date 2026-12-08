// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Times `PlaceholderCount::parse` on the longest count that fits in a `u32`.

#![forbid(unsafe_code)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use zganda_domain::PlaceholderCount;

fn parse_a_ten_digit_count(c: &mut Criterion) {
    let _: &mut Criterion = c.bench_function("parse_a_ten_digit_count", |b| {
        b.iter(|| PlaceholderCount::parse(black_box("4294967295")));
    });
}

criterion_group!(benches, parse_a_ten_digit_count);
criterion_main!(benches);
