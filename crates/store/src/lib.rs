// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The store: one SQLite database for every account, written by one connection and read by
//! others.

#![forbid(unsafe_code)]

// The modules are public because a private one fails two lints at once: `unreachable_pub` asks
// for `pub(crate)` on the items the modules share with each other, and `redundant_pub_crate`
// refuses `pub(crate)` inside a private module. They are hidden from the documentation, being no
// part of the crate's interface, which is what the root re-exports below.
#[doc(hidden)]
pub mod assign;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the writer uses a batch's forced flag, and the writer is not built yet"
    )
)]
pub mod batch;
#[doc(hidden)]
pub mod collation;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the read connections and the reads that use the rest of it are not built yet"
    )
)]
pub mod db;
#[doc(hidden)]
pub mod error;
// The one module that differs by platform: it sets Unix file modes.
#[doc(hidden)]
#[cfg(unix)]
pub mod file;
#[doc(hidden)]
pub mod kinds;
#[doc(hidden)]
pub mod migrate;
#[doc(hidden)]
pub mod open;
#[doc(hidden)]
pub mod publish;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only its JSON check is public; the writer and readers that use the rest come later"
    )
)]
pub mod row;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the class of each table serves only its test until a rebuild reads it"
    )
)]
pub mod schema;
#[doc(hidden)]
pub mod seq;
#[doc(hidden)]
pub mod store;
// The unit-test build reads this module from `sync_shuttle.rs`. Two files are used, not items
// under `cfg(test)` and `cfg(not(test))`, because Clippy's `cfg_not_test` refuses code that is
// left out of test builds.
#[cfg_attr(test, path = "sync_shuttle.rs")]
#[doc(hidden)]
pub mod sync;
#[doc(hidden)]
pub mod writer;

pub mod bounds;

pub use assign::AssignList;
pub use batch::{Batch, BatchError, Operation};
pub use error::{DatabaseClass, Refusal, StoreError};
pub use kinds::{Stored, Synced};
pub use open::Opened;
pub use publish::{Published, Subscription};
pub use row::json::fuzz_one;
pub use seq::Seq;
pub use store::{Store, Writer};
pub use writer::Committed;
