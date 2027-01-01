// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Builds the probe's bridge and its QML module, `org.zganda.test.abort`, with the C++ settings of
//! the shim and the shell (`build-support/cxx_flags.rs`), and Qt's headers as system headers
//! (`crates/shim/build.rs` says why).
//!
//! The program needs no KDE library, so CXX-Qt links all it uses. CXX-Qt's `qmake` is found by
//! `build-support/qmake.rs`, which the shim's and the shell's build scripts share.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use cxx_qt_build::{CxxQtBuilder, QmlModule};

/// The Qt modules the bridge's C++ and the QML module's include; each is linked and its headers
/// are system headers.
const QT_MODULES: [&str; 2] = ["Core", "Qml"];

// `query`, `usable` and `cxx_qt_qmake`: the `qmake` CXX-Qt chooses. `searched_by_default`: the
// header directories a compiler searches by itself.
include!("../../build-support/qmake.rs");

// `cxx_flags`: the flags of the C++, for each compiler.
include!("../../build-support/cxx_flags.rs");

/// Qt's header directories, and its framework directory on macOS.
fn qt_system_dirs() -> (Vec<PathBuf>, Option<PathBuf>) {
    let qmake = cxx_qt_qmake()
        .expect("a qmake on the path: CXX-Qt needs one too (QMAKE, qmake6, qmake-qt5 or qmake)");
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
    dirs.retain(|dir| !searched_by_default(dir));
    (dirs, frameworks)
}

fn main() {
    println!("cargo::rerun-if-env-changed=ZGANDA_GATE");
    println!("cargo::rerun-if-env-changed=QMAKE");
    println!("cargo::rerun-if-env-changed=QT_VERSION_MAJOR");
    // A new variant of the static libraries is unpacked at the same paths; the stamp in its
    // prefix is the file that changes, and the C++ is then compiled against the new headers.
    println!("cargo::rerun-if-env-changed=ZGANDA_PLATFORM_PREFIX");
    if let Some(prefix) = std::env::var_os("ZGANDA_PLATFORM_PREFIX") {
        let stamp = Path::new(&prefix).join("zganda-platform.ref");
        println!("cargo::rerun-if-changed={}", stamp.display());
    }
    let (system_dirs, framework_dir) = qt_system_dirs();
    let flags = cxx_flags(&system_dirs, framework_dir.as_deref());

    let probe_module = QmlModule::new("org.zganda.test.abort").version(1, 0);
    let mut builder = CxxQtBuilder::new_qml_module(probe_module).file("src/lib.rs");
    for module in QT_MODULES {
        builder = builder.qt_module(module);
    }
    // SAFETY: as in `crates/shim/build.rs`: the closure only adds flags to CXX-Qt's own
    // `cc::Build`; none changes the code generated.
    builder = unsafe {
        builder.cc_builder(|cc| {
            for flag in &flags {
                // `flag` returns the builder for chaining, which a loop does not use.
                let _: &mut _ = cc.flag(flag);
            }
        })
    };
    // The interface is what CXX-Qt would export to crates building against this one's C++; none
    // does.
    drop(builder.build());
}
