// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `zganda-test-startup`: starts the window with an empty directory as its only plugin path,
//! so that the Breeze style cannot load and the start-up check must refuse.
//!
//! The style can be missing only where it is a plugin on disk, which is Linux. On macOS and
//! Windows it is linked into the program: there this program says so and fails, and no test
//! runs it.

#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    use std::io::Write as _;
    // Nothing is left to do if standard error is closed.
    writeln!(
        std::io::stderr().lock(),
        "zganda-test-startup: the style is linked into the program on this system"
    )
    .unwrap_or_default();
    ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use zganda_shell::{StartupPaths, run};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let empty = std::env::temp_dir().join(format!(
        "zganda-test-startup-{}-{nanos}",
        std::process::id()
    ));
    if let Err(error) = fs::create_dir_all(&empty) {
        // Nothing is left to do if standard error is closed too.
        use std::io::Write as _;
        writeln!(
            std::io::stderr().lock(),
            "zganda-test-startup: cannot create {}: {error}",
            empty.display()
        )
        .unwrap_or_default();
        return ExitCode::FAILURE;
    }
    let status = run(StartupPaths {
        plugin_paths: vec![empty.clone()],
        ..StartupPaths::compiled_in()
    });
    // The directory is this program's own and empty; a failure to remove it leaves litter
    // in the temporary directory, nothing worse.
    fs::remove_dir(&empty).unwrap_or_default();
    status
}
