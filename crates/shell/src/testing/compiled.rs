// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! [`compiled_function_count`], which tells whether a QML file of the window was compiled to C++.

use cxx_qt_lib::QUrl;

/// How many functions and bindings of `file` were compiled to C++.
///
/// `file` is a file name in the crate's `qml` directory. The count is 0 when the program holds the
/// file only as bytecode, or not at all.
///
/// # Panics
///
/// When the URL of the window's QML has no directory, which a constant of this crate rules out.
#[must_use]
pub fn compiled_function_count(file: &str) -> usize {
    let (directory, _main) = crate::MAIN_QML
        .rsplit_once('/')
        .expect("the URL of the window's QML has a directory");
    zganda_shim::compiled_function_count(&QUrl::from(&*format!("{directory}/{file}")))
}
