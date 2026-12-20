// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The part of an address before the `@`.

use core::fmt;

use enumset::EnumSet;

use super::print;
use crate::spoof::{self, Skeleton, SpoofWarning};

/// The most octets the text form of a local part typed by the user holds, the limit RFC 5321
/// §4.5.3.1.1 sets.
pub const LOCAL_PART_MAX_OCTETS: usize = 64;

/// The most octets the text form of a local part read from a server holds.
///
/// Servers send longer local parts than RFC 5321 §4.5.3.1.1 allows, and a reply must reach them,
/// so such a local part is kept as sent, up to this bound, which keeps a whole address well
/// within the input a reader takes.
pub const LOCAL_PART_RECEIVED_MAX_OCTETS: usize = 255;

/// The part of an address before the `@`, kept exactly as written, since only the receiving host
/// may interpret it (RFC 5321 §2.4).
///
/// It holds the content without quotes, and with each quoted pair replaced by the character it
/// quotes, so that `"a"@x` and `a@x` have one local part: RFC 5321 §4.1.2 asks that every quoted
/// form be treated as the same. Two local parts are equal when their content is equal octet for
/// octet. Its text form holds at most [`LOCAL_PART_RECEIVED_MAX_OCTETS`] octets.
///
/// A local part is private content: its `Debug` form names its type only, and it has no
/// `Display`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalPart(Box<str>);

impl LocalPart {
    /// The local part whose content is `content`, which the grammar has read.
    pub(super) fn new(content: String) -> Self {
        Self(content.into_boxed_str())
    }

    /// The content, without quotes or quoted pairs.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The text form: the content when it is a `Dot-string`, and otherwise the content in quotes,
    /// with a backslash before each quote and backslash.
    #[must_use]
    pub fn to_text(&self) -> String {
        print::local_part(&self.0)
    }

    /// The confusable skeleton of the content, which is equal for local parts that may look the
    /// same (UTS #39 §4).
    #[must_use]
    pub fn skeleton(&self) -> Skeleton {
        Skeleton::of(&self.0)
    }

    /// The rules of the e-mail security profile (UTS #39 §3.3) that the content breaks.
    ///
    /// A local part that breaks them is still a valid local part, which a reply must reach.
    #[must_use]
    pub fn spoof_warnings(&self) -> EnumSet<SpoofWarning> {
        spoof::local_part_warnings(&self.0)
    }
}

impl fmt::Debug for LocalPart {
    /// Writes the type's name only, since the local part is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LocalPart")
    }
}
