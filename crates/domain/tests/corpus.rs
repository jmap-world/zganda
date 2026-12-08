// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Replays every input of the `placeholder_count` fuzz target through the check the target
//! itself runs, one test per file.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    zganda_testkit::files::fuzz_replay("placeholder_count", zganda_domain::fuzz_one)
}
