// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One test per file: the saved inputs of the WARC reader's fuzz target, replayed, and each
//! recorded exchange under `servers/exchanges/<protocol>/`, read and checked.

#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use zganda_testkit::files::{self, Directory, Presence};
use zganda_testkit::register::check_recording;
use zganda_testkit::warc;

/// A recording must read as WARC and pass every check of a recording: its `warcinfo`, no
/// credential but the placeholder, and no address outside the reserved domains.
fn recording(bytes: &[u8]) {
    let problems = check_recording(bytes);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The trial name and path of each protocol's directory of the corpus, in the order of the names.
/// A corpus with no such directory, or none at all, gives one entry for the corpus itself, so that
/// a corpus deleted by mistake fails rather than passing with no trial.
fn corpus_directories(corpus: &Path) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = fs::read_dir(corpus)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter_map(|path| {
            let protocol = path.file_name()?.to_str()?.to_owned();
            Some((format!("exchanges-{protocol}"), path))
        })
        .collect();
    found.sort();
    if found.is_empty() {
        found.push(("exchanges".to_owned(), corpus.to_path_buf()));
    }
    found
}

fn main() -> ExitCode {
    let root = files::repository_root();
    let named = corpus_directories(&root.join("servers").join("exchanges"));
    let directories: Vec<Directory<'_>> = named
        .iter()
        .map(|(name, path)| Directory {
            name,
            path,
            presence: Presence::Required,
            check: recording,
        })
        .collect();
    let mut trials = files::fuzz_trials(&root.join("fuzz"), "warc_records", warc::fuzz_one);
    trials.extend(files::trials(&directories));
    files::run(trials)
}
