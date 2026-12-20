// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Keywords, the flags a message carries, such as `$seen`.
//!
//! The set of keywords is open: servers and other clients add their own, and the IANA registry of
//! RFC 5788 grows. A keyword this crate knows is held as a [`KnownKeyword`], and any other as its
//! name, which is private content, since a user may name a keyword after anything.

use core::fmt;
use core::str::FromStr as _;

use crate::parsed::{ByteOffset, Parsed, Tolerance, Tolerated};
use crate::problems::Problems;

/// The most octets a keyword holds, the limit RFC 8621 §4.1.1 sets.
pub const KEYWORD_MAX_OCTETS: usize = 255;

/// Why text is not a keyword.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum KeywordError {
    /// The text is empty, which a keyword never is.
    #[error("a keyword is never empty")]
    Empty,
    /// The text is longer than [`KEYWORD_MAX_OCTETS`].
    #[error("a keyword is longer than {KEYWORD_MAX_OCTETS} octets")]
    TooLong,
    /// The text holds a character outside the printable ASCII that a keyword allows, or one of
    /// the characters `( ) { ] % * " \`.
    #[error("a keyword holds a character it may not hold, at octet {}", offset.get())]
    Forbidden {
        /// The first octet of the first such character.
        offset: ByteOffset,
    },
    /// The text holds an upper-case letter, which a keyword typed by the user may not hold.
    #[error("a keyword holds an upper-case letter, at octet {}", offset.get())]
    UpperCase {
        /// The first upper-case letter.
        offset: ByteOffset,
    },
    /// The text names no [`KnownKeyword`]. Only reading a known keyword gives it: any other
    /// keyword that keeps the grammar is a [`Keyword::Other`].
    #[error("the text names no keyword this crate knows")]
    Unknown,
}

/// A keyword this crate knows, from RFC 8621 §4.1.1 and the registry of RFC 5788.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    strum::Display,
    strum::EnumString,
    strum::EnumIter,
    strum::IntoStaticStr,
)]
#[strum(parse_err_ty = Problems<KeywordError>, parse_err_fn = unknown_keyword)]
pub enum KnownKeyword {
    /// The message is a draft.
    #[strum(serialize = "$draft")]
    Draft,
    /// The message has been read.
    #[strum(serialize = "$seen")]
    Seen,
    /// The message is flagged for attention.
    #[strum(serialize = "$flagged")]
    Flagged,
    /// The message has been replied to.
    #[strum(serialize = "$answered")]
    Answered,
    /// The message has been forwarded.
    #[strum(serialize = "$forwarded")]
    Forwarded,
    /// The message is very likely phishing.
    #[strum(serialize = "$phishing")]
    Phishing,
    /// The message is spam.
    #[strum(serialize = "$junk")]
    Junk,
    /// The message is not spam.
    #[strum(serialize = "$notjunk")]
    NotJunk,
}

impl KnownKeyword {
    /// The keyword's text, as a server sends it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.into()
    }
}

/// The error of reading text that names no [`KnownKeyword`], which carries nothing of the text.
fn unknown_keyword(_text: &str) -> Problems<KeywordError> {
    Problems::from(KeywordError::Unknown)
}

/// The name of a keyword this crate does not know: 1 to [`KEYWORD_MAX_OCTETS`] octets of
/// printable ASCII in lower case, without `( ) { ] % * " \`, and never the name of a
/// [`KnownKeyword`].
///
/// Only [`Keyword`]'s constructors make one, so that a known name is never held here.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeywordName(Box<str>);

impl KeywordName {
    /// The name's text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for KeywordName {
    /// Writes the type's name only, since the name is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeywordName")
    }
}

/// A keyword a message carries.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Keyword {
    /// A keyword this crate knows.
    Known(KnownKeyword),
    /// Any other keyword.
    Other(KeywordName),
}

impl Keyword {
    /// The keyword typed by the user.
    ///
    /// # Errors
    ///
    /// [`KeywordError::Empty`] when the text is empty, [`KeywordError::TooLong`] when it holds
    /// more than [`KEYWORD_MAX_OCTETS`] octets, and otherwise, at the first octet that breaks a
    /// rule, [`KeywordError::Forbidden`] or [`KeywordError::UpperCase`].
    pub fn typed(text: &str) -> Result<Self, Problems<KeywordError>> {
        if let Some(error) = grammar_error(text, KEYWORD_MAX_OCTETS) {
            return Err(Problems::from(error));
        }
        Ok(Self::from_valid(text))
    }

    /// The keyword sent by a server.
    ///
    /// RFC 8621 §4.1.1 has a server send keywords in lower case, but a keyword is case
    /// insensitive, so text with upper case is lowered and read, with one
    /// [`Tolerance::Lowered`] at offset 0. A known name in any case is read as known.
    ///
    /// # Errors
    ///
    /// [`KeywordError::Empty`] when the text is empty, [`KeywordError::TooLong`] when it holds
    /// more than [`KEYWORD_MAX_OCTETS`] octets, and [`KeywordError::Forbidden`] at the first
    /// octet a keyword may not hold.
    pub fn received(text: &str) -> Result<Parsed<Self>, Problems<KeywordError>> {
        match grammar_error(text, KEYWORD_MAX_OCTETS) {
            None => Ok(Parsed::new(Self::from_valid(text), Vec::new())),
            // Upper case is found only once the length is within the bound, so the copy made to
            // lower it is short. Lowering ASCII keeps every octet where it was, so an offset in
            // the lowered text is an offset in the text as sent.
            Some(KeywordError::UpperCase { offset: _ }) => {
                let lowered = text.to_ascii_lowercase();
                if let Some(error) = grammar_error(&lowered, KEYWORD_MAX_OCTETS) {
                    return Err(Problems::from(error));
                }
                Ok(Parsed::new(
                    Self::from_valid(&lowered),
                    vec![Tolerated::new(Tolerance::Lowered, ByteOffset::new(0))],
                ))
            }
            Some(
                error @ (KeywordError::Empty
                | KeywordError::TooLong
                | KeywordError::Forbidden { offset: _ }
                | KeywordError::Unknown),
            ) => Err(Problems::from(error)),
        }
    }

    /// The keyword's text, in lower case.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Known(known) => known.as_str(),
            Self::Other(name) => name.as_str(),
        }
    }

    /// The keyword of text that meets the grammar, known when its name is.
    fn from_valid(text: &str) -> Self {
        KnownKeyword::from_str(text).map_or_else(
            |_unknown| Self::Other(KeywordName(Box::from(text))),
            Self::Known,
        )
    }
}

impl fmt::Debug for Keyword {
    /// Writes a known keyword in full and hides the name of any other, which is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Known(known) => f.debug_tuple("Known").field(known).finish(),
            Self::Other(_) => f.write_str("Other(<private>)"),
        }
    }
}

/// The first rule of the keyword grammar of RFC 8621 §4.1.1 that `text` breaks, with upper case
/// counted as broken, or `None` when it meets them all.
///
/// The length is checked first, then each octet in order, so that the error names the first
/// octet that is wrong. Mailbox roles share this grammar.
pub(crate) fn grammar_error(text: &str, max_octets: usize) -> Option<KeywordError> {
    if text.is_empty() {
        return Some(KeywordError::Empty);
    }
    if text.len() > max_octets {
        return Some(KeywordError::TooLong);
    }
    text.bytes().enumerate().find_map(|(index, byte)| {
        let offset = ByteOffset::new(index);
        if !matches!(byte, 0x21..=0x7e) || b"(){]%*\"\\".contains(&byte) {
            Some(KeywordError::Forbidden { offset })
        } else if byte.is_ascii_uppercase() {
            Some(KeywordError::UpperCase { offset })
        } else {
            None
        }
    })
}

/// Checks the keyword reader on one arbitrary input.
///
/// Bytes that are not UTF-8, and text that is not a keyword, are accepted without complaint. A
/// keyword that is read must read again from its own text as the same keyword with no tolerance,
/// on both paths, and must be known exactly when its name is. A fuzz target and the replay of its
/// corpus call it, so that both check one law.
///
/// # Panics
///
/// When a keyword read from the bytes does not read back the same from its own text, or is held
/// as unknown under a known name.
pub fn fuzz_one(bytes: &[u8]) {
    let Ok(text) = core::str::from_utf8(bytes) else {
        return;
    };
    let Ok(parsed) = Keyword::received(text) else {
        return;
    };
    let keyword = parsed.value();
    assert_eq!(
        Keyword::received(keyword.as_str()),
        Ok(Parsed::new(keyword.clone(), Vec::new())),
        "a received keyword's text must read again as the same keyword, with no tolerance",
    );
    assert_eq!(
        Keyword::typed(keyword.as_str()).as_ref(),
        Ok(keyword),
        "a received keyword's text must be accepted as typed",
    );
    assert_eq!(
        KnownKeyword::from_str(keyword.as_str()).is_ok(),
        matches!(keyword, Keyword::Known(_)),
        "a keyword is known exactly when its name is",
    );
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator as _;

    use super::*;

    #[test]
    fn text_that_names_no_known_keyword_is_refused_with_the_module_error() {
        assert_eq!(
            "$unknown".parse::<KnownKeyword>(),
            Err(Problems::from(KeywordError::Unknown)),
            "the text is not a known keyword, and the error carries none of it",
        );
    }

    fn at(offset: usize) -> ByteOffset {
        ByteOffset::new(offset)
    }

    #[test]
    fn the_eight_known_keywords_read_as_known() {
        let names = [
            "$draft",
            "$seen",
            "$flagged",
            "$answered",
            "$forwarded",
            "$phishing",
            "$junk",
            "$notjunk",
        ];
        let known: Vec<KnownKeyword> = KnownKeyword::iter().collect();
        assert_eq!(known.len(), names.len(), "eight keywords are known");
        for (name, expected) in names.into_iter().zip(known) {
            assert_eq!(
                Keyword::typed(name),
                Ok(Keyword::Known(expected)),
                "a known name typed is known"
            );
            assert_eq!(
                Keyword::received(name),
                Ok(Parsed::new(Keyword::Known(expected), Vec::new())),
                "a known name received is known, with no tolerance",
            );
            assert_eq!(expected.as_str(), name, "the text is the registry's");
        }
    }

    #[test]
    fn an_upper_case_known_keyword_from_a_server_is_known_and_lowered() {
        assert_eq!(
            Keyword::received("$Seen"),
            Ok(Parsed::new(
                Keyword::Known(KnownKeyword::Seen),
                vec![Tolerated::new(Tolerance::Lowered, at(0))],
            )),
            "an upper-case known name is known, never other",
        );
        let custom = Keyword::received("Custom-FLAG").unwrap();
        assert_eq!(
            custom.value().as_str(),
            "custom-flag",
            "any keyword is lowered"
        );
        assert_eq!(
            custom.tolerances(),
            [Tolerated::new(Tolerance::Lowered, at(0))],
            "one lowering is reported, at the start",
        );
    }

    #[test]
    fn an_upper_case_keyword_typed_by_the_user_is_refused() {
        assert_eq!(
            Keyword::typed("$Seen"),
            Err(Problems::from(KeywordError::UpperCase { offset: at(1) })),
            "upper case typed is refused at the first upper-case letter",
        );
        assert_eq!(
            Keyword::typed("a(B"),
            Err(Problems::from(KeywordError::Forbidden { offset: at(1) })),
            "the first octet that is wrong is the one named",
        );
    }

    #[test]
    fn a_keyword_holds_1_to_255_octets() {
        assert_eq!(KEYWORD_MAX_OCTETS, 255, "the bound of RFC 8621");
        let at_bound = "a".repeat(KEYWORD_MAX_OCTETS);
        let past = "a".repeat(KEYWORD_MAX_OCTETS + 1);
        assert_eq!(
            Keyword::typed("a").map(|keyword| keyword.as_str().len()),
            Ok(1)
        );
        assert_eq!(
            Keyword::typed(&at_bound).map(|keyword| keyword.as_str().len()),
            Ok(255)
        );
        let empty = Problems::from(KeywordError::Empty);
        let too_long = Problems::from(KeywordError::TooLong);
        assert_eq!(Keyword::typed(""), Err(empty.clone()), "empty typed");
        assert_eq!(Keyword::received(""), Err(empty), "empty received");
        assert_eq!(Keyword::typed(&past), Err(too_long.clone()), "past typed");
        assert_eq!(
            Keyword::received(&past.to_ascii_uppercase()),
            Err(too_long),
            "past the bound is refused before any lowering",
        );
    }

    #[test]
    fn each_forbidden_character_is_refused_at_its_offset() {
        for forbidden in [
            "(", ")", "{", "]", "%", "*", "\"", "\\", " ", "\u{7f}", "\u{e9}",
        ] {
            let text = format!("ab{forbidden}c");
            let refused = Err(Problems::from(KeywordError::Forbidden { offset: at(2) }));
            assert_eq!(Keyword::typed(&text), refused, "refused typed");
            assert_eq!(
                Keyword::received(&text).map(Parsed::into_value),
                refused,
                "refused received"
            );
            assert_eq!(
                Keyword::received(&format!("AB{forbidden}c")).map(Parsed::into_value),
                refused,
                "lowering does not hide a forbidden character",
            );
        }
    }

    #[test]
    fn an_unknown_keyword_debug_prints_no_content() {
        let secret = Keyword::typed("secret").unwrap();
        assert_eq!(
            format!("{secret:?}"),
            "Other(<private>)",
            "the name is hidden"
        );
        let Keyword::Other(name) = &secret else {
            panic!("an unknown name is other");
        };
        assert_eq!(format!("{name:?}"), "KeywordName", "the name is hidden");
        assert_eq!(
            format!("{:?}", Keyword::Known(KnownKeyword::Seen)),
            "Known(Seen)",
            "a known keyword is written in full",
        );
    }

    #[test]
    fn fuzz_one_accepts_what_is_not_a_keyword() {
        fuzz_one(&[0xff, 0xfe]);
        fuzz_one(b"");
        fuzz_one(b"a b");
        fuzz_one(b"$SEEN");
        fuzz_one(b"$custom");
    }

    #[test]
    fn keyword_text_form() {
        let text = ["$seen", "$custom"]
            .into_iter()
            .map(|name| Keyword::typed(name).unwrap().as_str().to_owned())
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("keyword_text_form", text);
    }
}
