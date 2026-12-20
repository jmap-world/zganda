// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A message's subject.

use crate::text::{MatchKey, as_sent};

/// The most octets a subject holds.
///
/// A subject is one header field, which RFC 5322 does not bound once folded; the bound is far
/// past any subject a person reads, and keeps a message list's rows small in memory.
pub const SUBJECT_MAX_OCTETS: usize = 4_096;

as_sent! {
    /// A message's subject, kept as sent: never normalised, possibly empty, of at most
    /// [`SUBJECT_MAX_OCTETS`] octets.
    Subject, SUBJECT_MAX_OCTETS
}

impl Subject {
    /// The key that compares this subject with others, and with search terms, without regard to
    /// case or compatibility forms.
    #[must_use]
    pub fn match_key(&self) -> MatchKey {
        MatchKey::of(&self.0)
    }
}
