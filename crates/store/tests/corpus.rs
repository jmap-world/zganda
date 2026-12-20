// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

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
