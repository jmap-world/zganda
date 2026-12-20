// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Text of the mail domain: names, subjects, previews, and the keys that compare them.
//!
//! Names are held in NFC, so that two names that differ only in how a character is encoded are
//! one value. Subjects and previews are kept as sent, since they are shown as the sender wrote
//! them. Every text type has a bound in octets; text read from a server past its bound is cut at
//! a grapheme cluster boundary, so that no cut splits what the reader sees as one character.
//!
//! Each text is private content: its `Debug` form names its type only, and it has no `Display`.
//! Its text is reached by [`as_str`](MailboxName::as_str).

use unicode_segmentation::UnicodeSegmentation as _;

mod account_name;
mod display_name;
mod mailbox_name;
mod match_key;
mod nfc;
mod preview;
mod subject;

pub use account_name::{ACCOUNT_NAME_MAX_OCTETS, AccountName};
pub use display_name::{DISPLAY_NAME_MAX_OCTETS, DisplayName};
pub use mailbox_name::{MAILBOX_NAME_MAX_OCTETS, MailboxName};
pub use match_key::MatchKey;
pub use preview::{PREVIEW_MAX_OCTETS, Preview};
pub use subject::{SUBJECT_MAX_OCTETS, Subject};

/// Why text is not a value of this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum TextError {
    /// The text is empty, which a name never is.
    #[error("a name is never empty")]
    Empty,
    /// The text is longer than its type's bound, or, read from a server, its first grapheme
    /// cluster alone is.
    #[error("the text is longer than its type holds")]
    TooLong,
}

/// Defines a name: text in NFC that is not empty and holds at most `$max` octets.
macro_rules! name {
    ($(#[$meta:meta])* $name:ident, $max:ident) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(transparent)]
        pub struct $name(Box<str>);

        impl $name {
            /// The name typed by the user, in NFC.
            ///
            /// The text is normalised first, so the bound applies to the NFC text. Text longer
            /// than [`RECEIVED_NAME_INPUT_FACTOR`](crate::text::RECEIVED_NAME_INPUT_FACTOR) times
            /// the bound is refused before it is normalised, so that the work is bounded: NFC
            /// makes text at most 3.5 times shorter, so such text is past the bound in NFC too.
            ///
            /// # Errors
            ///
            /// [`TextError::Empty`](crate::text::TextError::Empty) when the text is empty, and
            #[doc = concat!("[`TextError::TooLong`](crate::text::TextError::TooLong) when its NFC form holds more than [`", stringify!($max), "`] octets.")]
            pub fn typed(
                text: &str,
            ) -> Result<Self, $crate::problems::Problems<$crate::text::TextError>> {
                // Saturating: a bound too large to multiply leaves every input to the check
                // after normalising, which no real bound comes near.
                if text.len() > $max.saturating_mul($crate::text::RECEIVED_NAME_INPUT_FACTOR) {
                    return Err($crate::problems::Problems::from(
                        $crate::text::TextError::TooLong,
                    ));
                }
                let normal = $crate::text::nfc::to_nfc(text);
                if normal.is_empty() {
                    return Err($crate::problems::Problems::from(
                        $crate::text::TextError::Empty,
                    ));
                }
                if normal.len() > $max {
                    return Err($crate::problems::Problems::from(
                        $crate::text::TextError::TooLong,
                    ));
                }
                Ok(Self(Box::from(normal)))
            }

            /// The name sent by a server, in NFC.
            ///
            /// The text is normalised first, then cut at the last grapheme cluster boundary
            /// within the bound. A cut is reported as a
            /// [`Tolerance::TextCut`](crate::parsed::Tolerance::TextCut) whose offset is the
            /// octet in the NFC text where the cut falls, not an octet of the text as sent.
            ///
            /// # Errors
            ///
            /// [`TextError::Empty`](crate::text::TextError::Empty) when the text is empty, and
            /// [`TextError::TooLong`](crate::text::TextError::TooLong) when its first grapheme
            /// cluster alone is longer than the bound, so that no cut leaves a name.
            pub fn received(
                text: &str,
            ) -> Result<
                $crate::parsed::Parsed<Self>,
                $crate::problems::Problems<$crate::text::TextError>,
            > {
                let (kept, tolerances) = $crate::text::read_received_name(text, $max)?;
                Ok($crate::parsed::Parsed::new(Self(kept), tolerances))
            }

            /// The name's text, in NFC.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// The key that compares this name with others without regard to case or
            /// compatibility forms.
            #[must_use]
            pub fn match_key(&self) -> $crate::text::MatchKey {
                $crate::text::MatchKey::of(&self.0)
            }
        }

        impl core::fmt::Debug for $name {
            /// Writes the type's name only, since the name is private content.
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(stringify!($name))
            }
        }
    };
}

/// Defines text kept as sent: never normalised, possibly empty, at most `$max` octets.
macro_rules! as_sent {
    ($(#[$meta:meta])* $name:ident, $max:ident) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(transparent)]
        pub struct $name(Box<str>);

        impl $name {
            /// The text typed by the user, kept as typed.
            ///
            /// # Errors
            ///
            #[doc = concat!("[`TextError::TooLong`](crate::text::TextError::TooLong) when the text holds more than [`", stringify!($max), "`] octets.")]
            pub fn typed(
                text: &str,
            ) -> Result<Self, $crate::problems::Problems<$crate::text::TextError>> {
                if text.len() > $max {
                    return Err($crate::problems::Problems::from(
                        $crate::text::TextError::TooLong,
                    ));
                }
                Ok(Self(Box::from(text)))
            }

            /// The text sent by a server, kept as sent but cut at the last grapheme cluster
            /// boundary within the bound.
            ///
            /// A cut is reported as a [`Tolerance::TextCut`](crate::parsed::Tolerance::TextCut)
            /// at the octet where it falls. Text whose first cluster alone is past the bound
            /// becomes empty text, which this type holds. Finding the cut reads the text up to
            /// the end of the cluster that crosses the bound, which in one cluster as long as the
            /// text is linear in the text's length; nothing past the bound is copied.
            pub fn received(text: &str) -> $crate::parsed::Parsed<Self> {
                let (kept, tolerances) = $crate::text::cut_received(text, $max);
                $crate::parsed::Parsed::new(Self(Box::from(kept)), tolerances)
            }

            /// The text, as it was given.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl core::fmt::Debug for $name {
            /// Writes the type's name only, since the text is private content.
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(stringify!($name))
            }
        }
    };
}

use as_sent;
use name;

/// The longest prefix of whole grapheme clusters of `text` that holds at most `max_octets`
/// octets.
///
/// Clusters are the extended ones of UAX #29, which keep a letter with its combining marks, an
/// emoji sequence joined by ZWJ, and a Hangul syllable written in jamo together, so that a cut
/// never splits what the reader sees as one character. When the first cluster alone is longer
/// than `max_octets`, the prefix is empty.
///
/// The text is read up to the end of the cluster that crosses `max_octets`, since that cluster's
/// start is found only at its end. A cluster has no length limit, so one that runs to the end of
/// the text (a letter with a million combining marks) is read whole: the time is linear in the
/// text's length, and nothing is copied or allocated.
pub(crate) fn cut_at_grapheme(text: &str, max_octets: usize) -> &str {
    if text.len() <= max_octets {
        return text;
    }
    // The text is longer than the bound, so the end of the text is not a boundary within it, and
    // the last boundary within it is the start of some cluster. The first cluster starts at 0.
    let end = text
        .grapheme_indices(true)
        .map(|(start, _cluster)| start)
        .take_while(|start| *start <= max_octets)
        .last()
        .unwrap_or(0);
    text.get(..end).unwrap_or_default()
}

/// Cuts text read from a server to `max_octets`, and the tolerance to report when it was cut.
pub(crate) fn cut_received(text: &str, max_octets: usize) -> (&str, Vec<crate::parsed::Tolerated>) {
    let kept = cut_at_grapheme(text, max_octets);
    let tolerances = if kept.len() < text.len() {
        vec![crate::parsed::Tolerated::new(
            crate::parsed::Tolerance::TextCut,
            crate::parsed::ByteOffset::new(kept.len()),
        )]
    } else {
        Vec::new()
    };
    (kept, tolerances)
}

/// How many times its bound a name sent by a server is cut to, at a grapheme cluster boundary,
/// before it is normalised, so that the work of normalising it is bounded however long the text
/// a server sends.
///
/// NFC makes text at most 3.5 times shorter, which is less than four. The largest case is U+1FBE
/// GREEK PROSGEGRAMMENI followed by U+0308 and U+0301: seven octets, whose NFC is U+0390, two
/// octets. U+1FBE becomes U+03B9 on its own, and that letter then composes with both marks. A
/// Hangul syllable sent as three conjoining jamo, nine octets to three, shrinks three times. So
/// the part of a name that is kept, at most the bound in NFC, comes from at most 3.5 times the
/// bound of input. The text up to and including a cluster that crosses four times the bound is
/// longer than the bound in NFC, so that cluster is never kept, and cutting the input before it
/// changes nothing that is. A factor of three would change names.
pub const RECEIVED_NAME_INPUT_FACTOR: usize = 4;

/// A name sent by a server, in NFC and cut at the last grapheme cluster boundary within
/// `max_octets`, and the cut reported, if there was one.
///
/// The input is first cut to [`RECEIVED_NAME_INPUT_FACTOR`] times `max_octets`, which gives the
/// same name as normalising the whole input would.
fn read_received_name(
    text: &str,
    max_octets: usize,
) -> Result<(Box<str>, Vec<crate::parsed::Tolerated>), crate::problems::Problems<TextError>> {
    if text.is_empty() {
        return Err(crate::problems::Problems::from(TextError::Empty));
    }
    // Saturating: a bound too large to multiply leaves the input whole, which no real bound
    // comes near.
    let work_octets = max_octets.saturating_mul(RECEIVED_NAME_INPUT_FACTOR);
    let bounded = cut_at_grapheme(text, work_octets);
    let normal = nfc::to_nfc(bounded);
    let (kept, mut tolerances) = cut_received(&normal, max_octets);
    // NFC of text that is not empty is never empty, so nothing kept means the first cluster alone
    // is longer than the bound in NFC, whether or not the input was cut first.
    if kept.is_empty() {
        return Err(crate::problems::Problems::from(TextError::TooLong));
    }
    if tolerances.is_empty() && bounded.len() < text.len() {
        // Only the first cut removed text, so the name was cut where the kept text ends.
        tolerances.push(crate::parsed::Tolerated::new(
            crate::parsed::Tolerance::TextCut,
            crate::parsed::ByteOffset::new(kept.len()),
        ));
    }
    // A prefix of NFC text that ends at a grapheme cluster boundary is NFC too: the marks that
    // could compose with or reorder around the last character belong to its cluster, so they are
    // either all kept or all cut.
    Ok((Box::from(kept), tolerances))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsed::{ByteOffset, Parsed, Tolerance, Tolerated};
    use crate::problems::Problems;

    const FAMILY: &str = "\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467}";

    fn ascii(octets: usize) -> String {
        "a".repeat(octets)
    }

    #[test]
    fn text_within_the_bound_is_kept_whole() {
        assert_eq!(cut_at_grapheme("abc", 3), "abc", "text at the bound");
        assert_eq!(cut_at_grapheme("", 0), "", "empty text");
    }

    #[test]
    fn a_cut_keeps_a_letter_with_its_marks() {
        assert_eq!(
            cut_at_grapheme("ae\u{301}", 2),
            "a",
            "the mark is not left behind"
        );
        assert_eq!(
            cut_at_grapheme("ae\u{301}", 4),
            "ae\u{301}",
            "the cluster fits"
        );
    }

    #[test]
    fn a_cut_keeps_jamo_and_emoji_sequences_whole() {
        let jamo = "\u{1112}\u{1161}\u{11ab}";
        assert_eq!(
            cut_at_grapheme(jamo, 8),
            "",
            "a syllable in jamo is one cluster"
        );
        let flag = "x\u{1f1e9}\u{1f1ea}";
        assert_eq!(cut_at_grapheme(flag, 5), "x", "a flag is one cluster");
    }

    #[test]
    fn a_name_is_held_in_nfc() {
        let decomposed = MailboxName::typed("e\u{301}").unwrap();
        let composed = MailboxName::typed("\u{e9}").unwrap();
        assert_eq!(decomposed, composed, "names equal under NFC are one value");
        assert_eq!(decomposed.as_str(), "\u{e9}", "the name is kept in NFC");
        assert_eq!(
            MailboxName::received("e\u{301}").map(Parsed::into_value),
            Ok(composed),
            "a received name is normalised too",
        );
    }

    #[test]
    fn an_empty_name_is_refused() {
        let empty = Some(Problems::from(TextError::Empty));
        assert_eq!(MailboxName::typed("").err(), empty, "an empty mailbox name");
        assert_eq!(DisplayName::typed("").err(), empty, "an empty display name");
        assert_eq!(AccountName::typed("").err(), empty, "an empty account name");
        assert_eq!(
            MailboxName::received("").err(),
            empty,
            "an empty received name"
        );
        assert_eq!(
            DisplayName::received("").err(),
            empty,
            "an empty received name"
        );
        assert_eq!(
            AccountName::received("").err(),
            empty,
            "an empty received name"
        );
    }

    #[test]
    fn each_text_type_keeps_its_bound_and_refuses_one_past_it() {
        let too_long = Problems::from(TextError::TooLong);
        let at = ascii(MAILBOX_NAME_MAX_OCTETS);
        let past = ascii(MAILBOX_NAME_MAX_OCTETS + 1);
        assert_eq!(MAILBOX_NAME_MAX_OCTETS, 1_024, "a mailbox name's bound");
        assert_eq!(DISPLAY_NAME_MAX_OCTETS, 1_024, "a display name's bound");
        assert_eq!(ACCOUNT_NAME_MAX_OCTETS, 1_024, "an account name's bound");
        assert_eq!(PREVIEW_MAX_OCTETS, 1_024, "a preview's bound");
        assert_eq!(SUBJECT_MAX_OCTETS, 4_096, "a subject's bound");

        assert_eq!(
            MailboxName::typed(&at).map(|name| name.as_str().len()),
            Ok(1_024)
        );
        assert_eq!(MailboxName::typed(&past), Err(too_long.clone()));
        assert_eq!(
            DisplayName::typed(&at).map(|name| name.as_str().len()),
            Ok(1_024)
        );
        assert_eq!(DisplayName::typed(&past), Err(too_long.clone()));
        assert_eq!(
            AccountName::typed(&at).map(|name| name.as_str().len()),
            Ok(1_024)
        );
        assert_eq!(AccountName::typed(&past), Err(too_long.clone()));
        assert_eq!(
            Preview::typed(&at).map(|text| text.as_str().len()),
            Ok(1_024)
        );
        assert_eq!(Preview::typed(&past), Err(too_long.clone()));

        let subject_at = ascii(SUBJECT_MAX_OCTETS);
        let subject_past = ascii(SUBJECT_MAX_OCTETS + 1);
        assert_eq!(
            Subject::typed(&subject_at).map(|text| text.as_str().len()),
            Ok(4_096)
        );
        assert_eq!(Subject::typed(&subject_past), Err(too_long));
    }

    #[test]
    fn a_typed_name_past_the_first_cut_is_refused_before_normalising() {
        let work = MAILBOX_NAME_MAX_OCTETS * RECEIVED_NAME_INPUT_FACTOR;
        // Seven octets whose NFC is two, the most NFC shrinks text: 512 of them are 3,584
        // octets, within the first cut, and fill the bound exactly in NFC.
        let shrinking = "\u{1fbe}\u{308}\u{301}".repeat(512);
        assert!(shrinking.len() <= work, "the input is within the first cut");
        assert_eq!(
            MailboxName::typed(&shrinking).map(|name| name.as_str().len()),
            Ok(MAILBOX_NAME_MAX_OCTETS),
            "text that NFC shrinks to the bound is accepted",
        );
        let marks = "\u{301}".repeat(2_048);
        assert_eq!(marks.len(), work, "two-octet marks fill the first cut");
        assert_eq!(
            MailboxName::typed(&marks).err(),
            Some(Problems::from(TextError::TooLong)),
            "text at the first cut is past the bound in NFC",
        );
        assert_eq!(
            MailboxName::typed(&ascii(work + 1)).err(),
            Some(Problems::from(TextError::TooLong)),
            "text one octet past the first cut is refused",
        );
    }

    #[test]
    fn a_received_name_past_the_bound_is_cut_at_a_cluster_boundary() {
        let start = ascii(1_023);
        let text = format!("{start}{FAMILY}");
        let parsed = MailboxName::received(&text).unwrap();
        assert_eq!(
            parsed.value().as_str(),
            start,
            "the whole family is dropped, not a part of it",
        );
        assert_eq!(
            parsed.tolerances(),
            [Tolerated::new(Tolerance::TextCut, ByteOffset::new(1_023))],
            "the cut is reported where it falls",
        );
    }

    #[test]
    fn a_cluster_longer_than_the_bound_cannot_be_cut_to_a_name() {
        let marks = "\u{301}".repeat(600);
        let text = format!("e{marks}");
        assert!(
            text.len() > MAILBOX_NAME_MAX_OCTETS,
            "the cluster is past the bound"
        );
        let too_long = Some(Problems::from(TextError::TooLong));
        assert_eq!(
            MailboxName::received(&text).err(),
            too_long,
            "no part of the cluster is kept and no empty name is made",
        );
        assert_eq!(
            DisplayName::received(&text).err(),
            too_long,
            "a display name"
        );
        assert_eq!(
            AccountName::received(&text).err(),
            too_long,
            "an account name"
        );
    }

    /// A name read the way it would be without the first cut: the whole input normalised, then
    /// cut at the bound.
    fn read_whole(text: &str) -> Option<(String, Vec<Tolerated>)> {
        let normal = nfc::to_nfc(text);
        let (kept, tolerances) = cut_received(&normal, MAILBOX_NAME_MAX_OCTETS);
        (!kept.is_empty()).then(|| (String::from(kept), tolerances))
    }

    fn read_bounded(text: &str) -> Option<(String, Vec<Tolerated>)> {
        MailboxName::received(text).ok().map(|parsed| {
            (
                String::from(parsed.value().as_str()),
                parsed.tolerances().to_vec(),
            )
        })
    }

    #[test]
    fn cutting_a_name_before_normalising_it_keeps_the_same_name() {
        // Conjoining jamo shrink the most under NFC: nine octets to one syllable of three.
        let syllable = "\u{1112}\u{1161}\u{11ab}";
        // 341 syllables of three octets in NFC and one letter fill the bound of 1,024.
        let jamo = syllable.repeat(341);
        let text = format!("{jamo}a{}", "b".repeat(2_000));
        let work = MAILBOX_NAME_MAX_OCTETS * RECEIVED_NAME_INPUT_FACTOR;
        assert!(text.len() > work, "the input is past the first cut");
        assert!(jamo.len() < work, "the text kept lies within the first cut");
        let whole = read_whole(&text);
        assert_eq!(
            whole.as_ref().map(|(kept, _tolerances)| kept.len()),
            Some(MAILBOX_NAME_MAX_OCTETS),
            "the jamo and one letter fill the bound in NFC",
        );
        assert_eq!(read_bounded(&text), whole, "the same name and the same cut");
    }

    #[test]
    fn the_text_that_shrinks_most_under_nfc_keeps_the_same_name() {
        // Seven octets whose NFC is one character of two: U+0390.
        let shrinking = "\u{1fbe}\u{308}\u{301}";
        assert_eq!(
            nfc::to_nfc(shrinking),
            "\u{390}",
            "the sequence composes to one letter"
        );
        let text = format!("{}{}", shrinking.repeat(512), "b".repeat(1_000));
        assert!(
            text.len() > MAILBOX_NAME_MAX_OCTETS * RECEIVED_NAME_INPUT_FACTOR,
            "the input is past the first cut",
        );
        let whole = read_whole(&text);
        assert_eq!(
            whole.as_ref().map(|(kept, _tolerances)| kept.len()),
            Some(MAILBOX_NAME_MAX_OCTETS),
            "512 letters fill the bound in NFC",
        );
        assert_eq!(read_bounded(&text), whole, "the same name and the same cut");
    }

    #[test]
    fn a_cut_made_only_before_normalising_is_still_reported() {
        let marks = "\u{301}".repeat(3_000);
        let text = format!("abce{marks}");
        assert!(
            text.len() > MAILBOX_NAME_MAX_OCTETS * RECEIVED_NAME_INPUT_FACTOR,
            "the cluster crosses the first cut",
        );
        let whole = read_whole(&text);
        assert_eq!(
            whole,
            Some((
                String::from("abc"),
                vec![Tolerated::new(Tolerance::TextCut, ByteOffset::new(3))]
            )),
            "the cluster is dropped and the cut reported",
        );
        assert_eq!(read_bounded(&text), whole, "the same name and the same cut");
        assert_eq!(
            MailboxName::received(&format!("e{marks}")).err(),
            Some(Problems::from(TextError::TooLong)),
            "a first cluster past the first cut is too long, not empty",
        );
    }

    #[test]
    fn a_subject_is_never_normalised() {
        let typed = Subject::typed("e\u{301}").unwrap();
        assert_eq!(
            typed.as_str().chars().count(),
            2,
            "both code points are kept"
        );
        let received = Subject::received("e\u{301}");
        assert_eq!(
            received.value().as_str(),
            "e\u{301}",
            "a received subject is kept as sent"
        );
        assert_eq!(received.tolerances(), [], "nothing was repaired");
        assert_eq!(
            Preview::typed("e\u{301}").map(|text| text.as_str().chars().count()),
            Ok(2),
            "a preview is kept as sent too",
        );
    }

    #[test]
    fn an_empty_subject_is_a_subject() {
        assert_eq!(Subject::typed("").map(|text| text.as_str().len()), Ok(0));
        assert_eq!(Preview::typed("").map(|text| text.as_str().len()), Ok(0));
        assert_eq!(
            Subject::received("").value().as_str(),
            "",
            "an empty received subject"
        );
    }

    #[test]
    fn a_received_subject_past_the_bound_is_cut_at_a_cluster_boundary() {
        let start = ascii(SUBJECT_MAX_OCTETS - 1);
        let parsed = Subject::received(&format!("{start}{FAMILY}"));
        assert_eq!(
            parsed.value().as_str(),
            start,
            "the family is dropped whole"
        );
        assert_eq!(
            parsed.tolerances(),
            [Tolerated::new(Tolerance::TextCut, ByteOffset::new(4_095))],
        );
    }

    #[test]
    fn match_keys_ignore_case_and_compatibility_forms() {
        assert_eq!(
            DisplayName::typed("Stra\u{df}e").unwrap().match_key(),
            DisplayName::typed("STRASSE").unwrap().match_key(),
            "full case folding maps sharp s to ss",
        );
        assert_eq!(
            MailboxName::typed("\u{fb01}le").unwrap().match_key(),
            MailboxName::typed("file").unwrap().match_key(),
            "NFKC maps the ligature to its letters",
        );
        assert_eq!(
            Subject::typed("\u{fb01}LE").unwrap().match_key().as_str(),
            "file",
            "a subject's key is made the same way",
        );
        assert_ne!(
            AccountName::typed("file").unwrap().match_key(),
            AccountName::typed("filed").unwrap().match_key(),
            "different names keep different keys",
        );
    }

    #[test]
    fn text_debug_prints_no_content() {
        let cases = [
            (
                format!("{:?}", MailboxName::typed("secret").unwrap()),
                "MailboxName",
            ),
            (
                format!("{:?}", DisplayName::typed("secret").unwrap()),
                "DisplayName",
            ),
            (
                format!("{:?}", AccountName::typed("secret").unwrap()),
                "AccountName",
            ),
            (
                format!("{:?}", Subject::typed("secret").unwrap()),
                "Subject",
            ),
            (
                format!("{:?}", Preview::typed("secret").unwrap()),
                "Preview",
            ),
            (
                format!("{:?}", Subject::typed("secret").unwrap().match_key()),
                "MatchKey",
            ),
        ];
        for (written, expected) in cases {
            assert_eq!(
                written, expected,
                "the content must not appear in the debug form"
            );
        }
    }
}
