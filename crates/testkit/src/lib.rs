// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the tests of several crates share. This is test code: nothing shipped may depend on it,
//! which `just deny` checks over the normal dependencies of every crate.

#![forbid(unsafe_code)]

pub mod files;
pub mod generators;
pub mod message_copy;
pub mod oracle;
pub mod register;
pub mod seed_mail;
pub mod store_load;
pub mod store_oracle;
pub mod view_reference;
// Needs the store's test hooks to wait for the views, which only the `testing` feature builds.
#[cfg(feature = "testing")]
pub mod view_scenarios;
pub mod warc;
