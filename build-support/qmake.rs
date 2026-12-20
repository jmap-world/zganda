// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The `qmake` CXX-Qt uses, found as CXX-Qt finds it, for the build scripts that must ask the same
// Qt for its paths: `include!`d by `crates/shim/build.rs`, `crates/shell/build.rs` and
// `crates/test-abort/build.rs`, so that there is one copy. A build script cannot use another's
// code without a crate of its own.
//
// It mirrors `QtInstallationQMake` in CXX-Qt's `qt-build-utils` (`src/installation/qmake.rs` at
// the pinned rev 2e0365c0a18e216b408c484d7a8d80360ddce839), which that crate does not export:
// `QMAKE` if set, else the first of `qmake6`, `qmake-qt5` and `qmake` on the path that answers
// `QT_VERSION` with an empty environment and, when `QT_VERSION_MAJOR` is set, with that major
// version. Choosing another `qmake` would take another Qt's paths. Check it again whenever the
// CXX-Qt rev moves. Each including script prints its own `rerun-if-env-changed` lines for
// `QMAKE` and `QT_VERSION_MAJOR`, and handles a missing `qmake` in its own way.
//
// It also gives each including crate's programs and tests the run path to that Qt's libraries on
// Linux (`qt_run_path`), which CXX-Qt does not.

/// Runs `qmake -query <name>` with an empty environment, as CXX-Qt does; `None` if it cannot run
/// or fails.
fn query(qmake: &Path, name: &str) -> Option<String> {
    let output = Command::new(qmake)
        .args(["-query", name])
        .env_clear()
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8(output.stdout).ok()?;
    Some(value.trim().to_owned())
}

/// Whether `qmake` answers, and with `QT_VERSION_MAJOR`'s major version when that is set: the
/// test CXX-Qt applies to each candidate.
fn usable(qmake: &Path) -> bool {
    let Some(version) = query(qmake, "QT_VERSION") else {
        return false;
    };
    std::env::var("QT_VERSION_MAJOR").map_or(true, |major| {
        version.split('.').next() == Some(major.trim())
    })
}

/// The `qmake` CXX-Qt chooses: `QMAKE` if set, else the first usable of `qmake6`, `qmake-qt5` and
/// `qmake` on the path; `None` when there is none.
fn cxx_qt_qmake() -> Option<PathBuf> {
    if let Some(qmake) = std::env::var_os("QMAKE") {
        return Some(PathBuf::from(qmake));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    ["qmake6", "qmake-qt5", "qmake"]
        .into_iter()
        .filter_map(|name| {
            std::env::split_paths(&path)
                .map(|dir| dir.join(name))
                .find(|candidate| candidate.is_file())
        })
        .find(|candidate| usable(candidate))
}

/// On Linux, a run path into `libs`, the library directory of the Qt CXX-Qt links, for every
/// program and test of the including crate: Qt's binaries live outside the loader's search path,
/// and the programs take nothing from the environment (no `LD_LIBRARY_PATH`). Not on macOS, where
/// Qt's frameworks carry absolute install names.
fn qt_run_path(libs: &Path) {
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "linux") {
        println!("cargo::rustc-link-arg=-Wl,-rpath,{}", libs.display());
    }
}
