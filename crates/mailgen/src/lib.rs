// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! A deterministic generator of synthetic mail, for tests. `Corpus::new(seed, mix).message(index)`
//! gives a message's raw bytes, the record they were made from and each leaf's decoded content.
//! It reads no clock, no host and no environment: the same seed, mix and index give the same
//! bytes on every machine. Every address is under a domain RFC 2606 reserves, so nothing routes.
//!
//! This is test code: nothing shipped may depend on it, which `just deny` checks.

#![forbid(unsafe_code)]

// The modules are public because a private one fails two lints at once: `unreachable_pub` asks
// for `pub(crate)` on the items the modules share with each other, and `redundant_pub_crate`
// refuses `pub(crate)` inside a private module. They are hidden from the documentation, being no
// part of the crate's interface, which is what the root re-exports below.
#[doc(hidden)]
pub mod body;
#[doc(hidden)]
pub mod message;
#[doc(hidden)]
pub mod mix;
#[doc(hidden)]
pub mod parts;
#[doc(hidden)]
pub mod record;
#[doc(hidden)]
pub mod stream;
#[doc(hidden)]
pub mod thread;
#[doc(hidden)]
pub mod words;

pub use message::{Corpus, Message};
pub use mix::Mix;
pub use record::{Address, Encoding, Keyword, Leaf, Mailbox, Multipart, Part, Record};
pub use thread::parent;
pub use words::Script;
