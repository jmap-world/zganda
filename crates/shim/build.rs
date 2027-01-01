// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Compiles the shim's C++ and the bridge's, and links Qt Network and Qt QML. CXX-Qt links them,
//! static or shared, as the Qt that `qmake` belongs to was built.
//!
//! The compiler is the one `cc` finds: `CXX`, which on macOS and Windows the environment of the
//! zganda-platform variant sets (`mise.toml`); the system's GCC on Linux. Warnings are errors
//! only in the gate, which sets `ZGANDA_GATE=1` (justfile).
//!
//! Qt's headers are passed again as system headers, as `CMake` passes an imported target's: the
//! warnings `-Wpedantic` raises inside them (`QtCore` uses `= delete` with a message) are Qt's,
//! not the shim's. A directory given both as `-I` and as `-isystem` is searched as a system
//! directory by clang and by GCC alike.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use cxx_qt_build::CxxQtBuilder;

/// The Qt modules the shim's C++ includes; each is linked and its headers are system headers.
const QT_MODULES: [&str; 3] = ["Core", "Network", "Qml"];

// `query`, `usable` and `cxx_qt_qmake`: the `qmake` CXX-Qt's `qt-build-utils` chooses. Choosing
// another would mark another Qt's headers as system ones. `searched_by_default`: the header
// directories a compiler searches by itself.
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
    let mut dirs = vec![headers.clone()];
    let mut frameworks = None;
    // Qt's private headers lie in a directory named for its version, and include one another both
    // as `<QtQml/private/...>` and as `<private/...>`.
    let version = qmake_query(&qmake, "QT_VERSION");
    for module in QT_MODULES {
        dirs.push(headers.join(format!("Qt{module}")));
        // On macOS, Qt's modules are frameworks.
        let framework = libs.join(format!("Qt{module}.framework/Headers"));
        if framework.is_dir() {
            dirs.push(framework);
            frameworks = Some(libs.clone());
        }
    }
    for module in QT_MODULES {
        for headers_of in [
            headers.join(format!("Qt{module}")),
            libs.join(format!("Qt{module}.framework/Headers")),
        ] {
            let private = headers_of.join(&version);
            if private.is_dir() {
                dirs.push(private.join(format!("Qt{module}")));
                dirs.push(private);
            }
        }
    }
    dirs.retain(|dir| !searched_by_default(dir));
    (dirs, frameworks)
}

fn main() {
    println!("cargo::rerun-if-env-changed=ZGANDA_GATE");
    println!("cargo::rerun-if-env-changed=QMAKE");
    println!("cargo::rerun-if-env-changed=QT_VERSION_MAJOR");
    let gate = std::env::var_os("ZGANDA_GATE").is_some_and(|value| value == "1");
    let (system_dirs, framework_dir) = qt_system_dirs();

    // The flags added to CXX-Qt's own `cc::Build`, in order. C++20 is the standard KDE Frameworks 6
    // use. CXX-Qt sets `std("c++17")` after its `cc_builder` closure runs and has no setting for
    // the standard, so this later flag wins. Under C++17, `-Wpedantic` warns in the code that
    // qmlcachegen writes (`Q_GLOBAL_STATIC` with no variadic argument).
    let mut flags: Vec<OsString> = ["-std=c++20", "-Wall", "-Wextra", "-Wpedantic"]
        .map(OsString::from)
        .into();
    if gate {
        flags.push("-Werror".into());
    }
    for dir in &system_dirs {
        flags.extend(["-isystem".into(), dir.into()]);
    }
    // Clang searches the first of `-iframework` and CXX-Qt's `-F`, which comes after it.
    if let Some(dir) = &framework_dir {
        flags.extend(["-iframework".into(), dir.into()]);
    }

    let mut builder = CxxQtBuilder::new()
        .file("src/lib.rs")
        .cpp_file("cpp/refusing_factory.cpp")
        .cpp_file("cpp/call_rust.cpp");
    // Cargo sets this for a build with the feature `testing`.
    if std::env::var_os("CARGO_FEATURE_TESTING").is_some() {
        builder = builder.cpp_file("cpp/compiled_qml.cpp");
    }
    for module in QT_MODULES {
        builder = builder.qt_module(module);
    }

    // SAFETY: `cc_builder` is unsafe only because the closure reaches CXX-Qt's own `cc::Build`,
    // whose settings carry no stability promise. The closure adds warning flags and marks
    // directories CXX-Qt already searches as system ones; neither changes the code generated.
    builder = unsafe {
        builder.cc_builder(|cc| {
            for flag in &flags {
                // `flag` returns the builder for chaining, which a loop does not use.
                let _: &mut _ = cc.flag(flag);
            }
        })
    };

    // The interface is what CXX-Qt would export to crates building against this one's C++; the
    // shell calls the shim through Rust only, so nothing is exported.
    drop(builder.build());
}
