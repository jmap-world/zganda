// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `seed-mail <dir> <seed> <start> <end>`: writes generated messages `start..end` of the corpus
//! of `seed` and their `records.jsonl` into the directory `dir`, made when missing.

use std::env;
use std::ffi::OsString;
use std::io::{self, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

use zganda_testkit::seed_mail::write;

const USAGE: &str = "usage: seed-mail <dir> <seed> <start> <end>";

/// The four arguments, or `None` when there are not four or a number is not one.
fn parse(arguments: &[OsString]) -> Option<(PathBuf, u64, u64, u64)> {
    let [dir, seed, start, end] = arguments else {
        return None;
    };
    let number = |text: &OsString| text.to_str()?.parse::<u64>().ok();
    Some((
        PathBuf::from(dir),
        number(seed)?,
        number(start)?,
        number(end)?,
    ))
}

fn main() -> ExitCode {
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let Some((dir, seed, start, end)) = parse(&arguments) else {
        // A failed write to standard error leaves nothing more to report.
        drop(writeln!(io::stderr(), "{USAGE}"));
        return ExitCode::from(2);
    };
    match write(&dir, seed, start..end) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            drop(writeln!(io::stderr(), "seed-mail: {error}"));
            ExitCode::FAILURE
        }
    }
}
