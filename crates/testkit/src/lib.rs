// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! What the tests of several crates share. This is test code: nothing shipped may depend on it,
//! which `just deny` checks over the normal dependencies of every crate.

#![forbid(unsafe_code)]

pub mod files;
pub mod generators;
pub mod oracle;
pub mod register;
pub mod seed_mail;
pub mod store_load;
pub mod store_oracle;
pub mod view_reference;
pub mod warc;
