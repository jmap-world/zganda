// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Counts the instructions the pure state of an item model executes on a list of a million rows,
//! for the same operations the `models` benchmark times.
//!
//! The count comes from Valgrind's Callgrind, so it is the same on every run of the same build,
//! where a wall time varies with the machine's load. The benchmark runs only where Valgrind does,
//! and needs the `gungraun-runner` program of the same version as the `gungraun` library.

#![forbid(unsafe_code)]

use gungraun::main;

use groups::{
    answer, apply_insert, apply_move, change_whole, drain, look_up_held, look_up_missing,
};

pub mod fixture;
mod groups;

main!(
    library_benchmark_groups = apply_insert,
    apply_move,
    look_up_held,
    look_up_missing,
    answer,
    drain,
    change_whole
);
