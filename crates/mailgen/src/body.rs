// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Text bodies: drawn from a script's words in paragraphs, then encoded here in the transfer
//! encoding the mix chose, so that the record states what was written.

use encodify::{base64, qp};
use rand::RngExt as _;
use rand::seq::IndexedRandom as _;
use rand_pcg::Pcg64;

use crate::record::Encoding;
use crate::words::Script;

/// The longest line a body is wrapped to, in octets. A paragraph's full stop may add up to three
/// octets more, which keeps every line within the 76 that a `7bit` body allows here.
const WRAP: usize = 72;

/// The longest line a body may have and still be sent as `7bit`, in octets without the CRLF:
/// the limit quoted-printable keeps to, so that no encoding allows longer lines than another.
const SEVEN_BIT_LINE: usize = 76;

/// A body of one to `paragraph_count_max` paragraphs in `script`, with CRLF line ends, ending in
/// one.
pub(crate) fn text(rng: &mut Pcg64, script: Script, paragraph_count_max: u32) -> String {
    let words = script.words();
    let paragraphs = rng.random_range(1..=paragraph_count_max.max(1));
    let mut body = String::new();
    for paragraph in 0..paragraphs {
        if paragraph > 0 {
            body.push_str("\r\n");
        }
        let mut line = 0_usize;
        for word in 0..rng.random_range(8..=40_u32) {
            let word_text = *words
                .words
                .choose(rng)
                .expect("every script has a list of words");
            if word == 0 {
                line = word_text.len();
            } else if line
                .saturating_add(words.space.len())
                .saturating_add(word_text.len())
                > WRAP
            {
                body.push_str("\r\n");
                line = word_text.len();
            } else {
                body.push_str(words.space);
                line = line
                    .saturating_add(words.space.len())
                    .saturating_add(word_text.len());
            }
            body.push_str(word_text);
        }
        body.push_str(words.full_stop);
        body.push_str("\r\n");
    }
    body
}

/// The `charset` a text is labelled with: the narrowest that holds it.
#[must_use]
pub(crate) const fn charset(text: &str) -> &'static str {
    if text.is_ascii() { "us-ascii" } else { "utf-8" }
}

/// `text` in the encoding drawn, and the encoding written. A text drawn as `7bit` that is not
/// ASCII, or has a line too long for it, is written as quoted-printable instead.
#[must_use]
pub(crate) fn encode(text: &str, drawn: Encoding) -> (Encoding, String) {
    match drawn {
        Encoding::SevenBit
            if text.is_ascii() && text.split("\r\n").all(|line| line.len() <= SEVEN_BIT_LINE) =>
        {
            (Encoding::SevenBit, text.to_owned())
        }
        Encoding::SevenBit | Encoding::QuotedPrintable => {
            (Encoding::QuotedPrintable, qp::BODY.encode(text))
        }
        Encoding::Base64 => (Encoding::Base64, base64_lines(text.as_bytes())),
    }
}

/// `bytes` in base64, in lines of 76 characters, each ending in CRLF.
#[must_use]
pub(crate) fn base64_lines(bytes: &[u8]) -> String {
    // The encoder ends every line it writes with CRLF, the last one too; the check keeps that
    // true should a release change it, as the delimiter or the end of the message that follows
    // wants a line of its own.
    let mut encoded = base64::MIME.encode(bytes);
    if !encoded.ends_with("\r\n") {
        encoded.push_str("\r\n");
    }
    encoded
}

/// The HTML twin of a text body: the same words, a paragraph of the text to a `p` element, and
/// the text's lines kept, so that no line is longer than the text's own.
#[must_use]
pub(crate) fn html(text: &str) -> String {
    let mut html = String::from("<!DOCTYPE html>\r\n<html dir=\"auto\">\r\n<body>\r\n");
    for paragraph in text.split("\r\n\r\n") {
        html.push_str("<p>\r\n");
        html.push_str(paragraph.trim_end_matches("\r\n"));
        html.push_str("\r\n</p>\r\n");
    }
    html.push_str("</body>\r\n</html>\r\n");
    html
}
