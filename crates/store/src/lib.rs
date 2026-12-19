// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The store: one SQLite database for every account, written by one connection and read by
//! others.

#![forbid(unsafe_code)]

// A module is private unless something outside the crate names it or the compiler would call its
// items dead. The public ones are hidden from the documentation, being no part of the crate's
// interface, which is what the root re-exports below. Each says why it is public:
// `views` holds the loop that nothing in the crate starts, so the compiler would call it dead;
// `reader` is named by the benchmarks; `kinds` and `publish` hold types that appear in public
// signatures, so they must be nameable; `bounds` holds constants the tests and benchmarks read.
mod apply;
mod assign;
mod batch;
mod collation;
mod db;
mod error;
// The one module that differs by platform: it sets Unix file modes.
#[cfg(unix)]
mod file;
#[doc(hidden)]
pub mod kinds;
mod migrate;
mod open;
#[doc(hidden)]
pub mod publish;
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
pub use kinds::{Stored, Synced};
pub use open::Opened;
pub use publish::{Published, Subscription};
#[cfg(feature = "testing")]
pub use reader::counts_check;
pub use reader::{IdList, Reader, Snapshot};
pub use row::json::fuzz_one;
pub use seq::Seq;
#[cfg(feature = "testing")]
pub use store::TestOptions;
pub use store::{Store, Writer};
pub use views::sent::{EagerSent, Fetched, ListSent, OpenError, RecordSent, RowFault, ViewFault};
pub use views::sink::Sink;
pub use writer::Committed;
