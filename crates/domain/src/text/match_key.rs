// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The key that compares text without regard to case or compatibility forms.

use core::fmt;

use icu_casemap::CaseMapperBorrowed;
use icu_normalizer::ComposingNormalizerBorrowed;

/// Text under NFKC and then full case folding, which answers "the same name?" and is what
/// search compares.
///
/// NFKC changes what text means as well as how it is encoded (a ligature becomes its letters,
/// a superscript digit a digit), so a key is never shown, sent or stored as the text. It is made
/// only from a text value of this module, and no text value can be made from it.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MatchKey(Box<str>);

impl MatchKey {
    /// The key of `text`.
    pub(super) fn of(text: &str) -> Self {
        let compatible = ComposingNormalizerBorrowed::new_nfkc().normalize(text);
        Self(Box::from(
            CaseMapperBorrowed::new().fold_string(&compatible),
        ))
    }

    /// The key's text, to compare or to look up.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for MatchKey {
    /// Writes the type's name only, since the key is derived from private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MatchKey")
    }
}
