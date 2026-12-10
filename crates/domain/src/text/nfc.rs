// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Normalisation of names to NFC (UAX #15).

use std::borrow::Cow;

use icu_normalizer::ComposingNormalizerBorrowed;

/// `text` in NFC, borrowed when it is in NFC already, as most text is.
pub(super) fn to_nfc(text: &str) -> Cow<'_, str> {
    ComposingNormalizerBorrowed::new_nfc().normalize(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nfc_composes_and_keeps_compatibility_forms() {
        assert_eq!(
            to_nfc("e\u{301}"),
            "\u{e9}",
            "a letter and its mark compose"
        );
        assert_eq!(
            to_nfc("\u{fb01}"),
            "\u{fb01}",
            "NFC keeps a ligature, which NFKC splits"
        );
        assert!(
            matches!(to_nfc("abc"), Cow::Borrowed(_)),
            "text in NFC is not copied"
        );
    }
}
