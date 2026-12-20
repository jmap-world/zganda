// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The rules of the e-mail security profile of UTS #39 §3.3, for the domain-part, the local-part
//! and the quoted-string-part of an address, written on the primitives `unicode-security` and the
//! ICU property data give.

use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};
use icu_properties::props::{BidiControl, GeneralCategory, NumericType, XidStart};
use icu_properties::{CodePointMapData, CodePointSetData};
use unicode_security::{
    GeneralSecurityProfile as _, RestrictionLevel, RestrictionLevelDetection as _,
};

use crate::address::is_ascii_atext;

/// The highest restriction level of UTS #39 §5.2 that the profile accepts, which §3.3 leaves to
/// the implementation. Moderately Restrictive allows Latin with one other Recommended script
/// except Cyrillic and Greek, whose letters look most like Latin ones. It is the highest of the
/// three levels that UTR #36 §2.10 finds useful for domain names.
const PROFILE_RESTRICTION_LEVEL: RestrictionLevel = RestrictionLevel::ModeratelyRestrictive;

/// The most nonspacing marks (gc=Mn or gc=Me) in a row that UTS #39 §3.3 and §5.4 allow in a
/// quoted-string-part.
const NONSPACING_MARKS_MAX: usize = 4;

/// The bidirectional controls that UTS #39 §3.3 allows in a quoted-string-part: LRM, RLM and
/// ALM, which hold no state and so cannot reorder text outside the quotes.
const STATELESS_BIDI_CONTROLS: [char; 3] = ['\u{200e}', '\u{200f}', '\u{61c}'];

/// The most code points the search for a digit's zero steps back over.
///
/// The longest run of adjacent decimal digits, U+1D7CE to U+1D7FF, holds 50; this allows twice
/// that, so that a later version of Unicode that adds a run beside it is still read right.
const DIGIT_WALK_MAX: u32 = 100;

/// Whether a label of a domain name's Unicode form is above the profile's restriction level.
///
/// UTS #39 §3.2 lets an implementation apply the restriction levels of §5.2 to domain names. They
/// are applied to each label, the unit IDNA checks, so that a name in one script under an ASCII
/// top-level domain, such as Cyrillic under `.com`, is not taken for a mix of scripts.
pub(super) fn domain_above_level(unicode: &str) -> bool {
    unicode
        .split('.')
        .any(|label| label.detect_restriction_level() > PROFILE_RESTRICTION_LEVEL)
}

/// Whether a local part is in NFKC, as UTS #39 §3.3 asks.
pub(super) fn is_nfkc(content: &str) -> bool {
    ComposingNormalizerBorrowed::new_nfkc().is_normalized(content)
}

/// Whether a local part is above the profile's restriction level.
pub(super) fn local_part_above_level(content: &str) -> bool {
    local_part_restriction_level(content) > PROFILE_RESTRICTION_LEVEL
}

/// Whether the local part holds a character above U+007F that §3.3's extended `atext` refuses:
/// one whose `Identifier_Status` is not Allowed in the General Security Profile (UTS #39 §3.1),
/// or, as the first character, one that is not `XID_Start` (UAX #31). A bidirectional control or
/// another format character is refused here.
pub(super) fn has_character_not_allowed(content: &str) -> bool {
    let starts_badly = content.chars().next().is_some_and(|first| {
        !first.is_ascii() && !CodePointSetData::new::<XidStart>().contains(first)
    });
    starts_badly
        || content
            .chars()
            .any(|character| !character.is_ascii() && !character.identifier_allowed())
}

/// The restriction level of UTS #39 §5.2 of a local part, with §3.3's extended `atext` and the
/// dot as its identifier profile.
///
/// `unicode-security` measures against the General Security Profile, which leaves out ASCII
/// symbols that `atext` allows, such as `+`. Each of them has the script Common, which changes no
/// set of scripts, so leaving them out of the text gives the level the e-mail profile gives.
fn local_part_restriction_level(content: &str) -> RestrictionLevel {
    let in_general_profile: String = content
        .chars()
        .filter(|character| !is_atext_outside_general_profile(*character))
        .collect();
    in_general_profile.as_str().detect_restriction_level()
}

/// Whether `character` is ASCII `atext` whose `Identifier_Status` is not Allowed.
fn is_atext_outside_general_profile(character: char) -> bool {
    u8::try_from(character).is_ok_and(is_ascii_atext) && !character.identifier_allowed()
}

/// Whether the text holds digits of more than one decimal number system, as UTS #39 §5.3's
/// `Mixed_Number_Detection` finds: each digit is mapped to the zero of its system, and more than
/// one zero means mixed systems.
pub(super) fn has_mixed_numbers(text: &str) -> bool {
    let mut zeros = text.chars().filter_map(digit_zero);
    let Some(first) = zeros.next() else {
        return false;
    };
    zeros.any(|zero| zero != first)
}

/// The code point of the zero of `character`'s decimal number system, when it is a decimal digit.
///
/// The ICU data gives a digit's `Numeric_Type` but not its value. The Unicode Character Encoding
/// Stability Policy guarantees that characters with `Numeric_Type=Decimal` come only in runs of ten
/// adjacent code points, with the values 0 to 9 in order. Runs can sit next to each other, as the
/// five runs of mathematical digits from U+1D7CE do, so the zero is found from the start of the
/// whole chain of adjacent digits: it lies a multiple of ten after that start.
///
/// When the chain is longer than [`DIGIT_WALK_MAX`], which no version of Unicode yet has, the
/// digit is its own system, so that the check warns too often rather than too rarely.
fn digit_zero(character: char) -> Option<u32> {
    let numeric = CodePointMapData::<NumericType>::new();
    let is_digit = |code_point: u32| numeric.get32(code_point) == NumericType::Decimal;
    let code_point = u32::from(character);
    if !is_digit(code_point) {
        return None;
    }
    let mut start = code_point;
    for _ in 0..DIGIT_WALK_MAX {
        match start.checked_sub(1) {
            Some(previous) if is_digit(previous) => start = previous,
            _ => {
                let value = code_point.checked_sub(start)?.checked_rem(10)?;
                return code_point.checked_sub(value);
            }
        }
    }
    Some(code_point)
}

/// Whether the name holds a bidirectional control that holds state, which UTS #39 §3.3 refuses
/// in a quoted-string-part since it can reorder the text outside the quotes.
pub(super) fn has_stateful_bidi_control(text: &str) -> bool {
    let bidi_control = CodePointSetData::new::<BidiControl>();
    text.chars().any(|character| {
        bidi_control.contains(character) && !STATELESS_BIDI_CONTROLS.contains(&character)
    })
}

/// Whether the name holds more than [`NONSPACING_MARKS_MAX`] nonspacing marks (gc=Mn or gc=Me)
/// in a row, or one nonspacing mark twice in a row (UTS #39 §3.3).
///
/// UTS #39 §5.4 states that a nonspacing mark here is gc=Mn or gc=Me, as in the core
/// specification, so an enclosing mark such as U+20DD COMBINING ENCLOSING CIRCLE counts too.
///
/// The marks are counted in NFD. A name is held in NFC, where a letter and its first mark may be
/// one precomposed character, so that `é` followed by U+0301 shows two acute accents while NFC
/// holds only one mark.
pub(super) fn has_suspicious_nonspacing_marks(text: &str) -> bool {
    let category = CodePointMapData::<GeneralCategory>::new();
    let mut run: usize = 0;
    let mut previous_mark = None;
    for character in DecomposingNormalizerBorrowed::new_nfd().normalize_iter(text.chars()) {
        if matches!(
            category.get(character),
            GeneralCategory::NonspacingMark | GeneralCategory::EnclosingMark
        ) {
            run = run.saturating_add(1);
            if run > NONSPACING_MARKS_MAX || previous_mark == Some(character) {
                return true;
            }
            previous_mark = Some(character);
        } else {
            run = 0;
            previous_mark = None;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `code_point` has `Numeric_Type=Decimal`.
    fn is_digit(code_point: u32) -> bool {
        CodePointMapData::<NumericType>::new().get32(code_point) == NumericType::Decimal
    }

    #[test]
    fn every_chain_of_adjacent_digits_fits_the_walk() {
        let mut longest: u32 = 0;
        let mut run: u32 = 0;
        for code_point in 0..=u32::from(char::MAX) {
            if is_digit(code_point) {
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
        }
        assert_eq!(longest % 10, 0, "digits come in runs of ten");
        assert!(
            longest < DIGIT_WALK_MAX,
            "the walk finds the start of every chain"
        );
    }

    #[test]
    fn every_digit_maps_to_a_zero_within_nine_below_it() {
        for character in (0..=u32::from(char::MAX)).filter_map(char::from_u32) {
            if let Some(zero) = digit_zero(character) {
                let distance = u32::from(character) - zero;
                assert!(distance < 10, "a digit lies at most nine after its zero");
                assert!(is_digit(zero), "the zero is a digit");
                assert!(
                    !is_digit(zero - 1)
                        || digit_zero(char::from_u32(zero - 1).unwrap()) != Some(zero),
                    "the code point before a zero belongs to another system"
                );
            }
        }
    }

    #[test]
    fn ascii_and_arabic_indic_zeros_are_found() {
        assert_eq!(digit_zero('7'), Some(0x30), "an ASCII digit");
        assert_eq!(
            digit_zero('\u{0669}'),
            Some(0x660),
            "ARABIC-INDIC DIGIT NINE"
        );
        assert_eq!(digit_zero('a'), None, "a letter is no digit");
        assert_eq!(
            digit_zero('\u{bd}'),
            None,
            "a fraction is not a decimal digit"
        );
    }

    #[test]
    fn digits_of_two_adjacent_runs_are_mixed() {
        // U+1D7CE to U+1D7D7 are MATHEMATICAL BOLD DIGITS, U+1D7D8 to U+1D7E1 the double-struck
        // ones that follow them directly.
        assert_eq!(digit_zero('\u{1d7d7}'), Some(0x1d7ce), "bold nine");
        assert_eq!(digit_zero('\u{1d7d8}'), Some(0x1d7d8), "double-struck zero");
        assert_eq!(
            digit_zero('\u{1d7ff}'),
            Some(0x1d7f6),
            "the last monospace nine"
        );
        assert!(
            has_mixed_numbers("\u{1d7d7}\u{1d7d8}"),
            "one digit of each of two neighbouring runs"
        );
        assert!(
            !has_mixed_numbers("\u{1d7d8}\u{1d7e1}"),
            "two digits of one run"
        );
    }

    #[test]
    fn digits_of_one_system_are_not_mixed() {
        assert!(!has_mixed_numbers("a2026"), "ASCII digits only");
        assert!(!has_mixed_numbers("abc"), "no digits");
        assert!(
            !has_mixed_numbers("\u{660}\u{669}"),
            "two Arabic-Indic digits"
        );
        assert!(
            has_mixed_numbers("\u{660}\u{6f0}"),
            "Arabic-Indic and extended Arabic-Indic zeros, which look alike"
        );
    }

    #[test]
    fn four_nonspacing_marks_are_allowed() {
        assert!(
            !has_suspicious_nonspacing_marks("a\u{300}\u{301}\u{302}\u{303}"),
            "four different marks"
        );
        assert!(
            has_suspicious_nonspacing_marks("\u{e9}\u{301}"),
            "a precomposed letter and its own mark again, counted in NFD"
        );
    }

    #[test]
    fn enclosing_marks_count_as_nonspacing_marks() {
        assert!(
            has_suspicious_nonspacing_marks("a\u{20dd}\u{20dd}"),
            "COMBINING ENCLOSING CIRCLE twice"
        );
        assert!(
            has_suspicious_nonspacing_marks("a\u{300}\u{301}\u{20dd}\u{302}\u{303}"),
            "an enclosing mark inside a run of five does not end the run"
        );
    }

    #[test]
    fn an_atext_symbol_does_not_raise_the_restriction_level() {
        assert_eq!(
            local_part_restriction_level("a+b"),
            RestrictionLevel::ASCIIOnly,
            "a plus sign is atext"
        );
        assert_eq!(
            local_part_restriction_level("a b"),
            RestrictionLevel::Unrestricted,
            "a space is outside the profile"
        );
    }
}
