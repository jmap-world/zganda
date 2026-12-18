// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Replays every saved input of the store's fuzz target through the check the target itself
//! runs, one test per file.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use zganda_testkit::files;

fn main() -> ExitCode {
    let fuzz = files::repository_root().join("fuzz");
    files::run(files::fuzz_trials(
        &fuzz,
        "stored_json",
        zganda_store::fuzz_one,
    ))
}
