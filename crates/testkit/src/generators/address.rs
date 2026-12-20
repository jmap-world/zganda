// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for e-mail addresses, and for the text and bytes they are read from.

use core::net::{Ipv4Addr, Ipv6Addr};

use proptest::prelude::*;
use proptest::sample::select;
use zganda_domain::address::EmailAddress;

use super::domain_name::domain_name;

/// The ASCII characters of `atext` (RFC 5322 §3.2.3).
const ASCII_ATEXT: &str =
    "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!#$%&'*+-/=?^_`{|}~";

/// Characters outside ASCII of two and three octets in UTF-8, in several scripts.
const NON_ASCII: [char; 8] = ['é', 'θ', 'ж', 'ש', 'م', 'क', '中', 'ア'];

/// The ASCII characters a quoted string holds after its quoted pairs are read: every graphic
/// character and the space.
const QUOTED_ASCII: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";

/// One character of an atom: ASCII `atext`, or now and then a character outside ASCII.
fn atom_character() -> impl Strategy<Value = char> {
    let ascii: Vec<char> = ASCII_ATEXT.chars().collect();
    prop_oneof![4 => select(ascii), 1 => select(NON_ASCII.as_slice())]
}

/// One character of a quoted string's content.
fn quoted_character() -> impl Strategy<Value = char> {
    let ascii: Vec<char> = QUOTED_ASCII.chars().collect();
    prop_oneof![4 => select(ascii), 1 => select(NON_ASCII.as_slice())]
}

/// A `Dot-string` of one to three atoms of one to six characters, at most 56 octets.
fn dot_string() -> impl Strategy<Value = String> {
    let atom = proptest::collection::vec(atom_character(), 1..=6)
        .prop_map(|characters| characters.into_iter().collect::<String>());
    proptest::collection::vec(atom, 1..=3).prop_map(|atoms| atoms.join("."))
}

/// A `Dot-string` of ASCII `atext` only, which is a `dot-atom-text` of RFC 5322 §3.2.3: one to
/// three atoms of one to six characters, at most 20 octets.
pub fn ascii_dot_string() -> impl Strategy<Value = String> {
    let ascii: Vec<char> = ASCII_ATEXT.chars().collect();
    let atom = proptest::collection::vec(select(ascii), 1..=6)
        .prop_map(|characters| characters.into_iter().collect::<String>());
    proptest::collection::vec(atom, 1..=3).prop_map(|atoms| atoms.join("."))
}

/// A `Quoted-string` of up to twelve characters, with a backslash before each quote and
/// backslash, and now and then before another character, which needs none; at most 38 octets.
fn quoted_string() -> impl Strategy<Value = String> {
    proptest::collection::vec((quoted_character(), any::<bool>()), 0..=12).prop_map(|content| {
        let mut text = String::from("\"");
        for (character, needless_backslash) in content {
            let ascii_graphic_or_space = character.is_ascii_graphic() || character == ' ';
            if matches!(character, '"' | '\\') || (needless_backslash && ascii_graphic_or_space) {
                text.push('\\');
            }
            text.push(character);
        }
        text.push('"');
        text
    })
}

/// The host of an address as text: a domain name in either of its forms, or an IPv4 or IPv6
/// literal.
fn host_text() -> impl Strategy<Value = String> {
    prop_oneof![
        3 => domain_name().prop_map(|name| String::from(name.as_ascii())),
        2 => domain_name().prop_map(|name| name.to_unicode()),
        1 => any::<[u8; 4]>().prop_map(|octets| format!("[{}]", Ipv4Addr::from(octets))),
        2 => ipv6().prop_map(|address| format!("[IPv6:{address}]")),
    ]
}

/// Any IPv6 address, with groups of zeros often enough that their runs are written as `::` in
/// every place, and now and then an IPv4 address mapped to IPv6, which is written in its own way.
fn ipv6() -> impl Strategy<Value = Ipv6Addr> {
    let segment = prop_oneof![1 => Just(0_u16), 1 => any::<u16>()];
    prop_oneof![
        4 => proptest::array::uniform8(segment).prop_map(Ipv6Addr::from),
        1 => any::<[u8; 4]>().prop_map(|octets| Ipv4Addr::from(octets).to_ipv6_mapped()),
    ]
}

/// Text that [`EmailAddress::typed`] accepts: a local part that is a `Dot-string` or a
/// `Quoted-string`, some of it outside ASCII, and a domain name or an address literal, all within
/// the limits of RFC 5321.
pub fn address_text_strict() -> impl Strategy<Value = String> {
    let local_part = prop_oneof![3 => dot_string(), 1 => quoted_string()];
    (local_part, host_text()).prop_map(|(local, host)| format!("{local}@{host}"))
}

/// Any e-mail address, read by [`EmailAddress::typed`] from [`address_text_strict`].
///
/// # Panics
///
/// When [`EmailAddress::typed`] refuses such text, which it must accept: each part meets the
/// grammar, the local part holds at most 56 octets, and the whole well under 254. The test that
/// draws the value then fails, instead of the value being left out.
pub fn email_address() -> impl Strategy<Value = EmailAddress> {
    address_text_strict().prop_map(|text| {
        EmailAddress::typed(&text).expect("text within the grammar and limits is an address")
    })
}

/// Pieces that bytes near the grammar of an address are made from: its punctuation, white space,
/// atoms, literals, a long local part, UTF-8 and bytes that are not UTF-8.
const PIECES: [&[u8]; 28] = [
    b"a",
    b"Zx9",
    b".",
    b"..",
    b"@",
    b"\"",
    b"\\",
    b" ",
    b"\t",
    b"\r\n",
    b"[",
    b"]",
    b"IPv6:",
    b"::",
    b":",
    b"192.0.2.1",
    b"2001:db8::1",
    b"x400:c=gb",
    b"example.com",
    b"example.com.",
    b"xn--bcher-kva.example",
    b"\xce\xb8",
    b"\xe4\xb8\xad",
    b"\xff",
    b"\xce",
    b"\0",
    b"(",
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
];

/// White space a server may send around an address, and none.
const WHITE: [&[u8]; 5] = [b"", b" ", b"\t", b"\r\n", b" \n "];

/// Bytes near the grammar of an address, for the received path: a strict address with white
/// space around it, a pair of pieces joined by an `@`, a run of pieces, or any bytes at all.
pub fn address_bytes() -> impl Strategy<Value = Vec<u8>> {
    let piece = select(PIECES.as_slice()).prop_map(<[u8]>::to_vec);
    let pieces = proptest::collection::vec(piece, 0..=12).prop_map(|pieces| pieces.concat());
    let white = select(WHITE.as_slice());
    prop_oneof![
        2 => (white.clone(), address_text_strict(), white).prop_map(|(before, text, after)| {
            [before, text.as_bytes(), after].concat()
        }),
        2 => (pieces.clone(), pieces.clone())
            .prop_map(|(local, host)| [local.as_slice(), b"@", host.as_slice()].concat()),
        1 => pieces,
        1 => proptest::collection::vec(any::<u8>(), 0..=64),
    ]
}
