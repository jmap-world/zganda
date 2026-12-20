// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A deterministic generator of synthetic mail, for tests. `Corpus::new(seed, mix).message(index)`
//! gives a message's raw bytes, the record they were made from and each leaf's decoded content.
//! It reads no clock, no host and no environment: the same seed, mix and index give the same
//! bytes on every machine. Every address is under a domain RFC 2606 reserves, so nothing routes.
//!
//! This is test code: nothing shipped may depend on it, which `just deny` checks.

#![forbid(unsafe_code)]

// A module is private unless something outside the crate names it: `record` for the mailboxes'
// names, `stream` for the tests of the generator's random draws and `thread` for the chain of a
// message's ancestors. They are hidden from the documentation, being no part of the crate's
// interface, which is what the root re-exports below.
mod body;
mod message;
mod mix;
mod parts;
#[doc(hidden)]
pub mod record;
#[doc(hidden)]
pub mod stream;
#[doc(hidden)]
pub mod thread;
mod words;

pub use message::{Corpus, Message};
pub use mix::Mix;
pub use record::{Address, Encoding, Keyword, Leaf, Mailbox, Multipart, Part, Record};
pub use thread::parent;
pub use words::Script;
