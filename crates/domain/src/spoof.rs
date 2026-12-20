// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Checks for text that pretends to be other text.
//!
//! A [`DomainName`](crate::domain_name::DomainName), a [`LocalPart`](crate::address::LocalPart)
//! and a [`DisplayName`](crate::text::DisplayName) each give a [`Skeleton`], the confusable
//! skeleton of UTS #39 §4, which is equal for texts that may look the same, and a set of
//! [`SpoofWarning`], the rules of UTS #39 §3.3's e-mail security profile that the text breaks.
//! The domain returns the warnings as data; wording and showing them is the shell's.

mod profile;
mod skeleton;
mod warning;

use enumset::EnumSet;

pub use skeleton::Skeleton;
pub use warning::SpoofWarning;

/// Why text is not a value of this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum SpoofError {
    /// The text names no [`SpoofWarning`].
    #[error("the text names no spoofing warning")]
    Unknown,
}

use crate::address::is_dot_string;

/// The warnings for a domain name's Unicode form, from UTS #39 §3.2 and §5.2.
pub(crate) fn domain_warnings(unicode: &str) -> EnumSet<SpoofWarning> {
    warnings([(
        profile::domain_above_level(unicode),
        SpoofWarning::DomainRestrictionLevel,
    )])
}

/// The warnings for a local part's content, from the conditions UTS #39 §3.3 sets on a
/// local-part.
pub(crate) fn local_part_warnings(content: &str) -> EnumSet<SpoofWarning> {
    warnings([
        (!profile::is_nfkc(content), SpoofWarning::LocalPartNotNfkc),
        (!is_dot_string(content), SpoofWarning::LocalPartNotDotAtom),
        (
            profile::has_character_not_allowed(content),
            SpoofWarning::LocalPartCharacterNotAllowed,
        ),
        (
            profile::local_part_above_level(content),
            SpoofWarning::LocalPartRestrictionLevel,
        ),
        (
            profile::has_mixed_numbers(content),
            SpoofWarning::LocalPartMixedNumbers,
        ),
    ])
}

/// The warnings for a display name, from the conditions UTS #39 §3.3 sets on a
/// quoted-string-part. A display name is held in NFC, so the first of them always holds.
pub(crate) fn name_warnings(text: &str) -> EnumSet<SpoofWarning> {
    warnings([
        (
            profile::has_stateful_bidi_control(text),
            SpoofWarning::NameBidiControl,
        ),
        (
            profile::has_suspicious_nonspacing_marks(text),
            SpoofWarning::NameNonspacingMarks,
        ),
    ])
}

/// The set of the warnings whose condition holds.
fn warnings<const N: usize>(checks: [(bool, SpoofWarning); N]) -> EnumSet<SpoofWarning> {
    checks
        .into_iter()
        .filter_map(|(broken, warning)| broken.then_some(warning))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::{EmailAddress, LocalPart};
    use crate::domain_name::DomainName;
    use crate::text::DisplayName;

    fn domain(text: &str) -> DomainName {
        DomainName::typed(text).unwrap()
    }

    fn local_part(address: &str) -> LocalPart {
        EmailAddress::typed(address).unwrap().local_part().clone()
    }

    fn received_local_part(address: &[u8]) -> LocalPart {
        EmailAddress::received(address)
            .unwrap()
            .into_value()
            .local_part()
            .clone()
    }

    fn name(text: &str) -> DisplayName {
        DisplayName::typed(text).unwrap()
    }

    #[test]
    fn a_cyrillic_a_looks_like_a_latin_a() {
        assert_eq!(
            local_part("p\u{430}ypal@example.com").skeleton(),
            local_part("paypal@example.com").skeleton(),
            "a local part"
        );
        assert_eq!(
            domain("p\u{430}ypal.example").skeleton(),
            domain("paypal.example").skeleton(),
            "a domain name, by its Unicode form"
        );
        assert_eq!(
            name("p\u{430}ypal").skeleton(),
            name("paypal").skeleton(),
            "a display name"
        );
        assert_ne!(
            name("paypal").skeleton(),
            name("paypai").skeleton(),
            "different letters keep different skeletons"
        );
    }

    #[test]
    fn a_mixed_script_domain_is_flagged() {
        assert_eq!(
            domain("p\u{430}ypal.example").spoof_warnings(),
            SpoofWarning::DomainRestrictionLevel,
            "Latin and Cyrillic in one label"
        );
    }

    #[test]
    fn a_single_script_domain_is_not_flagged() {
        assert_eq!(
            domain("bücher.example").spoof_warnings(),
            EnumSet::empty(),
            "Latin"
        );
        assert_eq!(
            domain("παράδειγμα.δοκιμή").spoof_warnings(),
            EnumSet::empty(),
            "Greek"
        );
    }

    #[test]
    fn a_cyrillic_name_under_an_ascii_top_level_domain_is_not_flagged() {
        assert_eq!(
            domain("пример.com").spoof_warnings(),
            EnumSet::empty(),
            "each label is in one script"
        );
    }

    #[test]
    fn a_local_part_with_a_bidi_control_is_flagged() {
        let warnings = received_local_part("a\u{202e}b@example.com".as_bytes()).spoof_warnings();
        assert!(
            warnings.contains(SpoofWarning::LocalPartCharacterNotAllowed),
            "RIGHT-TO-LEFT OVERRIDE is not Allowed"
        );
    }

    #[test]
    fn a_local_part_not_in_nfkc_is_flagged() {
        let warnings = local_part("\u{fb01}le@example.com").spoof_warnings();
        assert!(
            warnings.contains(SpoofWarning::LocalPartNotNfkc),
            "NFKC splits the ligature"
        );
    }

    #[test]
    fn doubled_dots_in_a_local_part_are_flagged() {
        assert_eq!(
            received_local_part(b"a..b@example.com").spoof_warnings(),
            SpoofWarning::LocalPartNotDotAtom,
            "two dots in a row"
        );
    }

    #[test]
    fn a_local_part_that_starts_with_a_mark_is_flagged() {
        let warnings = local_part("\u{301}a@example.com").spoof_warnings();
        assert!(
            warnings.contains(SpoofWarning::LocalPartCharacterNotAllowed),
            "a combining mark is not XID_Start"
        );
        assert_eq!(
            local_part("a\u{e9}@example.com").spoof_warnings(),
            EnumSet::empty(),
            "a letter outside ASCII after the first is allowed"
        );
    }

    #[test]
    fn a_mixed_script_local_part_is_flagged() {
        let warnings = local_part("p\u{430}ypal@example.com").spoof_warnings();
        assert!(
            warnings.contains(SpoofWarning::LocalPartRestrictionLevel),
            "Latin and Cyrillic"
        );
    }

    #[test]
    fn arabic_indic_and_ascii_digits_together_are_flagged() {
        let warnings = local_part("a\u{660}0@example.com").spoof_warnings();
        assert!(
            warnings.contains(SpoofWarning::LocalPartMixedNumbers),
            "two zeros: U+0660 and U+0030"
        );
    }

    #[test]
    fn a_name_with_an_isolate_override_is_flagged() {
        assert_eq!(
            name("a\u{2066}b").spoof_warnings(),
            SpoofWarning::NameBidiControl,
            "LEFT-TO-RIGHT ISOLATE holds state"
        );
    }

    #[test]
    fn lrm_in_a_name_is_not_flagged() {
        assert_eq!(
            name("a\u{200e}b").spoof_warnings(),
            EnumSet::empty(),
            "LEFT-TO-RIGHT MARK"
        );
        assert_eq!(
            name("\u{5d0}\u{200f}\u{61c}b").spoof_warnings(),
            EnumSet::empty(),
            "RIGHT-TO-LEFT MARK and ARABIC LETTER MARK"
        );
    }

    #[test]
    fn five_nonspacing_marks_in_a_name_are_flagged() {
        assert_eq!(
            name("a\u{300}\u{301}\u{302}\u{303}\u{304}").spoof_warnings(),
            SpoofWarning::NameNonspacingMarks,
            "five different marks in a row"
        );
    }

    #[test]
    fn two_equal_nonspacing_marks_in_a_row_are_flagged() {
        assert_eq!(
            name("a\u{301}\u{301}").spoof_warnings(),
            SpoofWarning::NameNonspacingMarks,
            "the same mark twice"
        );
    }

    #[test]
    fn latin_with_one_other_recommended_script_is_not_flagged() {
        assert_eq!(
            domain("abc\u{926}\u{935}.example").spoof_warnings(),
            EnumSet::empty(),
            "Latin and Devanagari in one label are moderately restrictive"
        );
        assert!(
            !local_part("abc\u{926}\u{935}@example.com")
                .spoof_warnings()
                .contains(SpoofWarning::LocalPartRestrictionLevel),
            "Latin and Devanagari in a local part are moderately restrictive"
        );
    }
}
