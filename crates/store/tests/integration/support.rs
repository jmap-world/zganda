// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Opening a store for a test that checks what is stored, not what survives a power failure.
//!
//! Such a test needs no flush to the disk, and each flush costs milliseconds that every other
//! test that flushes waits for too. Making a database flushes several times, so a new store is
//! a copy of one made once.

use std::path::Path;

use tempfile::TempDir;
use zganda_store::Store;
#[cfg(feature = "testing")]
use zganda_store::TestOptions;
use zganda_testkit::generators::batch::write_empty_store;

/// The store in `path`, opened so that nothing it writes waits for the disk.
///
/// # Panics
///
/// When the store does not open.
#[cfg(feature = "testing")]
#[must_use]
pub(crate) fn open(path: &Path) -> Store {
    let options = TestOptions {
        skip_flush: true,
        ..TestOptions::default()
    };
    Store::open_observed(path, options).unwrap().0
}

/// The store in `path`. Without the `testing` feature the store has no way to skip its
/// flushes, so the tests are slower.
///
/// # Panics
///
/// When the store does not open.
#[cfg(not(feature = "testing"))]
#[must_use]
pub fn open(path: &Path) -> Store {
    Store::open(path).unwrap().0
}

/// A new, empty store in a temporary directory, opened by [`open`].
///
/// # Panics
///
/// When the directory cannot be made or the store does not open.
#[must_use]
pub(crate) fn empty_store() -> (TempDir, Store) {
    let directory = tempfile::tempdir().unwrap();
    write_empty_store(directory.path());
    let store = open(directory.path());
    (directory, store)
}
