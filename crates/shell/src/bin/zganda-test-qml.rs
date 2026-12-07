// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! `zganda-test-qml`: Qt Quick Test over `tests/qml`, with the engine set up as the window's
//! is, the refusing network factory included (spec §13). Its arguments are Qt Quick Test's
//! (`-input tests/qml/tst_window.qml`). When `ZGANDA_TEST_PORT` is set, the application object
//! is also given `--zganda-test-port=<port>`, which `tst_network.qml` reads from
//! `Qt.application.arguments`; Qt Quick Test, which refuses options it does not know, never sees
//! it.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use zganda_shell::{StartupPaths, run_quick_tests};

fn main() -> ExitCode {
    let mut application_arguments: Vec<OsString> = std::env::args_os().collect();
    if let Some(port) = std::env::var_os("ZGANDA_TEST_PORT") {
        let mut argument = OsString::from("--zganda-test-port=");
        argument.push(port);
        application_arguments.push(argument);
    }
    let source_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/qml");
    run_quick_tests(
        &StartupPaths::compiled_in(),
        application_arguments,
        &source_dir,
    )
}
