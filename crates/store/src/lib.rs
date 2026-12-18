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
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the writer uses a batch's forced flag, and the writer is not built yet"
    )
)]
pub mod batch;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the database module uses it, and nothing uses that module yet"
    )
)]
pub mod collation;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "not used until the store's public type opens the database"
    )
)]
pub mod db;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "its functions for the crate serve the opening code, which nothing public calls yet"
    )
)]
pub mod error;
// The one module that differs by platform: it sets Unix file modes.
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the opening code uses it, and nothing public calls that yet"
    )
)]
#[cfg(unix)]
pub mod file;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the opening code uses it, and nothing public calls that yet"
    )
)]
pub mod migrate;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "not used until the store's public type opens the database"
    )
)]
pub mod open;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the writer fills the slot, and nothing public starts the writer yet"
    )
)]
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
        reason = "only the opening code uses it, and nothing public calls that yet"
    )
)]
pub mod schema;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the writer makes a number, and nothing public starts the writer yet"
    )
)]
pub mod seq;
// The unit-test build reads this module from `sync_shuttle.rs`. Two files are used, not items
// under `cfg(test)` and `cfg(not(test))`, because Clippy's `cfg_not_test` refuses code that is
// left out of test builds.
#[cfg_attr(test, path = "sync_shuttle.rs")]
#[doc(hidden)]
pub mod sync;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "nothing public starts the writer's loop yet")
)]
pub mod writer;

pub mod bounds;

pub use batch::{Batch, BatchError, Operation};
pub use error::{DatabaseClass, Refusal, StoreError};
pub use publish::{Published, Subscription};
pub use row::json::fuzz_one;
pub use seq::Seq;
pub use writer::Committed;
