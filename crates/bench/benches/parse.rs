// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Times `EmailAddress::received` on a plain address of the kind a server sends.

#![forbid(unsafe_code)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use zganda_domain::address::EmailAddress;

fn receive_an_address(c: &mut Criterion) {
    let _: &mut Criterion = c.bench_function("receive_an_address", |b| {
        b.iter(|| EmailAddress::received(black_box(b"first.last@mail.example.com")));
    });
}

criterion_group!(benches, receive_an_address);
criterion_main!(benches);
