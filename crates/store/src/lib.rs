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
        reason = "the store's public type, which opens the database, uses it"
    )
)]
pub mod db;
#[doc(hidden)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the database module uses it once the store's public type opens the database"
    )
)]
pub mod error;

pub use error::{DatabaseClass, StoreError};
