// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The warnings the spoofing checks give.

use super::SpoofError;
use crate::problems::Problems;

/// One rule of the e-mail security profile of UTS #39 §3.3 that a domain name, a local part or a
/// display name breaks.
///
/// A warning is data: the shell decides how to word it and whether to show the text at all.
#[derive(
    Debug,
    PartialOrd,
    Ord,
    Hash,
    enumset::EnumSetType,
    strum::Display,
    strum::EnumString,
    strum::EnumIter,
)]
#[strum(
    serialize_all = "camelCase",
    parse_err_ty = Problems<SpoofError>,
    parse_err_fn = unknown_warning
)]
pub enum SpoofWarning {
    /// A label of the domain name's Unicode form mixes scripts beyond the profile's restriction
    /// level (UTS #39 §5.2), or holds a character outside the identifier profile.
    DomainRestrictionLevel,
    /// The local part is not in NFKC.
    LocalPartNotNfkc,
    /// The local part is not a `dot-atom-text` of RFC 5322 §3.2.3: a dot leads, ends or is
    /// doubled, or an ASCII character is not `atext`.
    LocalPartNotDotAtom,
    /// The local part holds a character above U+007F whose `Identifier_Status` is not Allowed, or
    /// starts with one that is not `XID_Start`.
    LocalPartCharacterNotAllowed,
    /// The local part mixes scripts beyond the profile's restriction level (UTS #39 §5.2).
    LocalPartRestrictionLevel,
    /// The local part holds digits of more than one decimal number system (UTS #39 §5.3).
    LocalPartMixedNumbers,
    /// The name holds a bidirectional control other than LRM, RLM and ALM, which could reorder
    /// the text around the name.
    NameBidiControl,
    /// The name holds more than four nonspacing marks (gc=Mn or gc=Me) in a row, or the same
    /// nonspacing mark twice in a row (UTS #39 §3.3 and §5.4).
    NameNonspacingMarks,
}

/// The error of reading text that names no [`SpoofWarning`], which carries nothing of the text.
fn unknown_warning(_text: &str) -> Problems<SpoofError> {
    Problems::from(SpoofError::Unknown)
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator as _;

    use super::*;

    #[test]
    fn text_that_names_no_warning_is_refused_with_the_module_error() {
        assert_eq!(
            "nameTooShort".parse::<SpoofWarning>(),
            Err(Problems::from(SpoofError::Unknown)),
            "the text is not a warning, and the error carries none of it",
        );
    }

    #[test]
    fn each_warning_reads_back_from_its_text() {
        for warning in SpoofWarning::iter() {
            assert_eq!(
                warning.to_string().parse::<SpoofWarning>(),
                Ok(warning),
                "the text reads back"
            );
        }
    }

    #[test]
    fn spoof_warning_text_form() {
        let text = SpoofWarning::iter()
            .map(|warning| warning.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("spoof_warning_text_form", text);
    }
}
