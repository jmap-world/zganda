// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `zganda`, the window.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use zganda_shell::{StartupPaths, run};

fn main() -> ExitCode {
    run(StartupPaths::compiled_in())
}
