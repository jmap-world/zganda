// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Compiles the shim's C++ and the bridge's, and links Qt Network and Qt QML, with a run path to
//! Qt's libraries on Linux for the shim's own tests (`build-support/qmake.rs`).
//!
//! The compiler is the one `cc` finds: `CXX`, which `mise.macos.env` points at Homebrew's clang on
//! macOS; the system's GCC on Linux. Warnings are errors only in the gate, which sets
//! `ZGANDA_GATE=1` (justfile).
//!
//! Qt's headers are passed again as system headers, as `CMake` passes an imported target's: the
//! warnings `-Wpedantic` raises inside them (on macOS, Homebrew's forwarding headers use
//! `#include_next`, and `QtCore` uses `= delete` with a message) are Qt's, not the shim's. A
//! directory given both as `-I` and as `-isystem` is searched as a system directory by clang and
//! by GCC alike.

use std::path::{Path, PathBuf};
use std::process::Command;

use cxx_qt_build::CxxQtBuilder;

/// The Qt modules the shim's C++ includes; each is linked and its headers are system headers.
const QT_MODULES: [&str; 3] = ["Core", "Network", "Qml"];

// `query`, `usable` and `cxx_qt_qmake`: the `qmake` CXX-Qt's `qt-build-utils` chooses. Choosing
// another would mark another Qt's headers as system ones.
include!("../../build-support/qmake.rs");

/// The chosen `qmake`; a build with none cannot go on, and CXX-Qt would fail the same way.
fn chosen_qmake() -> PathBuf {
    cxx_qt_qmake()
        .expect("a qmake on the path: CXX-Qt needs one too (QMAKE, qmake6, qmake-qt5 or qmake)")
}

/// Asks the chosen `qmake` for one of its paths.
fn qmake_query(qmake: &Path, name: &str) -> PathBuf {
    PathBuf::from(query(qmake, name).expect("the qmake that answered QT_VERSION answers its paths"))
}

/// Qt's header directories, for `-isystem`, and its framework directory on macOS, for
/// `-iframework`: every way the shim's C++ can reach a header of `QT_MODULES`.
fn qt_system_dirs() -> (Vec<PathBuf>, Option<PathBuf>) {
    let qmake = chosen_qmake();
    let headers = qmake_query(&qmake, "QT_INSTALL_HEADERS");
    let libs = qmake_query(&qmake, "QT_INSTALL_LIBS");
    qt_run_path(&libs);
    let mut dirs = vec![headers.clone()];
    let mut frameworks = None;
    for module in QT_MODULES {
        dirs.push(headers.join(format!("Qt{module}")));
        // On macOS, Qt's modules are frameworks.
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

    let mut builder = CxxQtBuilder::new()
        .file("src/lib.rs")
        .cpp_file("cpp/refusing_factory.cpp");
    for module in QT_MODULES {
        builder = builder.qt_module(module);
    }

    // SAFETY: `cc_builder` is unsafe only because the closure reaches CXX-Qt's own `cc::Build`,
    // whose settings carry no stability promise. The closure adds warning flags and marks
    // directories CXX-Qt already searches as system ones; neither changes the code generated.
    let builder = unsafe {
        builder.cc_builder(|cc| {
            // C++20, the standard KDE Frameworks 6 build with (the developer's decision of
            // 2026-12-08): CXX-Qt sets `std("c++17")` after this closure runs and has no setting
            // of its own, so the flag goes after its own and wins. Under C++17, `-Wpedantic` warns
            // in the code qmlcachegen writes (`Q_GLOBAL_STATIC` with no variadic argument).
            cc.flag("-std=c++20");
            cc.flag("-Wall").flag("-Wextra").flag("-Wpedantic");
            if gate {
                cc.flag("-Werror");
            }
            for dir in &system_dirs {
                cc.flag("-isystem").flag(dir);
            }
            // Clang searches the first of `-iframework` and CXX-Qt's `-F`, which comes after it.
            if let Some(dir) = &framework_dir {
                cc.flag("-iframework").flag(dir);
            }
        })
    };

    builder.build();
}
