// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Strategies that more than one crate's tests draw from.
//!
//! A crate cannot use these in its own unit tests. This crate depends on the domain, and a
//! unit-test build of the domain links a second copy of it, so the values a strategy makes are of
//! another type than the one the test names. A property of the domain that needs a strategy from
//! here goes in the domain's `tests/integration.rs`, where there is one copy.

pub mod address;
pub mod change;
pub mod command;
pub mod diff;
pub mod domain_name;
pub mod entity;
pub mod id;
pub mod number;
pub mod registry;
pub mod text;
