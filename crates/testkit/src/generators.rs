// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Strategies that more than one crate's tests draw from.
//!
//! A crate cannot use these in its own unit tests. This crate depends on the domain, and a
//! unit-test build of the domain links a second copy of it, so the values a strategy makes are of
//! another type than the one the test names. A property of the domain that needs a strategy from
//! here goes in the domain's `tests/integration.rs`, where there is one copy.

pub mod address;
pub mod domain_name;
pub mod id;
pub mod number;
pub mod registry;
pub mod text;

use proptest::prelude::*;
use zganda_domain::PlaceholderCount;

/// Any placeholder count the parser can make.
///
/// Each value is read by [`PlaceholderCount::parse`] from the decimal text of a `u32`, so that a
/// value shrunk by a failing test is one the parser can make too, and never a value only the
/// constructor could build.
///
/// # Panics
///
/// When the parser refuses the decimal text of a `u32`, which it must read. The test that draws
/// the value then fails, instead of the value being left out.
pub fn placeholder_count() -> impl Strategy<Value = PlaceholderCount> {
    any::<u32>().prop_map(|number| {
        PlaceholderCount::parse(&number.to_string())
            .expect("the decimal text of a u32 is a placeholder count")
    })
}
