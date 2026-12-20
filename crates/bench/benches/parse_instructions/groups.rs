// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The benchmark and its group. Gungraun's macros make public items with no documentation; in a
//! private module they cannot be reached from outside the binary, so `missing_docs` does not ask
//! for any.

use std::hint::black_box;

use gungraun::{
    Callgrind, EventKind, LibraryBenchmarkConfig, library_benchmark, library_benchmark_group,
};
use zganda_domain::address::{AddressError, EmailAddress};
use zganda_domain::parsed::Parsed;
use zganda_domain::problems::Problems;

// Reads a plain address, as a server sends it. The macro refuses a doc comment on this function.
#[library_benchmark]
fn receive_one_address() -> Result<Parsed<EmailAddress>, Problems<AddressError>> {
    black_box(EmailAddress::received(black_box(
        b"first.last@mail.example.com",
    )))
}

// The limit is the count measured on Linux arm64 (2,092 instructions, the same on every run of one
// build), plus about 10 %; Gungraun fails the run when the count passes it. A new compiler
// release or another architecture may move the count: then measure again and set the limit the
// same way. The limit sits on the group, which holds this one benchmark: written on the function,
// the configuration becomes generated code that the crate's lints reject.
library_benchmark_group!(
    name = receive_an_address;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 2_300)]));
    benchmarks = receive_one_address
);
