// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Builds the probe's bridge and its QML module, `org.zganda.test.abort`, with the shim's C++
//! settings: C++20, `-Wall -Wextra -Wpedantic`, `-Werror` in the gate (`ZGANDA_GATE=1`), and Qt's
//! headers as system headers (`crates/shim/build.rs` says why).
//!
//! The program needs no KDE library, so there is no prefix or stamp to check. The functions that
//! find CXX-Qt's `qmake` are a copy of the shim's: a build script cannot use another's code
//! without a crate of its own. Keep them in step.

use std::path::{Path, PathBuf};
use std::process::Command;

use cxx_qt_build::{CxxQtBuilder, QmlModule};

/// The Qt modules the bridge's C++ and the QML module's include; each is linked and its headers
/// are system headers.
const QT_MODULES: [&str; 2] = ["Core", "Qml"];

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

/// Whether `qmake` answers, and with `QT_VERSION_MAJOR`'s major version when that is set.
fn usable(qmake: &Path) -> bool {
    let Some(version) = query(qmake, "QT_VERSION") else {
        return false;
    };
    std::env::var("QT_VERSION_MAJOR").map_or(true, |major| {
        version.split('.').next() == Some(major.trim())
    })
}

/// The `qmake` CXX-Qt chooses: `QMAKE` if set, else the first usable of `qmake6`, `qmake-qt5` and
/// `qmake` on the path.
fn cxx_qt_qmake() -> PathBuf {
    if let Some(qmake) = std::env::var_os("QMAKE") {
        return PathBuf::from(qmake);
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
        .expect("a qmake on the path: CXX-Qt needs one too (QMAKE, qmake6, qmake-qt5 or qmake)")
}

/// Qt's header directories, for `-isystem`, and its framework directory on macOS, for
/// `-iframework`.
fn qt_system_dirs() -> (Vec<PathBuf>, Option<PathBuf>) {
    let qmake = cxx_qt_qmake();
    let ask = |name: &str| {
        PathBuf::from(
            query(&qmake, name).expect("the qmake that answered QT_VERSION answers its paths"),
        )
    };
    let headers = ask("QT_INSTALL_HEADERS");
    let libs = ask("QT_INSTALL_LIBS");
    let mut dirs = vec![headers.clone()];
    let mut frameworks = None;
    for module in QT_MODULES {
        dirs.push(headers.join(format!("Qt{module}")));
        let framework = libs.join(format!("Qt{module}.framework/Headers"));
        if framework.is_dir() {
            dirs.push(framework);
            frameworks = Some(libs.clone());
        }
    }
    (dirs, frameworks)
}

fn main() {
    println!("cargo::rerun-if-env-changed=ZGANDA_GATE");
    println!("cargo::rerun-if-env-changed=QMAKE");
    println!("cargo::rerun-if-env-changed=QT_VERSION_MAJOR");
    let gate = std::env::var_os("ZGANDA_GATE").is_some_and(|value| value == "1");
    let (system_dirs, framework_dir) = qt_system_dirs();

    let probe_module = QmlModule::new("org.zganda.test.abort").version(1, 0);
    let mut builder = CxxQtBuilder::new_qml_module(probe_module).file("src/lib.rs");
    for module in QT_MODULES {
        builder = builder.qt_module(module);
    }
    // SAFETY: as in `crates/shim/build.rs`: the closure only adds flags to CXX-Qt's own
    // `cc::Build`; none changes the code generated.
    let builder = unsafe {
        builder.cc_builder(|cc| {
            // C++20 after CXX-Qt's own `-std=c++17`, as in the shim and the shell.
            cc.flag("-std=c++20");
            cc.flag("-Wall").flag("-Wextra").flag("-Wpedantic");
            if gate {
                cc.flag("-Werror");
            }
            for dir in &system_dirs {
                cc.flag("-isystem").flag(dir);
            }
            if let Some(dir) = &framework_dir {
                cc.flag("-iframework").flag(dir);
            }
        })
    };
    builder.build();
}
