// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Strategies that more than one crate's tests draw from.
//!
//! A crate cannot use these in its own unit tests. This crate depends on the domain, and a
//! unit-test build of the domain links a second copy of it, so the values a strategy makes are of
//! another type than the one the test names. A property of the domain that needs a strategy from
//! here goes in the domain's `tests/integration.rs`, where there is one copy.

use proptest::prelude::*;
use zganda_domain::PlaceholderCount;

/// Any placeholder count the parser can make.
///
/// Each value is read by [`PlaceholderCount::parse`] from the decimal text of a `u32`, so that a
/// value shrunk by a failing test is one the parser can make too, and never a value only the
/// constructor could build.
pub fn placeholder_count() -> impl Strategy<Value = PlaceholderCount> {
    // The text of a `u32` always parses, so no value is ever rejected; the filter only keeps the
    // strategy free of a panic path.
    any::<u32>().prop_filter_map(
        "the decimal text of a u32 is a placeholder count",
        |number| PlaceholderCount::parse(&number.to_string()).ok(),
    )
}
