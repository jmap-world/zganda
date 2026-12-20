// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The databases and the reads the `store` and `store_instructions` benchmarks share.
//!
//! Both include this file, so that the wall times and the instruction counts measure the same
//! data. Every database holds the fixture's generated mail, loaded through the store's writer
//! as a first synchronisation writes it. Every function stops the program, with the reason,
//! when the store fails: a benchmark on a database it could not make measures nothing.

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use zganda_domain::entity::Message;
use zganda_domain::id::Id;
use zganda_store::bounds::{PAGE_MOST, READ_MOST};
use zganda_store::{IdList, Reader, Snapshot, Store};
use zganda_testkit::store_load::{Filing, LoadReport, load_fixture};

/// The messages of the database the commits and the instruction counts are measured on.
pub const MESSAGES: u64 = 10_000;

/// The identifiers one read asks for: as many as a read takes.
pub const READ: usize = READ_MOST;

/// Makes a store of the first `messages` messages of the fixture in `directory`, which must not
/// hold one, and closes it.
///
/// # Panics
///
/// When the store cannot be made or loaded.
pub fn fill(directory: &Path, messages: u64) {
    let store = open(directory);
    let _: LoadReport =
        load_fixture(&store, directory, Filing::AsGenerated, messages).expect("the fixture loads");
    store.close().expect("the store closes");
}

/// The store in `directory`.
///
/// # Panics
///
/// When it cannot be opened.
#[must_use]
pub fn open(directory: &Path) -> Store {
    let (store, _opened) = Store::open(directory).expect("the store opens");
    store
}

/// A new temporary directory holding a copy of the closed store in `template`. A closed store is
/// its database file alone, but every file is copied, so that nothing here names it.
///
/// # Panics
///
/// When a file cannot be read or written.
#[must_use]
pub fn copy_of(template: &Path) -> TempDir {
    let directory = tempfile::tempdir().expect("a temporary directory can be made");
    for listed in fs::read_dir(template).expect("the template can be listed") {
        let entry = listed.expect("the template can be listed");
        let _: u64 = fs::copy(entry.path(), directory.path().join(entry.file_name()))
            .expect("the template's files can be copied");
    }
    directory
}

/// A reader of `store`.
///
/// # Panics
///
/// When it cannot be opened, or every reader's place is taken.
#[must_use]
pub fn reader(store: &Store) -> Reader {
    store
        .reader()
        .expect("a reader opens")
        .expect("no other reader is open")
}

/// The identifier of every message in the database `snapshot` reads, ascending.
///
/// # Panics
///
/// When the store fails.
#[must_use]
pub fn every_message(snapshot: &Snapshot<'_>) -> Vec<Id<Message>> {
    let most = u16::try_from(PAGE_MOST).expect("a page's bound fits u16");
    let mut ids = Vec::new();
    loop {
        let page = snapshot
            .ids::<Message>(ids.last().copied(), most)
            .expect("the identifiers can be read");
        if page.is_empty() {
            return ids;
        }
        ids.extend(page);
    }
}

/// The [`READ`] identifiers from the middle of `ids`, as a list scrolled half way down asks for
/// them.
///
/// # Panics
///
/// When `ids` holds fewer than [`READ`].
#[must_use]
pub fn window(ids: &[Id<Message>]) -> IdList<Message> {
    let first = ids.len().saturating_sub(READ).div_euclid(2);
    let window = ids
        .get(first..first.saturating_add(READ))
        .expect("the database holds a full read");
    IdList::new(window.to_vec()).expect("a read's worth of identifiers is a list")
}
