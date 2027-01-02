// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The folders a test program was asked to open, which are recorded and not opened: a test shows no
//! window of the desktop's.

use core::cell::RefCell;
use std::path::{Path, PathBuf};

thread_local! {
    /// The folders asked for on this thread, once it records them.
    static ASKED: RefCell<Option<Vec<PathBuf>>> = const { RefCell::new(None) };
}

/// Records from now on each folder this thread is asked to open, in place of opening it.
pub(crate) fn record() {
    drop(ASKED.replace(Some(Vec::new())));
}

/// Whether the thread records, and then `path` is recorded.
pub(crate) fn recorded(path: &Path) -> bool {
    ASKED.with_borrow_mut(|asked| {
        asked.as_mut().is_some_and(|folders| {
            folders.push(path.to_owned());
            true
        })
    })
}

/// The folders asked for since the last call, in order.
#[must_use]
pub fn take() -> Vec<PathBuf> {
    ASKED.with_borrow_mut(|asked| asked.as_mut().map_or_default(core::mem::take))
}
