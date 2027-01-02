// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The folders a test program was asked to open, which are recorded and not opened: a test shows no
//! window of the desktop's. A test can also have them refused, as a desktop may.

use core::cell::{Cell, RefCell};

use cxx_qt_lib::QUrl;

thread_local! {
    /// The URLs of the folders asked for on this thread, once it records them.
    static ASKED: RefCell<Option<Vec<QUrl>>> = const { RefCell::new(None) };

    /// Whether a recorded folder is refused.
    static REFUSING: Cell<bool> = const { Cell::new(false) };
}

/// Records from now on each folder this thread is asked to open, in place of opening it.
pub(crate) fn record() {
    drop(ASKED.replace(Some(Vec::new())));
    REFUSING.set(false);
}

/// Refuses from now on each folder this thread records, which is still recorded.
pub fn refuse() {
    REFUSING.set(true);
}

/// Takes each folder this thread records from now on again.
pub fn accept() {
    REFUSING.set(false);
}

/// When the thread records, records `url` and says whether the folder counts as opened.
pub(crate) fn recorded(url: &QUrl) -> Option<bool> {
    ASKED.with_borrow_mut(|asked| {
        asked.as_mut().map(|folders| {
            folders.push(url.clone());
            !REFUSING.get()
        })
    })
}

/// The URLs of the folders asked for since the last call, in order.
#[must_use]
pub fn take() -> Vec<QUrl> {
    ASKED.with_borrow_mut(|asked| asked.as_mut().map_or_default(core::mem::take))
}
