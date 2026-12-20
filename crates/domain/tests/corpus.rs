// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Replays every saved input of each of the domain's fuzz targets through the check the target
//! itself runs, one test per file.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use zganda_testkit::files;

/// The check a fuzz target runs on one input, which panics on a failure.
type Check = fn(&[u8]);

/// Each fuzz target of the domain, and its check.
const TARGETS: [(&str, Check); 3] = [
    ("domain_name", zganda_domain::domain_name::fuzz_one),
    ("email_address", zganda_domain::address::fuzz_one),
    ("keyword", zganda_domain::keyword::fuzz_one),
];

fn main() -> ExitCode {
    let fuzz = files::repository_root().join("fuzz");
    // Every target has files of the same names, such as `seeds::empty`, so each trial is marked
    // with its target, which a filter matches too.
    let trials = TARGETS
        .into_iter()
        .flat_map(|(target, check)| {
            files::fuzz_trials(&fuzz, target, check)
                .into_iter()
                .map(move |trial| trial.with_kind(target))
        })
        .collect();
    files::run(trials)
}
