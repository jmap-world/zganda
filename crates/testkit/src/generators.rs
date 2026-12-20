// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies that more than one crate's tests draw from.
//!
//! A crate cannot use these in its own unit tests. This crate depends on the domain, and a
//! unit-test build of the domain links a second copy of it, so the values a strategy makes are of
//! another type than the one the test names. A property of the domain that needs a strategy from
//! here goes in the domain's `tests/integration.rs`, where there is one copy.

pub mod address;
pub mod batch;
pub mod change;
pub mod command;
pub mod cursor;
pub mod diff;
pub mod domain_name;
pub mod entity;
pub mod id;
pub mod number;
pub mod registry;
pub mod text;

use proptest::string::{RegexGeneratorStrategy, string_regex};

/// Text that matches `regex`, with the pattern parsed once.
///
/// A `&str` is a strategy in proptest too, but it parses its pattern again for every value it
/// draws. For a class such as `\PC`, which covers most of Unicode, that parse costs more than the
/// draw, and a strategy that draws hundreds of pieces per case pays it hundreds of times. Parsed
/// here once, the strategy draws the same values without that cost.
///
/// # Panics
///
/// When `regex` is not a pattern proptest can generate from, which is a mistake in the
/// generator that calls it.
fn matching(regex: &str) -> RegexGeneratorStrategy<String> {
    string_regex(regex).expect("a generator's pattern is one proptest can generate from")
}
