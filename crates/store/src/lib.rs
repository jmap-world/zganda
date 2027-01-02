// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The store: one SQLite database for every account, written by one connection and read by
//! others.

#![forbid(unsafe_code)]

// A module is private unless something outside the crate names it. `bounds` is documented: its
// constants are part of what the crate promises. The other public ones are hidden from the
// documentation, being no part of the crate's interface, which is what the root re-exports below.
// `kinds` holds traits whose hidden members appear in public signatures, so it must be nameable.
// `reader` and `views` are named by the benchmarks, which time a snapshot, the statements of a
// list and the comparison of two lists apart from the thread that uses them.
mod apply;
mod assign;
mod batch;
// Named by the tests' reference of a mailbox list, which orders names as the database does.
#[doc(hidden)]
pub mod collation;
mod db;
mod error;
mod file;
#[doc(hidden)]
pub mod kinds;
mod migrate;
mod open;
mod publish;
#[doc(hidden)]
pub mod reader;
mod row;
mod schema;
mod seq;
mod store;
// The unit-test build reads this module from `sync_shuttle.rs`. Two files are used, not items
// under `cfg(test)` and `cfg(not(test))`, because Clippy's `cfg_not_test` refuses code that is
// left out of test builds.
#[cfg_attr(test, path = "sync_shuttle.rs")]
mod sync;
#[doc(hidden)]
pub mod views;
mod writer;

pub mod bounds;

pub use assign::AssignList;
pub use batch::{Batch, BatchError, Operation};
pub use db::sqlite_version;
pub use error::{DatabaseClass, Refusal, StoreError};
pub use file::create_private_directory;
pub use kinds::{Stored, Synced};
pub use open::Opened;
#[cfg(feature = "testing")]
pub use reader::counts_check;
pub use reader::{IdList, Reader, Snapshot};
pub use row::json::fuzz_one;
pub use seq::Seq;
#[cfg(feature = "testing")]
pub use store::TestOptions;
pub use store::{Store, Writer};
#[cfg(any(test, feature = "testing"))]
pub use views::Stalled;
pub use views::Views;
pub use views::sent::{EagerSent, Fetched, ListSent, OpenError, RecordSent, RowFault, ViewFault};
pub use views::sink::Sink;
pub use writer::Committed;

/// The number of the layout a new database is made with, by which a test tells a store it keeps
/// between runs from one of an older layout.
#[cfg(feature = "testing")]
pub const LAYOUT_NUMBER: u32 = schema::SCHEMA_NUMBER;
