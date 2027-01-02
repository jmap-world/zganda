// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the program's events become: messages of Qt's and lines of the log file.
//!
//! The sinks are set once for a process, and what Qt writes goes to standard error. So each trial
//! runs this program again, as a child that does the work and whose standard error the trial
//! reads.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::process::Command;

use libtest_mimic::Trial;
use zganda_app::ViewFailure;
use zganda_runtime::log::{Log, directory, open};
use zganda_shell::log::install;

/// Set in the environment of a child, to a directory the child may use.
const CHILD: &str = "ZGANDA_TEST_LOG_CHILD";

/// The trials of the log.
pub fn trials() -> Vec<Trial> {
    vec![
        super::trial(
            "log::a_warning_reaches_qts_output",
            a_warning_reaches_qts_output,
        ),
        super::trial(
            "log::a_row_that_cannot_be_read_is_logged_once_for_its_view",
            a_row_that_cannot_be_read_is_logged_once_for_its_view,
        ),
    ]
}

/// The directory given to this process, when it is a child of a trial.
fn given() -> Option<OsString> {
    env::var_os(CHILD)
}

/// Whether this process is a child of a trial, which sets its own sinks.
#[must_use]
pub fn is_child() -> bool {
    given().is_some()
}

/// Runs the trial `name` in a child given `data`, and returns what it wrote to standard error: each
/// message of Qt's as its category, its type and its text.
fn stderr_of(name: &str, data: &std::path::Path) -> String {
    let output = Command::new(env::current_exe().expect("this program has a path"))
        .args(["--exact", name])
        .env(CHILD, data)
        // No trial writes to the home directory of whoever runs it.
        .env("HOME", data)
        .env("XDG_DATA_HOME", data.join("share"))
        .env("XDG_CONFIG_HOME", data.join("config"))
        // On Windows, and where Qt was built for the journal or syslog, Qt writes to the system's
        // log alone when standard error is no terminal.
        .env("QT_FORCE_STDERR_LOGGING", "1")
        .env("QT_MESSAGE_PATTERN", "%{category} %{type} %{message}")
        .output()
        .expect("this program starts");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "the child failed:\n{stderr}");
    stderr
}

/// Each event of `INFO` or above is a message of Qt's in the category `zganda`, of the type its
/// level gives, and a line of the log file. A line break in a value starts no second line of
/// either.
fn a_warning_reaches_qts_output() {
    if let Some(data) = given() {
        let log = open(data.as_ref()).expect("a log opens in a new directory");
        install(Some(Log::layer(&log)));
        tracing::warn!(code = ViewFailure::Store.name(), "view failed");
        tracing::error!(code = "DataUnreadable", "start failed");
        tracing::info!(version = "1.2.3", "started");
        tracing::debug!("finer than either sink takes");
        tracing::warn!(folder = "one\ntwo", "forged");
        return;
    }
    let data = tempfile::tempdir().expect("a temporary directory");
    let stderr = stderr_of("log::a_warning_reaches_qts_output", data.path());
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [
            "zganda warning view failed code=ListUnreadable",
            "zganda critical start failed code=DataUnreadable",
            "zganda info started version=1.2.3",
            "zganda warning forged folder=one\\ntwo",
        ],
        "Qt is given one message for each event"
    );
    let file = fs::read_to_string(directory(data.path()).join("zganda.log"))
        .expect("the log file is there");
    let said: Vec<&str> = file
        .lines()
        .map(|line| line.split_once(' ').expect("a line begins with its time").1)
        .collect();
    assert_eq!(
        said,
        [
            "WARN item_models::log view failed code=ListUnreadable",
            "ERROR item_models::log start failed code=DataUnreadable",
            "INFO item_models::log started version=1.2.3",
            "WARN item_models::log forged folder=one\\ntwo",
        ],
        "the file is given one line for each event"
    );
}

/// Several damaged rows of one view are one warning, which names the view; the next view the list
/// is attached to warns again.
fn a_row_that_cannot_be_read_is_logged_once_for_its_view() {
    if given().is_some() {
        install(None);
        super::message_list::damaged_rows_of_two_views();
        return;
    }
    let data = tempfile::tempdir().expect("a temporary directory");
    let stderr = stderr_of(
        "log::a_row_that_cannot_be_read_is_logged_once_for_its_view",
        data.path(),
    );
    let warnings: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with("zganda "))
        .collect();
    assert_eq!(
        warnings,
        [
            "zganda warning row unreadable view=1",
            "zganda warning row unreadable view=2",
        ],
        "{stderr}"
    );
}
