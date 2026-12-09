// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Replays the saved inputs of the WARC reader's fuzz target, one test per file.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    zganda_testkit::files::fuzz_replay("warc_records", zganda_testkit::warc::fuzz_one)
}
