// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Counts the instructions the store's views thread executes to open a list of ten thousand
//! messages in one mailbox, and to place one changed message in that list.
//!
//! The count comes from Valgrind's Callgrind, so it is the same on every run of the same build,
//! where a wall time varies with the machine's load. The benchmark runs only where Valgrind does,
//! and needs the `gungraun-runner` program of the same version as the `gungraun` library.

#![forbid(unsafe_code)]

use std::fs;
use std::path::Path;

use gungraun::main;

use fixture::{MESSAGES, fill};
use groups::{absorb, open_list};

mod fixture;
mod groups;

/// The directory of the database every benchmark copies, in the directory Cargo keeps for the
/// temporary files of benchmarks.
const TEMPLATE: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/views-instructions");

/// Makes the template again: the fixture's first [`MESSAGES`] messages, all in one mailbox.
///
/// Gungraun runs the main setup once, in a process of its own outside Valgrind, so this work is
/// neither counted nor slowed down.
fn make_template() {
    let template = Path::new(TEMPLATE);
    if template
        .try_exists()
        .expect("the template's directory can be looked for")
    {
        fs::remove_dir_all(template).expect("the last run's template can be removed");
    }
    fill(template, MESSAGES);
}

main!(
    setup = make_template();
    library_benchmark_groups = open_list, absorb
);
