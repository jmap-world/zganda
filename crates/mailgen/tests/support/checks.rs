// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Checks of our own on a generated message.
//!
//! They look for what no parser was seen to catch: a line over 78 octets, a bare line feed or
//! carriage return, and an RFC 2047 encoded word cut inside a character. The base64 and Q
//! decoders are written here, and not taken from the crate that encoded the words, so that the
//! check does not trust the code it checks.

/// The longest line RFC 5322 section 2.1.1 advises, in octets, without its CRLF.
const LONGEST_LINE: usize = 78;

/// Names every problem found in `bytes`, each with the line or the octet where it is.
#[must_use]
pub(crate) fn problems(bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    bare_line_ends(bytes, &mut found);
    for (number, raw) in (1_usize..).zip(bytes.split(|&byte| byte == b'\n')) {
        let line = raw.strip_suffix(b"\r").unwrap_or(raw);
        if line.len() > LONGEST_LINE {
            found.push(format!("line {number} is {} octets long", line.len()));
        }
        encoded_word_problems(number, line, &mut found);
    }
    found
}

/// Names each line feed that follows no carriage return, and each carriage return that no line
/// feed follows.
fn bare_line_ends(bytes: &[u8], found: &mut Vec<String>) {
    let before = std::iter::once(None).chain(bytes.iter().copied().map(Some));
    let after = bytes
        .iter()
        .copied()
        .skip(1)
        .map(Some)
        .chain(std::iter::once(None));
    for (offset, ((byte, previous), next)) in
        (0_usize..).zip(bytes.iter().copied().zip(before).zip(after))
    {
        if byte == b'\n' && previous != Some(b'\r') {
            found.push(format!("bare line feed at octet {offset}"));
        }
        if byte == b'\r' && next != Some(b'\n') {
            found.push(format!("bare carriage return at octet {offset}"));
        }
    }
}

/// Names each RFC 2047 encoded word on the line whose decoded bytes are not UTF-8 on their own.
fn encoded_word_problems(number: usize, line: &[u8], found: &mut Vec<String>) {
    let Ok(text) = std::str::from_utf8(line) else {
        return;
    };
    let mut rest = text;
    while let Some((_, after_start)) = rest.split_once("=?") {
        rest = after_start;
        let Some((charset, after_charset)) = after_start.split_once('?') else {
            return;
        };
        let Some((kind, after_kind)) = after_charset.split_once('?') else {
            return;
        };
        let Some((encoded, after_word)) = after_kind.split_once("?=") else {
            return;
        };
        let is_word = !charset.is_empty()
            && !charset.contains(char::is_whitespace)
            && !encoded.contains(|c: char| c.is_whitespace() || c == '?');
        if !is_word {
            continue;
        }
        rest = after_word;
        let word = format!("=?{charset}?{kind}?{encoded}?=");
        let decoded = match kind {
            "B" | "b" => base64(encoded),
            "Q" | "q" => q(encoded),
            _ => {
                found.push(format!("line {number}: {word} has an unknown encoding"));
                continue;
            }
        };
        match decoded {
            None => found.push(format!("line {number}: {word} does not decode")),
            Some(bytes) if std::str::from_utf8(&bytes).is_err() => {
                found.push(format!("line {number}: {word} is not UTF-8 on its own"));
            }
            Some(_) => {}
        }
    }
}

/// Decodes RFC 4648 base64 with its padding, as RFC 2047's "B" encoding uses it.
fn base64(encoded: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let digits = encoded
        .trim_end_matches('=')
        .bytes()
        .map(|byte| {
            let position = ALPHABET.iter().position(|&letter| letter == byte)?;
            u8::try_from(position).ok()
        })
        .collect::<Option<Vec<u8>>>()?;
    let mut decoded = Vec::new();
    for chunk in digits.chunks(4) {
        match *chunk {
            [a, b, c, d] => decoded.extend([
                a.wrapping_shl(2) | b.wrapping_shr(4),
                b.wrapping_shl(4) | c.wrapping_shr(2),
                c.wrapping_shl(6) | d,
            ]),
            [a, b, c] => decoded.extend([
                a.wrapping_shl(2) | b.wrapping_shr(4),
                b.wrapping_shl(4) | c.wrapping_shr(2),
            ]),
            [a, b] => decoded.push(a.wrapping_shl(2) | b.wrapping_shr(4)),
            _ => return None,
        }
    }
    Some(decoded)
}

/// Decodes RFC 2047's "Q" encoding: `_` is a space and `=` starts two hexadecimal digits.
fn q(encoded: &str) -> Option<Vec<u8>> {
    let mut decoded = Vec::new();
    let mut bytes = encoded.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'_' => decoded.push(b' '),
            b'=' => {
                let pair = [bytes.next()?, bytes.next()?];
                if !pair.iter().all(u8::is_ascii_hexdigit) {
                    return None;
                }
                decoded.push(u8::from_str_radix(std::str::from_utf8(&pair).ok()?, 16).ok()?);
            }
            other => decoded.push(other),
        }
    }
    Some(decoded)
}
