// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The slow group's tests of the command line: what it writes for the store it finds in the data
//! directory, how it fails, and that it links no Qt, which shows that the core and the runtime
//! need no Qt.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use std::process::Command;

    const CLI: &str = env!("CARGO_BIN_EXE_zganda-cli");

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

    // The program is pointed at a directory of the test's own through the environment. Windows
    // does not name its data directory by a variable, so these would open the user's own there.
    #[cfg(unix)]
    mod data_directory {
        use std::fs;
        use std::os::unix::fs::PermissionsExt as _;
        use std::path::{Path, PathBuf};
        use std::process::{Output, Stdio};

        use zganda_runtime::testing::Store;
        use zganda_testkit::store_load::{Filing, LoadReport, load_fixture};

        use super::*;

        /// A home directory of the test's own, removed when the value is dropped.
        fn home() -> tempfile::TempDir {
            tempfile::Builder::new()
                .prefix("zganda-cli-")
                .tempdir()
                .unwrap()
        }

        /// The program, with `home` as its home directory and `home/data` as `XDG_DATA_HOME`.
        fn cli(home: &Path) -> Command {
            let mut command = Command::new(CLI);
            let _: &mut Command = command
                .env("HOME", home)
                .env("XDG_DATA_HOME", home.join("data"));
            command
        }

        /// Where the program started by [`cli`] keeps its data.
        fn data_directory(home: &Path) -> PathBuf {
            if cfg!(target_os = "macos") {
                home.join("Library/Application Support/zganda")
            } else {
                home.join("data/zganda")
            }
        }

        fn assert_writes(output: Output, lines: &str) {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                lines,
                "stderr: {stderr}"
            );
            assert_eq!(output.status.code(), Some(0_i32), "stderr: {stderr}");
        }

        /// One line on standard error, a failing status and nothing on standard output.
        fn assert_stops_with_one_line(output: &Output) {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stderr.starts_with("zganda-cli: the store could not be opened"),
                "stderr: {stderr}"
            );
            assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
            assert_eq!(output.status.code(), Some(1_i32), "stderr: {stderr}");
            assert!(output.stdout.is_empty(), "stdout: {:?}", output.stdout);
        }

        #[test]
        fn an_empty_data_directory_says_no_account() {
            let home = home();
            assert_writes(
                cli(home.path()).output().unwrap(),
                "phase=no-account\nwindows=0\n",
            );
            let directory = data_directory(home.path());
            let mode = directory.metadata().unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700, "{}", directory.display());
        }

        #[test]
        fn a_filled_store_says_ready_and_one_window() {
            let home = home();
            let directory = data_directory(home.path());
            let (store, _opened) = Store::open(&directory).unwrap();
            let _: LoadReport = load_fixture(&store, &directory, Filing::AsGenerated, 200).unwrap();
            store.close().unwrap();
            assert_writes(
                cli(home.path()).output().unwrap(),
                "phase=ready\nwindows=1\n",
            );
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn a_relative_xdg_data_home_is_ignored() {
            let home = home();
            // Run from the test's own directory, so that a program that took the relative value
            // would write there and nowhere else.
            let output = cli(home.path())
                .env("XDG_DATA_HOME", "relative")
                .current_dir(home.path())
                .output()
                .unwrap();
            assert_writes(output, "phase=no-account\nwindows=0\n");
            assert!(
                home.path()
                    .join(".local/share/zganda/zganda.sqlite3")
                    .is_file()
            );
            assert!(!home.path().join("relative").exists());
        }

        #[test]
        fn a_data_directory_that_is_a_file_stops_with_one_line() {
            let home = home();
            let directory = data_directory(home.path());
            fs::create_dir_all(directory.parent().unwrap()).unwrap();
            fs::write(&directory, "").unwrap();
            assert_stops_with_one_line(&cli(home.path()).output().unwrap());
        }

        #[test]
        fn a_second_program_is_refused() {
            let home = home();
            let (store, _opened) = Store::open(&data_directory(home.path())).unwrap();
            assert_stops_with_one_line(&cli(home.path()).output().unwrap());
            store.close().unwrap();
        }

        #[test]
        fn closed_stdout_exits_cleanly() {
            let home = home();
            // The read end is closed before the program starts, so its first write fails.
            let (reader, writer) = std::io::pipe().unwrap();
            drop(reader);
            let output = cli(home.path())
                .stdout(writer)
                .stderr(Stdio::piped())
                .output()
                .unwrap();
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert_eq!(output.status.code(), Some(1_i32), "stderr: {stderr}");
            assert!(!stderr.contains("panicked"), "stderr: {stderr}");
            assert_eq!(stderr.lines().count(), 1, "stderr: {stderr}");
        }
    }
}
