// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The slow group's tests of the command line: its output, its exit on a closed standard
//! output and without its helper, and that it links no Qt, which shows that the core and the runtime need no Qt.
//! `zganda-cli` finds `zganda-render` beside itself; `just test-slow` builds the workspace's
//! binaries first.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::{Command, Stdio};

    const CLI: &str = env!("CARGO_BIN_EXE_zganda-cli");

    #[test]
    fn prints_both_fields() {
        let output = Command::new(CLI).output().unwrap();
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            "service_answer=42\nhelper_bytes=6\n",
            "stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.status.code(), Some(0_i32));
    }

    #[test]
    fn closed_stdout_exits_cleanly() {
        // The read end is closed before the program starts, so its first write fails.
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = Command::new(CLI)
            .stdout(writer)
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1_i32), "stderr: {stderr}");
        assert!(!stderr.contains("panicked"), "stderr: {stderr}");
        assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
    }

    #[test]
    fn stops_without_its_helper() {
        // A copy of the program alone in a directory of its own has no helper beside it.
        let dir = std::env::temp_dir().join(format!("zganda-cli-slow-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let alone = dir.join("zganda-cli");
        let _: u64 = fs::copy(CLI, &alone).unwrap();
        let output = Command::new(&alone).output().unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let helper = dir.join(format!("zganda-render{}", std::env::consts::EXE_SUFFIX));
        assert_eq!(output.status.code(), Some(1_i32), "stderr: {stderr}");
        assert!(!stderr.contains("panicked"), "stderr: {stderr}");
        assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
        assert!(
            stderr.contains(&*helper.to_string_lossy()),
            "stderr does not name {}: {stderr}",
            helper.display()
        );
        assert!(output.stdout.is_empty(), "stdout: {:?}", output.stdout);
    }

    #[test]
    fn links_no_qt() {
        let (lister, arguments): (&str, &[&str]) = if cfg!(target_os = "macos") {
            ("otool", &["-L"])
        } else {
            ("ldd", &[])
        };
        let output = Command::new(lister)
            .args(arguments)
            .arg(CLI)
            .output()
            .unwrap();
        assert!(output.status.success(), "{lister} failed: {output:?}");
        let libraries = String::from_utf8(output.stdout).unwrap();
        assert!(!libraries.is_empty(), "{lister} listed nothing");
        let qt: Vec<&str> = libraries
            .lines()
            .filter(|line| line.contains("Qt"))
            .collect();
        assert!(qt.is_empty(), "zganda-cli links Qt: {qt:?}");
    }
}
