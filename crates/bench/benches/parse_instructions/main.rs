// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Counts the instructions `EmailAddress::received` executes on a plain address of the kind a
//! server sends, the same call the `parse` benchmark times.
//!
//! The count comes from Valgrind's Callgrind, so it is the same on every run of the same build,
//! where a wall time varies with the machine's load. The benchmark runs only where Valgrind does,
//! and needs the `gungraun-runner` program of the same version as the `gungraun` library.

#![forbid(unsafe_code)]

use gungraun::main;

use groups::receive_an_address;

mod groups;

main!(library_benchmark_groups = receive_an_address);
