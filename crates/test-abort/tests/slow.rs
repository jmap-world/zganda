// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The slow group's test of how a panic ends a program (spec §9.6): `zganda-test-abort` is run
//! in each mode on Qt's `offscreen` platform and must die of `SIGABRT`.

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

    /// Unit tests cannot show this: Cargo builds them to unwind whatever the profile says
    /// (spec §9.6). The program is built with the workspace's profiles, `panic = "abort"`
    /// among them, and must die of `SIGABRT` wherever the panic happens.
    #[test]
    fn panic_aborts_in_each_place() {
        let mut survived = Vec::new();
        for mode in ["invokable", "queued", "thread", "from-cpp"] {
            let output = Command::new(TEST_ABORT)
                .arg(mode)
                .env("QT_QPA_PLATFORM", "offscreen")
                .output()
                .unwrap();
            if output.status.signal() != Some(SIGABRT) {
                survived.push(format!("{mode}: {}; {}", output.status, streams(&output)));
            }
        }
        assert!(survived.is_empty(), "not aborted: {survived:#?}");
    }
}
