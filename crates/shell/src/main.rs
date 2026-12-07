// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! `zganda`, the window.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use zganda_shell::{StartupPaths, run};

fn main() -> ExitCode {
    run(StartupPaths::compiled_in())
}
