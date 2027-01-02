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

/// Opens the folder `asked`, which is at `path`, and logs a refusal. Returns whether it was opened.
///
/// What is not a folder is refused unasked: the desktop would open a file of that name.
#[must_use]
pub(crate) fn opened(asked: Folder, path: &Path) -> bool {
    let taken = path.is_dir() && folder(path);
    if !taken {
        refused(asked);
    }
    taken
}

/// Opens for the core the folder `asked`, which is at `path`, and returns whether it was opened.
///
/// A refusal is logged, and that of a folder asked for in a window is handed to `send` as the event
/// that tells the core. With no window the core has no place for it, and the caller shows it.
///
/// What is not a folder is refused unasked: the desktop would open a file of that name.
pub fn requested(
    window: Option<WindowId>,
    asked: Folder,
    path: &Path,
    send: impl FnOnce(Event),
) -> bool {
    let taken = opened(asked, path);
    if !taken && window.is_some() {
        send(Event::FolderNotOpened {
            window,
            folder: asked,
        });
    }
    taken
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
