// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `zganda-test-startup`: starts the window asking Qt for a widget style that does not exist, so
//! that Breeze is not in force and the start-up check must refuse.
//!
//! Breeze itself cannot be taken away for a test: on macOS and Windows it is linked into the
//! program, and on Linux it lies in Qt's own plugin directory.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use zganda_shell::{StartupPaths, run_asking_for};

/// A name no widget style has.
const NO_SUCH_STYLE: &str = "zganda-no-such-style";

fn main() -> ExitCode {
    run_asking_for(StartupPaths::compiled_in(), NO_SUCH_STYLE)
}
