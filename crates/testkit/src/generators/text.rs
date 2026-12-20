// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for names, subjects and previews, and for the text they are read from.

use proptest::prelude::*;
use zganda_domain::text::{AccountName, DisplayName, MailboxName, Preview, Subject};

use super::matching;

/// One piece of text: a printable character, or a sequence that segmentation and normalisation
/// treat specially. Each piece holds at most 18 octets before NFC and after it: NFC expands a
/// character to at most three of four octets each, 12 in all, and the longest piece is an emoji
/// sequence, which NFC leaves alone.
fn piece() -> impl Strategy<Value = String> {
    prop_oneof![
        4 => matching("\\PC"),
        // A letter with combining marks, which NFC may compose and reorder.
        1 => matching("[a-zA-Z][\u{300}-\u{36f}\u{323}\u{1ab0}-\u{1abd}]{1,3}"),
        // Emoji joined by ZWJ, and a flag, each one grapheme cluster.
        1 => prop_oneof![
            Just(String::from("\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467}")),
            Just(String::from("\u{1f9d1}\u{1f3fd}\u{200d}\u{1f4bb}")),
            Just(String::from("\u{1f1e9}\u{1f1ea}")),
        ],
        // A Hangul syllable written in conjoining jamo, which NFC composes.
        1 => matching("[\u{1100}-\u{1112}][\u{1161}-\u{1175}][\u{11a8}-\u{11c2}]?"),
    ]
}

/// Text made of `pieces` pieces.
fn text_of(pieces: core::ops::RangeInclusive<usize>) -> impl Strategy<Value = String> {
    proptest::collection::vec(piece(), pieces).prop_map(|parts| parts.concat())
}

/// Any text, for the input of a constructor.
///
/// Printable characters are mixed with combining marks, emoji joined by ZWJ and Hangul jamo. The
/// text is at most 1,152 octets, so it passes the bound of a name only now and then; a test of
/// cutting puts it after a long prefix.
pub fn unicode_text() -> impl Strategy<Value = String> {
    text_of(0..=64)
}

/// Text that is not empty and holds at most 576 octets once in NFC, within the bound of every
/// name.
fn name_text() -> impl Strategy<Value = String> {
    text_of(1..=32)
}

/// Any mailbox name, built by [`MailboxName::typed`].
///
/// # Panics
///
/// When [`MailboxName::typed`] refuses text that is not empty and within its bound in NFC, which
/// it must accept. The test that draws the value then fails, instead of the value being left out.
pub fn mailbox_name() -> impl Strategy<Value = MailboxName> {
    name_text().prop_map(|text| {
        MailboxName::typed(&text).expect("short text that is not empty is a mailbox name")
    })
}

/// Any display name, built by [`DisplayName::typed`].
///
/// # Panics
///
/// When [`DisplayName::typed`] refuses text that is not empty and within its bound in NFC, which
/// it must accept. The test that draws the value then fails, instead of the value being left out.
pub fn display_name() -> impl Strategy<Value = DisplayName> {
    name_text().prop_map(|text| {
        DisplayName::typed(&text).expect("short text that is not empty is a display name")
    })
}

/// Any account name, built by [`AccountName::typed`].
///
/// # Panics
///
/// When [`AccountName::typed`] refuses text that is not empty and within its bound in NFC, which
/// it must accept. The test that draws the value then fails, instead of the value being left out.
pub fn account_name() -> impl Strategy<Value = AccountName> {
    name_text().prop_map(|text| {
        AccountName::typed(&text).expect("short text that is not empty is an account name")
    })
}

/// Any subject, possibly empty, built by [`Subject::typed`] from at most 1,800 octets.
///
/// # Panics
///
/// When [`Subject::typed`] refuses text within its bound, which it must accept. The test that
/// draws the value then fails, instead of the value being left out.
pub fn subject() -> impl Strategy<Value = Subject> {
    text_of(0..=100)
        .prop_map(|text| Subject::typed(&text).expect("text within the bound is a subject"))
}

/// Any preview, possibly empty, built by [`Preview::typed`] from at most 576 octets.
///
/// # Panics
///
/// When [`Preview::typed`] refuses text within its bound, which it must accept. The test that
/// draws the value then fails, instead of the value being left out.
pub fn preview() -> impl Strategy<Value = Preview> {
    text_of(0..=32)
        .prop_map(|text| Preview::typed(&text).expect("text within the bound is a preview"))
}
