// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One test per file of a directory, so that a failure names the file that caused it.
//!
//! A test target that uses this module sets `harness = false` in its manifest and returns
//! [`run`] from its `main`. Each file becomes a trial named `<name>::<file name>`, in the order
//! of the file names, and the file is read when its trial runs, not when the trials are listed.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::ExitCode;

use libtest_mimic::{Arguments, Failed, Trial};

/// Whether a directory must hold at least one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// The directory must exist and hold a file. A directory that is missing, cannot be read or
    /// holds no file is a failing trial, so that a corpus deleted by mistake is not a silent pass.
    Required,
    /// The directory may be missing, or empty. A directory that exists but cannot be read still
    /// fails.
    Optional,
}

/// A directory whose every file is handed to one check.
#[derive(Debug)]
pub struct Directory<'a> {
    /// The first part of each trial's name.
    pub name: &'a str,
    /// Where the files are.
    pub path: &'a Path,
    /// Whether the directory must hold a file.
    pub presence: Presence,
    /// Takes the bytes of one file and panics on a failure, as a fuzz target does.
    pub check: fn(&[u8]),
}

/// One trial per file of each directory, in the order given and, within a directory, in the order
/// of the file names.
///
/// A required directory that is missing, cannot be read or holds no file gives one failing
/// trial, `<name>::files`, naming the path and the reason. An optional directory that is missing
/// or empty gives no trial. An entry that is not a file is a failing trial named for it.
#[must_use]
pub fn trials(directories: &[Directory<'_>]) -> Vec<Trial> {
    directories.iter().flat_map(directory_trials).collect()
}

/// Runs the trials as the command line asks, as a test target's `main` does.
pub fn run(trials: Vec<Trial>) -> ExitCode {
    libtest_mimic::run(&Arguments::from_args(), trials).exit_code()
}

/// Replays a fuzz target's inputs through the check the target runs, from the repository's
/// `fuzz/` directory, as a test target's `main` does. The trials are those of [`fuzz_trials`].
pub fn fuzz_replay(target: &str, check: fn(&[u8])) -> ExitCode {
    run(fuzz_trials(&repository_root().join("fuzz"), target, check))
}

/// One trial per saved input of a fuzz target, under `fuzz`, the fuzz crate's directory.
///
/// The seeds written by hand, `seeds/<target>/`, must hold a file. The inputs the fuzzer found
/// and a person kept, `corpus/<target>/`, and the inputs that once made the target fail,
/// `regressions/<target>/`, are replayed when their directories exist: a target that has found
/// nothing yet has neither.
#[must_use]
pub fn fuzz_trials(fuzz: &Path, target: &str, check: fn(&[u8])) -> Vec<Trial> {
    let seeds = fuzz.join("seeds").join(target);
    let corpus = fuzz.join("corpus").join(target);
    let regressions = fuzz.join("regressions").join(target);
    trials(&[
        Directory {
            name: "seeds",
            path: &seeds,
            presence: Presence::Required,
            check,
        },
        Directory {
            name: "corpus",
            path: &corpus,
            presence: Presence::Optional,
            check,
        },
        Directory {
            name: "regressions",
            path: &regressions,
            presence: Presence::Optional,
            check,
        },
    ])
}

/// The repository's root, found from this crate's own directory, so that the result does not
/// depend on which crate's test calls it or on the directory the test runs in.
///
/// # Panics
///
/// When this crate is not two directories below the root, which only moving the crate causes.
#[must_use]
pub fn repository_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("this crate lives two directories below the repository's root")
}

fn directory_trials(directory: &Directory<'_>) -> Vec<Trial> {
    let names = match file_names(directory.path) {
        Ok(names) => names,
        Err(error)
            if error.kind() == ErrorKind::NotFound && directory.presence == Presence::Optional =>
        {
            return Vec::new();
        }
        Err(error) => {
            return vec![refusal(
                directory,
                format!("{} cannot be read: {error}", directory.path.display()),
            )];
        }
    };
    if names.is_empty() && directory.presence == Presence::Required {
        return vec![refusal(
            directory,
            format!("{} holds no file", directory.path.display()),
        )];
    }
    names
        .into_iter()
        .map(|file_name| {
            let name = format!("{}::{}", directory.name, file_name.to_string_lossy());
            let path = directory.path.join(file_name);
            let check = directory.check;
            Trial::test(name, move || replay(&path, check))
        })
        .collect()
}

/// The names of the directory's entries, sorted, so that the trials come in the same order on
/// every platform and file system.
fn file_names(path: &Path) -> std::io::Result<Vec<OsString>> {
    let mut names = fs::read_dir(path)?
        .map(|entry| entry.map(|found| found.file_name()))
        .collect::<std::io::Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

/// Reads one file and hands its bytes to the check. Anything but a file, such as a directory
/// left in the corpus, fails, so that no entry is skipped without a word.
fn replay(path: &Path, check: fn(&[u8])) -> Result<(), Failed> {
    let metadata = fs::metadata(path)
        .map_err(|error| format!("{} cannot be read: {error}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("{} is not a file", path.display()).into());
    }
    let bytes =
        fs::read(path).map_err(|error| format!("{} cannot be read: {error}", path.display()))?;
    check(&bytes);
    Ok(())
}

/// A trial that fails with the reason a directory gave no trial of its own.
fn refusal(directory: &Directory<'_>, reason: String) -> Trial {
    Trial::test(format!("{}::files", directory.name), move || {
        Err(reason.into())
    })
}
