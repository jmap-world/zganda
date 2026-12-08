// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The slow group's tests of the window (spec §13.2): the press under Qt Quick Test, the engine's
//! refusal of the network, and the start-up check. Each runs a program of this crate on Qt's
//! `offscreen` platform; `just test-slow` builds the workspace's binaries first, `zganda-render`
//! among them, which the window's runtime starts.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;
    use std::net::TcpListener;
    use std::process::{Command, Output, Stdio};
    use std::thread;
    use std::time::{Duration, Instant};

    const TEST_QML: &str = env!("CARGO_BIN_EXE_zganda-test-qml");
    const TEST_STARTUP: &str = env!("CARGO_BIN_EXE_zganda-test-startup");

    /// How long the engine is watched for a connection: the time `tst_network.qml` gives
    /// each request to fail.
    const NETWORK_WATCH: Duration = Duration::from_secs(2);

    /// A program of this crate, on the `offscreen` platform, run from the crate's directory so
    /// that `-input tests/qml/…` resolves.
    fn program(path: &str) -> Command {
        let mut command = Command::new(path);
        let _: &mut Command = command
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env("QT_QPA_PLATFORM", "offscreen");
        command
    }

    /// Both streams of a finished program, for a failed assertion's message.
    fn streams(output: &Output) -> String {
        format!(
            "stdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    #[test]
    fn the_window_shows_both_answers() {
        let output = program(TEST_QML)
            .args(["-input", "tests/qml/tst_window.qml"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0_i32), "{}", streams(&output));
    }

    #[test]
    fn the_engine_has_no_network() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let child = program(TEST_QML)
            .args(["-input", "tests/qml/tst_network.qml"])
            .env("ZGANDA_TEST_PORT", port.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // The listener is watched for the watch period from the program's start, then once
        // more after it ends: a connection the kernel completed stays queued until accepted.
        let began = Instant::now();
        let mut connections = 0_u32;
        let mut failures = Vec::new();
        let mut watch = || match listener.accept() {
            Ok(_connection) => connections = connections.saturating_add(1),
            Err(error) if error.kind() == ErrorKind::WouldBlock => {}
            Err(error) => failures.push(error.to_string()),
        };
        while began.elapsed() < NETWORK_WATCH {
            watch();
            thread::sleep(Duration::from_millis(20));
        }
        let output = child.wait_with_output().unwrap();
        watch();
        assert!(failures.is_empty(), "the listener failed: {failures:?}");
        assert_eq!(connections, 0, "the engine connected; {}", streams(&output));
        assert_eq!(output.status.code(), Some(0_i32), "{}", streams(&output));
    }

    #[test]
    fn refuses_to_start_without_breeze() {
        let output = program(TEST_STARTUP).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1_i32), "{}", streams(&output));
        assert!(
            stderr.contains("the Breeze style is not in force"),
            "{}",
            streams(&output)
        );
    }
}
