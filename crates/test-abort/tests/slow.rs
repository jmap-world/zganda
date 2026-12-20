// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The slow group's test of how a panic ends a program: `zganda-test-abort` is run in each mode
//! and must die of `SIGABRT` after its own panic. It needs no display: the program's application
//! object is a `QCoreApplication`, which loads no platform plugin.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::{Command, Output};

    const TEST_ABORT: &str = env!("CARGO_BIN_EXE_zganda-test-abort");

    /// The signal `abort` raises: `SIGABRT`, 6 on Linux and on macOS alike.
    const SIGABRT: i32 = 6;

    /// Both streams of a finished program, for a failed assertion's message.
    fn streams(output: &Output) -> String {
        format!(
            "stdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    /// Each mode, and the message its panic prints: an abort with no such message (a `qFatal`,
    /// a Qt assertion, `std::terminate`) is not the panic's.
    const MODES: [(&str, &str); 4] = [
        (
            "invokable",
            "zganda-test-abort: a panic in an invokable called from QML",
        ),
        (
            "queued",
            "zganda-test-abort: a panic in a closure queued to the GUI thread",
        ),
        (
            "thread",
            "zganda-test-abort: a panic on a thread Rust spawned",
        ),
        (
            "from-cpp",
            "zganda-test-abort: a panic in Rust called from the shim's C++",
        ),
    ];

    /// Unit tests cannot show this: Cargo builds them to unwind whatever the profile says. The
    /// program is built with the workspace's profiles, `panic = "abort"` among them, and must
    /// die of `SIGABRT` after its own panic wherever the panic happens.
    /// Only `thread` would survive unwinding; cxx aborts on the other three whatever the
    /// profile says.
    #[test]
    fn panic_aborts_in_each_place() {
        let mut wrong = Vec::new();
        for (mode, message) in MODES {
            let output = Command::new(TEST_ABORT).arg(mode).output().unwrap();
            let panicked = String::from_utf8_lossy(&output.stderr).contains(message);
            if output.status.signal() != Some(SIGABRT) || !panicked {
                wrong.push(format!(
                    "{mode}: {}, panic message {}; {}",
                    output.status,
                    if panicked { "seen" } else { "missing" },
                    streams(&output)
                ));
            }
        }
        assert!(wrong.is_empty(), "not aborted by the panic: {wrong:#?}");
    }
}
