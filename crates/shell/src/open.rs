// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the program opens with the desktop: the folder of its log files, in the file manager.

use std::path::{Path, PathBuf};

use cxx_qt_lib::{QString, QUrl};
use zganda_app::Notice;

use crate::kde::ffi::QDesktopServices;
use crate::qstring;

/// Opens the folder at `path` in the desktop's file manager. Returns whether the desktop took the
/// request; what the file manager then does is not known.
#[must_use]
pub fn folder(path: &Path) -> bool {
    let url = QUrl::from_local_file(&qstring(path));
    #[cfg(feature = "testing")]
    if crate::testing::opener::recorded(&url) {
        return true;
    }
    QDesktopServices::open_url(&url)
}

/// The folder of the log files of the program whose data is in `data`, if there is one.
#[must_use]
pub fn log_folder_of(data: &Path) -> Option<PathBuf> {
    let directory = zganda_runtime::log::directory(data);
    directory.is_dir().then_some(directory)
}

/// Opens the folder of the log files at `path`, if there is one, and logs a refusal.
pub(crate) fn log_folder(path: Option<&Path>) {
    if path.is_some_and(|directory| !folder(directory)) {
        let code = Notice::LogFolderNotOpened.name();
        tracing::warn!(code, folder = "Log", "effect failed");
    }
}

/// The path of a folder as QML reads it, empty when there is none.
pub(crate) fn shown(path: Option<&Path>) -> QString {
    path.map_or_else(QString::default, qstring)
}
