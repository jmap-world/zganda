// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The slow group's tests of the window: the press under Qt Quick Test, the engine's refusal of
//! the network, the start-up check, and the stop without the helper. Each runs a program of this crate on Qt's `offscreen`
//! platform; `just test-slow` builds the workspace's binaries first, `zganda-render` among them,
//! which the window's runtime starts.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::ErrorKind;
    use std::net::TcpListener;
    use std::process::{Command, Output, Stdio};
    use std::thread;
    use std::time::{Duration, Instant};

    const WINDOW: &str = env!("CARGO_BIN_EXE_zganda");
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

    /// How long the window is given to stop without its helper. It stops before Qt starts, so a
    /// program still running after this has opened its window instead.
    const STOP_WATCH: Duration = Duration::from_secs(30);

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

    #[test]
    fn stops_without_its_helper() {
        // A copy of the window alone in a directory of its own has no helper beside it. Its
        // libraries, plugins and QML are found by absolute paths, so the copy starts as the
        // original does.
        let dir = std::env::temp_dir().join(format!("zganda-shell-slow-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let alone = dir.join("zganda");
        let _: u64 = fs::copy(WINDOW, &alone).unwrap();
        let mut child = program(&alone.to_string_lossy())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let began = Instant::now();
        while child.try_wait().unwrap().is_none() && began.elapsed() < STOP_WATCH {
            thread::sleep(Duration::from_millis(50));
        }
        let still_running = child.try_wait().unwrap().is_none();
        if still_running {
            child.kill().unwrap();
        }
        let output = child.wait_with_output().unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert!(
            !still_running,
            "the window still ran after {STOP_WATCH:?}; {}",
            streams(&output)
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        let helper = dir.join(format!("zganda-render{}", std::env::consts::EXE_SUFFIX));
        assert_eq!(output.status.code(), Some(1_i32), "{}", streams(&output));
        assert!(!stderr.contains("panicked"), "{}", streams(&output));
        assert_eq!(stderr.lines().count(), 1, "{}", streams(&output));
        assert!(
            stderr.contains(&*helper.to_string_lossy()),
            "stderr does not name {}; {}",
            helper.display(),
            streams(&output)
        );
    }
}
