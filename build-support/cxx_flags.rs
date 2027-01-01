// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The flags of our own C++ and of the C++ CXX-Qt generates: `include!`d by
// `crates/shim/build.rs`, `crates/shell/build.rs` and `crates/test-abort/build.rs`, so that there
// is one copy. A build script cannot use another's code without a crate of its own.

/// Whether the target's compiler is MSVC, which spells its flags in its own way.
fn is_msvc() -> bool {
    std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc")
}

/// The flags added to CXX-Qt's own `cc::Build`, in order: the language, the warnings, which are
/// errors only in the gate (`ZGANDA_GATE=1`), and the system header directories, with Qt's
/// framework directory on macOS.
///
/// C++20 is the standard KDE Frameworks 6 use. CXX-Qt sets `std("c++17")` after its `cc_builder`
/// closure runs and has no setting for the standard, so this later flag wins. Under C++17,
/// `-Wpedantic` warns in the code that qmlcachegen writes (`Q_GLOBAL_STATIC` with no variadic
/// argument).
///
/// Warnings inside a system header belong to its library, not to us, and are not shown.
fn cxx_flags(system_dirs: &[PathBuf], frameworks: Option<&Path>) -> Vec<OsString> {
    let gate = std::env::var_os("ZGANDA_GATE").is_some_and(|value| value == "1");
    let (language_and_warnings, errors, system): (&[&str], &str, &str) = if is_msvc() {
        // Qt's headers refuse to compile unless `__cplusplus` tells the truth and the compiler
        // keeps to the standard; `/utf-8` reads the sources as the other compilers do. Without
        // `/external:W0`, `/external:I` would mark the directories and change nothing.
        (
            &[
                "/std:c++20",
                "/Zc:__cplusplus",
                "/permissive-",
                "/utf-8",
                "/W4",
                "/external:W0",
            ],
            "/WX",
            "/external:I",
        )
    } else {
        (
            &["-std=c++20", "-Wall", "-Wextra", "-Wpedantic"],
            "-Werror",
            "-isystem",
        )
    };
    let mut flags: Vec<OsString> = language_and_warnings.iter().map(OsString::from).collect();
    if gate {
        flags.push(errors.into());
    }
    for dir in system_dirs {
        flags.extend([system.into(), dir.into()]);
    }
    // Clang searches the first of `-iframework` and CXX-Qt's `-F`, which comes after it.
    if let Some(dir) = frameworks {
        flags.extend(["-iframework".into(), dir.into()]);
    }
    flags
}
