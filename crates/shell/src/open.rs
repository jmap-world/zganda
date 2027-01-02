// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the program opens with the desktop: the folder of its log files, in the file manager.

use std::path::{Path, PathBuf};

use cxx_qt_lib::{QString, QUrl};
use zganda_app::{Event, Folder, Notice, WindowId};

use crate::kde::ffi::QDesktopServices;
use crate::qstring;

/// Opens the folder at `path` in the desktop's file manager.
///
/// Returns whether the desktop took the request; what the file manager then does is not known. On
/// Wayland, with a window of the program focused, Qt answers that it was taken before it asks the
/// desktop.
#[must_use]
pub fn folder(path: &Path) -> bool {
    let url = QUrl::from_local_file(&qstring(path));
    #[cfg(feature = "testing")]
    if let Some(taken) = crate::testing::opener::recorded(&url) {
        return taken;
    }
    QDesktopServices::open_url(&url)
}

/// The folder of the log files of the program whose data is in `data`, if there is one.
#[must_use]
pub fn log_folder_of(data: &Path) -> Option<PathBuf> {
    let directory = zganda_runtime::log::directory(data);
    directory.is_dir().then_some(directory)
}

/// Opens for the core the folder `asked`, which is at `path`. When it is not opened, logs that and
/// hands `send` the event that tells the core.
///
/// What is not a folder is refused unasked: the desktop would open a file of that name.
pub fn requested(window: Option<WindowId>, asked: Folder, path: &Path, send: impl FnOnce(Event)) {
    if !(path.is_dir() && folder(path)) {
        refused(asked);
        send(Event::FolderNotOpened {
            window,
            folder: asked,
        });
    }
}

/// Opens the folder of the log files at `path`, if there is one, and logs a refusal. This is for a
/// program that has no core to tell.
pub(crate) fn log_folder(path: Option<&Path>) {
    if path.is_some_and(|directory| !folder(directory)) {
        refused(Folder::Log);
    }
}

/// Logs that `asked` was not opened.
fn refused(asked: Folder) {
    let (code, name) = match asked {
        Folder::Log => (Notice::LogFolderNotOpened.name(), "Log"),
    };
    tracing::warn!(code, folder = name, "effect failed");
}

/// The path of a folder as QML reads it, empty when there is none.
pub(crate) fn shown(path: Option<&Path>) -> QString {
    path.map_or_else(QString::default, qstring)
}
