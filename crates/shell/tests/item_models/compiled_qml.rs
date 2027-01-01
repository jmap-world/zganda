// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Whether the window's QML files are compiled to C++.
//!
//! The QML compiler leaves a file as bytecode, and the build still succeeds, when it cannot find
//! Qt's QML modules. Qt has no QML JIT on macOS or on Windows on Arm, so that bytecode would run
//! in the interpreter there, and nothing but these trials would show it.

use std::fs;
use std::path::Path;

use libtest_mimic::{Failed, Trial};
use zganda_shell::testing::compiled::compiled_function_count;

/// The trials of the compiled QML.
pub fn trials() -> Vec<Trial> {
    vec![Trial::test(
        "compiled_qml::every_file_has_functions_in_cpp",
        every_file_has_functions_in_cpp,
    )]
}

/// The file with nothing to compile where the style of the controls is chosen when the program
/// starts, as on Linux: each of its bindings touches a control, whose type the compiler does not
/// know there.
const CONTROLS_ONLY: &str = "Main.qml";

/// Each file in the crate's `qml` directory has at least one function compiled to C++. How many
/// depends on Qt's compiler and on the platform, so the number is not checked.
fn every_file_has_functions_in_cpp() -> Result<(), Failed> {
    let mut checked = 0_usize;
    let mut bytecode_only = Vec::new();
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("qml"))? {
        let name = entry?.file_name();
        let is_qml = Path::new(&name)
            .extension()
            .is_some_and(|extension| extension == "qml");
        let file = name.to_string_lossy().into_owned();
        if !is_qml || (cfg!(target_os = "linux") && file == CONTROLS_ONLY) {
            continue;
        }
        checked = checked.saturating_add(1);
        if compiled_function_count(&file) == 0 {
            bytecode_only.push(file);
        }
    }
    if checked == 0 {
        return Err("the crate's qml directory holds no QML file to check".into());
    }
    if bytecode_only.is_empty() {
        return Ok(());
    }
    bytecode_only.sort();
    Err(format!(
        "no compiled function in {}: the QML compiler wrote no C++ for these files; does it find \
         Qt's QML modules?",
        bytecode_only.join(", ")
    )
    .into())
}
