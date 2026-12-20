// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `fixture-db <messages> <path> [--json] [--one-mailbox]`: makes a store in the new directory
//! `path`, loads messages `0..messages` of the fixture's corpus into it, closes it and prints what
//! the load took, as text or, with `--json`, as one JSON object.
//!
//! Built with the `testing` feature it also takes `--indexes-after`, which drops the indexes no
//! key makes before the load and makes them again after it, and `--force-every-commit`, which
//! makes every commit wait for the disk. Both measure what the ordinary load would gain or lose.

use std::env;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use zganda_store::{Store, StoreError, sqlite_version};
use zganda_testkit::store_load::{Filing, LoadError, LoadReport, load_fixture};

/// The name of a store's database file in its directory.
const FILE_NAME: &str = "zganda.sqlite3";

#[cfg(feature = "testing")]
const USAGE: &str = "usage: fixture-db <messages> <path> [--json] [--one-mailbox] \
     [--indexes-after] [--force-every-commit]";

#[cfg(not(feature = "testing"))]
const USAGE: &str = "usage: fixture-db <messages> <path> [--json] [--one-mailbox]";

/// What the command line asks for.
struct Options {
    messages: u64,
    path: PathBuf,
    json: bool,
    filing: Filing,
    indexes_after: bool,
    force_every_commit: bool,
}

/// The options of `arguments`, or none when they are not the ones `USAGE` names.
fn parse(arguments: &[String]) -> Option<Options> {
    let mut options = Options {
        messages: 0,
        path: PathBuf::new(),
        json: false,
        filing: Filing::AsGenerated,
        indexes_after: false,
        force_every_commit: false,
    };
    let mut positional = Vec::new();
    for argument in arguments {
        match argument.as_str() {
            "--json" => options.json = true,
            "--one-mailbox" => options.filing = Filing::OneMailbox,
            "--indexes-after" if cfg!(feature = "testing") => options.indexes_after = true,
            "--force-every-commit" if cfg!(feature = "testing") => {
                options.force_every_commit = true;
            }
            flag if flag.starts_with("--") => return None,
            _ => positional.push(argument),
        }
    }
    let [messages, path] = positional.as_slice() else {
        return None;
    };
    options.messages = messages.parse().ok()?;
    options.path = PathBuf::from(path);
    Some(options)
}

/// The store in `path`, with every commit forced when `options` asks for it.
#[cfg(feature = "testing")]
fn open(path: &Path, options: &Options) -> Result<Store, StoreError> {
    let test_options = zganda_store::TestOptions {
        force_every_commit: options.force_every_commit,
        ..zganda_store::TestOptions::default()
    };
    Store::open_observed(path, test_options).map(|(store, _opened)| store)
}

/// The store in `path`.
#[cfg(not(feature = "testing"))]
fn open(path: &Path, _options: &Options) -> Result<Store, StoreError> {
    Store::open(path).map(|(store, _opened)| store)
}

/// Loads with the indexes dropped, and returns the time it took to make them again.
#[cfg(feature = "testing")]
fn load_indexes_after(
    store: &Store,
    options: &Options,
) -> Result<(LoadReport, Option<Duration>), LoadError> {
    if !options.indexes_after {
        return load_into(store, options).map(|report| (report, None));
    }
    store.drop_secondary_indexes()?;
    let report = load_into(store, options)?;
    let started = Instant::now();
    store.create_secondary_indexes()?;
    Ok((report, Some(started.elapsed())))
}

/// Loads, with every index kept.
#[cfg(not(feature = "testing"))]
fn load_indexes_after(
    store: &Store,
    options: &Options,
) -> Result<(LoadReport, Option<Duration>), LoadError> {
    load_into(store, options).map(|report| (report, None))
}

fn load_into(store: &Store, options: &Options) -> Result<LoadReport, LoadError> {
    load_fixture(store, &options.path, options.filing, options.messages)
}

/// What one run measured.
struct Run {
    report: LoadReport,
    /// The whole load, generating included, without the index build.
    wall: Duration,
    /// The time to make the indexes again, when they were dropped.
    indexes: Option<Duration>,
    /// The length of the database file once the store was closed.
    closed_octets: u64,
}

impl Run {
    /// The time outside the store's calls: generating the messages, mostly.
    const fn rest(&self) -> Duration {
        self.wall
            .saturating_sub(self.report.assign)
            .saturating_sub(self.report.commit)
    }

    fn json(&self, options: &Options) -> serde_json::Value {
        serde_json::json!({
            "messages": self.report.messages,
            "batches": self.report.batches,
            "seconds": {
                "wall": self.wall.as_secs_f64(),
                "assign": self.report.assign.as_secs_f64(),
                "commit": self.report.commit.as_secs_f64(),
                "rest": self.rest().as_secs_f64(),
                "indexes": self.indexes.map(|time| time.as_secs_f64()),
            },
            "octets": {
                "database": self.report.database_octets,
                "log": self.report.log_octets,
                "closed": self.closed_octets,
            },
            "largest_mailbox": self.report.largest_mailbox,
            "one_mailbox": options.filing == Filing::OneMailbox,
            "indexes_after": options.indexes_after,
            "force_every_commit": options.force_every_commit,
            "profile": profile(),
            "sqlite": sqlite_version(),
        })
    }

    fn write_text(&self, out: &mut impl io::Write) -> io::Result<()> {
        let store = self.report.assign.saturating_add(self.report.commit);
        writeln!(out, "messages: {}", self.report.messages)?;
        writeln!(out, "largest mailbox: {}", self.report.largest_mailbox)?;
        writeln!(out, "batches: {}", self.report.batches)?;
        writeln!(out, "wall: {:.3} s", self.wall.as_secs_f64())?;
        writeln!(out, "assign: {:.3} s", self.report.assign.as_secs_f64())?;
        writeln!(out, "commit: {:.3} s", self.report.commit.as_secs_f64())?;
        writeln!(
            out,
            "rest, mostly generating: {:.3} s",
            self.rest().as_secs_f64()
        )?;
        if let Some(indexes) = self.indexes {
            writeln!(out, "indexes made after: {:.3} s", indexes.as_secs_f64())?;
        }
        writeln!(
            out,
            "messages a second, store calls only: {:.0}",
            per_second(self.report.messages, store)
        )?;
        writeln!(out, "database: {} octets", self.report.database_octets)?;
        writeln!(out, "log: {} octets", self.report.log_octets)?;
        writeln!(out, "database once closed: {} octets", self.closed_octets)?;
        writeln!(out, "profile: {}", profile())?;
        writeln!(out, "SQLite: {}", sqlite_version())
    }
}

/// `count` divided by `time` in seconds, or 0 for no time.
fn per_second(count: u64, time: Duration) -> f64 {
    let seconds = time.as_secs_f64();
    // A load holds far fewer than 2^32 messages, which an `f64` holds exactly.
    let exact = f64::from(u32::try_from(count).unwrap_or(u32::MAX));
    if seconds > 0.0 { exact / seconds } else { 0.0 }
}

/// The build profile, which the times depend on.
const fn profile() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

/// Makes the store, loads it and closes it.
fn run(options: &Options) -> Result<Run, String> {
    match fs::symlink_metadata(&options.path) {
        Ok(_) => return Err(format!("{} exists", options.path.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{}: {error}", options.path.display())),
    }
    let store = open(&options.path, options).map_err(|error| error.to_string())?;
    let started = Instant::now();
    let (report, indexes) =
        load_indexes_after(&store, options).map_err(|error| error.to_string())?;
    // The index build is reported on its own, so the rest of the time is the load's alone.
    let wall = started
        .elapsed()
        .saturating_sub(indexes.unwrap_or_default());
    store.close().map_err(|error| error.to_string())?;
    let closed_octets =
        fs::metadata(options.path.join(FILE_NAME)).map_or(0, |metadata| metadata.len());
    Ok(Run {
        report,
        wall,
        indexes,
        closed_octets,
    })
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let Some(options) = parse(&arguments) else {
        // A failed write to standard error leaves nothing more to report.
        drop(writeln!(io::stderr(), "{USAGE}"));
        return ExitCode::from(2);
    };
    match run(&options) {
        Ok(measured) => {
            let mut out = io::stdout().lock();
            let written = if options.json {
                writeln!(out, "{}", measured.json(&options))
            } else {
                measured.write_text(&mut out)
            };
            if written.is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            drop(writeln!(io::stderr(), "fixture-db: {error}"));
            ExitCode::FAILURE
        }
    }
}
