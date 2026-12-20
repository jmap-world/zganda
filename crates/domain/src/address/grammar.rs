// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The grammar of an address: `Mailbox` of RFC 5321 §4.1.2 and §4.1.3, as RFC 6531 §3.3 extends
//! it to UTF-8, with one combinator per rule.
//!
//! It has no comments and no obsolete forms, which belong to a header field, and no rule calls
//! itself. The domain is not read here: its text is handed to [`DomainName`], which reads it by
//! UTS #46.
//!
//! [`DomainName`]: crate::domain_name::DomainName

use core::net::{Ipv4Addr, Ipv6Addr};

use winnow::ascii::Caseless;
use winnow::combinator::{alt, delimited, opt, peek, preceded, repeat, terminated};
use winnow::error::ParserError;
use winnow::prelude::*;
use winnow::token::{any, rest, take, take_while};

use super::AddressError;
use crate::parsed::ByteOffset;

/// How a `Dot-string` is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Dots {
    /// As RFC 5321 §4.1.2 writes it: atoms joined by single dots.
    Strict,
    /// As servers send it: any run of `atext` and dots, so that a dot may lead, end or be doubled.
    Lenient,
}

/// An address as the grammar read it, before its limits are checked.
pub(super) struct Mailbox<'i> {
    /// The local part's content, without its quotes and with each quoted pair replaced by the
    /// character it quotes.
    pub(super) local_part: String,
    /// The offset of the first dot that leads, ends or follows another dot in a `Dot-string`,
    /// which only [`Dots::Lenient`] reads.
    pub(super) stray_dot: Option<usize>,
    /// The part after the `@`.
    pub(super) host: HostText<'i>,
}

/// The part of an address after the `@`, as the grammar read it.
#[derive(Clone, Copy)]
pub(super) enum HostText<'i> {
    /// The text of a domain name, not yet read, and its offset in the input.
    Domain {
        /// The text.
        text: &'i str,
        /// Where it starts in the input.
        offset: usize,
    },
    /// An `IPv4-address-literal`.
    Ipv4(Ipv4Addr),
    /// An `IPv6-address-literal`.
    Ipv6(Ipv6Addr),
    /// A `General-address-literal`, whose tag no standard registers but `IPv6`.
    General,
}

/// The local part as written: a `Dot-string`, or the content of a `Quoted-string`.
enum LocalText<'i> {
    Dots(&'i str),
    Quoted(String),
}

/// The host, with a domain's text still in bytes.
#[derive(Clone, Copy)]
enum HostSyntax<'i> {
    Domain(&'i [u8]),
    Ipv4(Ipv4Addr),
    Ipv6(Ipv6Addr),
    General,
}

/// Reads `input` as a whole `Mailbox`, with offsets counted from its start.
///
/// # Errors
///
/// [`AddressError::NotUtf8`] at the first octet that is not UTF-8, when the grammar stops there
/// or the domain holds it, and [`AddressError::Syntax`] where the grammar stops otherwise.
pub(super) fn read<'i>(input: &'i [u8], dots: Dots) -> Result<Mailbox<'i>, AddressError> {
    let (local, syntax) = (|stream: &mut &'i [u8]| mailbox(dots, stream))
        .parse(input)
        .map_err(|error| refusal(input, error.offset()))?;
    let (local_part, stray_dot) = match local {
        LocalText::Dots(text) => (String::from(text), first_stray_dot(text)),
        LocalText::Quoted(content) => (content, None),
    };
    let host = match syntax {
        HostSyntax::Domain(bytes) => {
            // The domain is the rest of the input, so it starts where that many octets remain.
            let offset = input.len().saturating_sub(bytes.len());
            let text = core::str::from_utf8(bytes).map_err(|error| AddressError::NotUtf8 {
                offset: ByteOffset::new(offset.saturating_add(error.valid_up_to())),
            })?;
            HostText::Domain { text, offset }
        }
        HostSyntax::Ipv4(address) => HostText::Ipv4(address),
        HostSyntax::Ipv6(address) => HostText::Ipv6(address),
        HostSyntax::General => HostText::General,
    };
    Ok(Mailbox {
        local_part,
        stray_dot,
        host,
    })
}

/// The error for a grammar that stopped at `offset`.
///
/// Outside the domain, the grammar takes bytes outside ASCII only where `UTF8-non-ascii` stands,
/// and only as a whole valid UTF-8 sequence. It therefore never reads past the first octet that
/// is not UTF-8, and when it stops at that octet, the octet is why.
const fn refusal(input: &[u8], offset: usize) -> AddressError {
    match core::str::from_utf8(input) {
        Err(error) if error.valid_up_to() <= offset => AddressError::NotUtf8 {
            offset: ByteOffset::new(error.valid_up_to()),
        },
        Ok(_) | Err(_) => AddressError::Syntax {
            offset: ByteOffset::new(offset),
        },
    }
}

/// The offset of the first dot of `text` that leads, ends or follows another dot.
fn first_stray_dot(text: &str) -> Option<usize> {
    let last = text.len().checked_sub(1)?;
    let mut previous = None;
    text.bytes().enumerate().find_map(|(index, byte)| {
        let stray = byte == b'.' && (index == 0 || index == last || previous == Some(b'.'));
        previous = Some(byte);
        stray.then_some(index)
    })
}

/// `Mailbox` (RFC 5321 §4.1.2; RFC 6531 §3.3): a local part, `@`, and a domain or an address
/// literal. The domain is the rest of the input; [`DomainName`] decides whether it is one.
///
/// [`DomainName`]: crate::domain_name::DomainName
fn mailbox<'i>(dots: Dots, input: &mut &'i [u8]) -> ModalResult<(LocalText<'i>, HostSyntax<'i>)> {
    let local = local_part(dots, input)?;
    let _: u8 = b'@'.parse_next(input)?;
    let host = if input.first() == Some(&b'[') {
        address_literal(input)?
    } else {
        HostSyntax::Domain(rest(input)?)
    };
    Ok((local, host))
}

/// `Local-part` (RFC 5321 §4.1.2): a `Quoted-string` when it starts with a quote, and a
/// `Dot-string` otherwise. The first octet decides, so an error is reported where it is.
fn local_part<'i>(dots: Dots, input: &mut &'i [u8]) -> ModalResult<LocalText<'i>> {
    if input.first() == Some(&b'"') {
        return quoted_string.map(LocalText::Quoted).parse_next(input);
    }
    match dots {
        Dots::Strict => dot_string.map(LocalText::Dots).parse_next(input),
        Dots::Lenient => lenient_dot_string.map(LocalText::Dots).parse_next(input),
    }
}

/// `Dot-string` (RFC 5321 §4.1.2): atoms joined by single dots.
fn dot_string<'i>(input: &mut &'i [u8]) -> ModalResult<&'i str> {
    (atom, repeat::<_, _, (), _, _>(0.., (b'.', atom)))
        .take()
        .try_map(core::str::from_utf8)
        .parse_next(input)
}

/// The `Dot-string` a server may send: `atext` and dots in any order, at least one of them, so
/// that a dot may lead, end or be doubled. RFC 5321 §4.1.2 does not allow these, but servers send
/// them, and the address must be kept as sent to reach its mailbox.
fn lenient_dot_string<'i>(input: &mut &'i [u8]) -> ModalResult<&'i str> {
    repeat::<_, _, (), _, _>(1.., alt((atext, b'.'.void())))
        .take()
        .try_map(core::str::from_utf8)
        .parse_next(input)
}

/// `Atom` (RFC 5321 §4.1.2): one or more `atext`.
fn atom(input: &mut &[u8]) -> ModalResult<()> {
    repeat(1.., atext).parse_next(input)
}

/// `atext` (RFC 5322 §3.2.3), which RFC 6531 §3.3 extends with `UTF8-non-ascii`. A run of ASCII
/// `atext` is read at once.
fn atext(input: &mut &[u8]) -> ModalResult<()> {
    alt((
        take_while(1.., is_ascii_atext).void(),
        utf8_non_ascii.void(),
    ))
    .parse_next(input)
}

/// Whether `byte` is ASCII `atext` (RFC 5322 §3.2.3): a letter, a digit, or a graphic character
/// that is not one of the specials.
pub(super) const fn is_ascii_atext(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'/'
                | b'='
                | b'?'
                | b'^'
                | b'_'
                | b'`'
                | b'{'
                | b'|'
                | b'}'
                | b'~'
        )
}

/// `UTF8-non-ascii` (RFC 6532 §3.1): one character outside ASCII, as one UTF-8 sequence of two
/// to four octets (RFC 3629 §4). The sequence is checked here, where the grammar allows it.
fn utf8_non_ascii<'i>(input: &mut &'i [u8]) -> ModalResult<&'i [u8]> {
    let width = peek(any.verify_map(utf8_width)).parse_next(input)?;
    take(width)
        .verify(|sequence: &[u8]| core::str::from_utf8(sequence).is_ok())
        .parse_next(input)
}

/// The length of the UTF-8 sequence that `lead` starts, by RFC 3629 §4, or `None` when `lead`
/// cannot start a sequence outside ASCII.
const fn utf8_width(lead: u8) -> Option<usize> {
    match lead {
        0xC2..=0xDF => Some(2),
        0xE0..=0xEF => Some(3),
        0xF0..=0xF4 => Some(4),
        _ => None,
    }
}

/// `Quoted-string` (RFC 5321 §4.1.2): its content, without the quotes, and with each quoted pair
/// replaced by the character it quotes.
fn quoted_string(input: &mut &[u8]) -> ModalResult<String> {
    delimited(
        b'"',
        repeat(0.., qcontent_smtp).fold(String::new, |mut content, piece: &str| {
            content.push_str(piece);
            content
        }),
        b'"',
    )
    .parse_next(input)
}

/// `QcontentSMTP` (RFC 5321 §4.1.2): `qtextSMTP` or `quoted-pairSMTP`, as the text it stands for.
fn qcontent_smtp<'i>(input: &mut &'i [u8]) -> ModalResult<&'i str> {
    alt((qtext_smtp, quoted_pair_smtp)).parse_next(input)
}

/// `qtextSMTP` (RFC 5321 §4.1.2), which RFC 6531 §3.3 extends with `UTF8-non-ascii`. A run of
/// it is read at once.
fn qtext_smtp<'i>(input: &mut &'i [u8]) -> ModalResult<&'i str> {
    repeat::<_, _, (), _, _>(
        1..,
        alt((
            take_while(1.., is_ascii_qtext).void(),
            utf8_non_ascii.void(),
        )),
    )
    .take()
    .try_map(core::str::from_utf8)
    .parse_next(input)
}

/// Whether `byte` is ASCII `qtextSMTP` (RFC 5321 §4.1.2): a graphic character or a space, but not
/// a quote or a backslash.
const fn is_ascii_qtext(byte: u8) -> bool {
    matches!(byte, 32..=33 | 35..=91 | 93..=126)
}

/// `quoted-pairSMTP` (RFC 5321 §4.1.2): a backslash and a graphic character or a space, as the
/// character it quotes.
fn quoted_pair_smtp<'i>(input: &mut &'i [u8]) -> ModalResult<&'i str> {
    preceded(b'\\', take_while(1, |byte: u8| matches!(byte, 32..=126)))
        .try_map(core::str::from_utf8)
        .parse_next(input)
}

/// `address-literal` (RFC 5321 §4.1.2 and §4.1.3): an address in brackets. Each form must end
/// at the closing bracket, so that a form that reads only part of the text gives way to the next.
fn address_literal<'i>(input: &mut &'i [u8]) -> ModalResult<HostSyntax<'i>> {
    delimited(
        b'[',
        alt((
            terminated(ipv4_address_literal, peek(b']')).map(HostSyntax::Ipv4),
            terminated(ipv6_address_literal, peek(b']')).map(HostSyntax::Ipv6),
            general_address_literal.value(HostSyntax::General),
        )),
        b']',
    )
    .parse_next(input)
}

/// `IPv4-address-literal` (RFC 5321 §4.1.3): four `Snum` joined by dots.
fn ipv4_address_literal(input: &mut &[u8]) -> ModalResult<Ipv4Addr> {
    (
        snum,
        preceded(b'.', snum),
        preceded(b'.', snum),
        preceded(b'.', snum),
    )
        .map(|(first, second, third, fourth)| Ipv4Addr::new(first, second, third, fourth))
        .parse_next(input)
}

/// `Snum` (RFC 5321 §4.1.3): one to three digits, of a value from 0 to 255.
fn snum(input: &mut &[u8]) -> ModalResult<u8> {
    take_while(1..=3, |byte: u8| byte.is_ascii_digit())
        .try_map(core::str::from_utf8)
        .try_map(str::parse::<u8>)
        .parse_next(input)
}

/// `IPv6-address-literal` (RFC 5321 §4.1.3): the tag `IPv6:`, in any case as every ABNF string
/// is (RFC 5234 §2.3), and an `IPv6-addr`.
fn ipv6_address_literal(input: &mut &[u8]) -> ModalResult<Ipv6Addr> {
    preceded(Caseless("IPv6:"), ipv6_addr).parse_next(input)
}

/// `IPv6-addr` (RFC 5321 §4.1.3). Each form must end at the closing bracket, so that a form that
/// reads only part of the address gives way to the next.
fn ipv6_addr(input: &mut &[u8]) -> ModalResult<Ipv6Addr> {
    alt((
        terminated(ipv6_full, peek(b']')),
        terminated(ipv6_comp, peek(b']')),
        terminated(ipv6v4_full, peek(b']')),
        terminated(ipv6v4_comp, peek(b']')),
    ))
    .parse_next(input)
}

/// `IPv6-hex` (RFC 5321 §4.1.3): one to four hexadecimal digits.
fn ipv6_hex(input: &mut &[u8]) -> ModalResult<u16> {
    take_while(1..=4, |byte: u8| byte.is_ascii_hexdigit())
        .try_map(core::str::from_utf8)
        .try_map(|digits: &str| u16::from_str_radix(digits, 16))
        .parse_next(input)
}

/// `[IPv6-hex *n(":" IPv6-hex)]` (RFC 5321 §4.1.3): at most `most` groups joined by colons, or
/// none.
fn hex_groups(most: usize, input: &mut &[u8]) -> ModalResult<Vec<u16>> {
    let Some(first) = opt(ipv6_hex).parse_next(input)? else {
        return Ok(Vec::new());
    };
    let more: Vec<u16> =
        repeat(0..=most.saturating_sub(1), preceded(b':', ipv6_hex)).parse_next(input)?;
    let mut groups = Vec::with_capacity(more.len().saturating_add(1));
    groups.push(first);
    groups.extend(more);
    Ok(groups)
}

/// `IPv6-full` (RFC 5321 §4.1.3): eight groups joined by colons.
fn ipv6_full(input: &mut &[u8]) -> ModalResult<Ipv6Addr> {
    (ipv6_hex, repeat(7, preceded(b':', ipv6_hex)))
        .verify_map(|(first, more): (u16, Vec<u16>)| {
            let mut groups = vec![first];
            groups.extend(more);
            expanded(&groups, &[], 8)
        })
        .parse_next(input)
}

/// `IPv6-comp` (RFC 5321 §4.1.3): groups, `::`, and groups, with at most six groups in all, so
/// that `::` stands for at least two groups of zeros.
fn ipv6_comp(input: &mut &[u8]) -> ModalResult<Ipv6Addr> {
    let left = hex_groups(6, input)?;
    let _: &[u8] = b"::".parse_next(input)?;
    let right = hex_groups(6, input)?;
    // The bound on the groups is a rule of the address, not of the syntax, so it is checked once
    // both sides are read.
    expanded(&left, &right, 6).ok_or_else(|| ParserError::from_input(input))
}

/// `IPv6v4-full` (RFC 5321 §4.1.3): six groups joined by colons, a colon, and an IPv4 address.
fn ipv6v4_full(input: &mut &[u8]) -> ModalResult<Ipv6Addr> {
    (
        ipv6_hex,
        repeat(5, preceded(b':', ipv6_hex)),
        b':',
        ipv4_address_literal,
    )
        .verify_map(|(first, more, _, ipv4): (u16, Vec<u16>, u8, Ipv4Addr)| {
            let mut groups = vec![first];
            groups.extend(more);
            groups.extend(ipv4_groups(ipv4));
            expanded(&groups, &[], 8)
        })
        .parse_next(input)
}

/// `IPv6v4-comp` (RFC 5321 §4.1.3): groups, `::`, groups each followed by a colon, and an IPv4
/// address, with at most four groups besides the IPv4 address, so that `::` stands for at least
/// two groups of zeros.
fn ipv6v4_comp(input: &mut &[u8]) -> ModalResult<Ipv6Addr> {
    let left = hex_groups(4, input)?;
    let _: &[u8] = b"::".parse_next(input)?;
    let mut right: Vec<u16> = repeat(0..=4, terminated(ipv6_hex, b':')).parse_next(input)?;
    let ipv4 = ipv4_address_literal(input)?;
    let groups_before_ipv4 = left.len().saturating_add(right.len());
    if groups_before_ipv4 > 4 {
        return Err(ParserError::from_input(input));
    }
    right.extend(ipv4_groups(ipv4));
    expanded(&left, &right, 8).ok_or_else(|| ParserError::from_input(input))
}

/// The two groups an IPv4 address fills at the end of an IPv6 address.
const fn ipv4_groups(ipv4: Ipv4Addr) -> [u16; 2] {
    let [first, second, third, fourth] = ipv4.octets();
    [
        u16::from_be_bytes([first, second]),
        u16::from_be_bytes([third, fourth]),
    ]
}

/// The IPv6 address of the groups `left`, then groups of zeros, then the groups `right`, or
/// `None` when the two sides hold more than `most` groups or more than eight.
fn expanded(left: &[u16], right: &[u16], most: usize) -> Option<Ipv6Addr> {
    let given = left.len().checked_add(right.len())?;
    if given > most {
        return None;
    }
    let zeros = 8_usize.checked_sub(given)?;
    let segments: Vec<u16> = left
        .iter()
        .copied()
        .chain(core::iter::repeat_n(0, zeros))
        .chain(right.iter().copied())
        .collect();
    <[u16; 8]>::try_from(segments).ok().map(Ipv6Addr::from)
}

/// `General-address-literal` (RFC 5321 §4.1.3): a tag, a colon and `dcontent`. The tag `IPv6` is
/// refused here, since it names the syntax of `IPv6-address-literal`, which the text did not meet.
fn general_address_literal(input: &mut &[u8]) -> ModalResult<()> {
    (
        standardized_tag.verify(|tag: &[u8]| !tag.eq_ignore_ascii_case(b"IPv6")),
        b':',
        take_while(1.., is_dcontent),
    )
        .void()
        .parse_next(input)
}

/// `Standardized-tag` (RFC 5321 §4.1.3), which is an `Ldh-str` (RFC 5321 §4.1.2): letters,
/// digits and hyphens, ending in a letter or a digit.
fn standardized_tag<'i>(input: &mut &'i [u8]) -> ModalResult<&'i [u8]> {
    take_while(1.., |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-')
        .verify(|tag: &[u8]| tag.last().is_some_and(u8::is_ascii_alphanumeric))
        .parse_next(input)
}

/// Whether `byte` is `dcontent` (RFC 5321 §4.1.3): printable ASCII but `[`, `\` and `]`.
const fn is_dcontent(byte: u8) -> bool {
    matches!(byte, 33..=90 | 94..=126)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ipv6(text: &[u8]) -> Option<Ipv6Addr> {
        let mut input = text;
        terminated(ipv6_addr, b']').parse_next(&mut input).ok()
    }

    #[test]
    fn each_form_of_an_ipv6_address_is_read() {
        let address = |text: &str| text.parse::<Ipv6Addr>().ok();
        assert_eq!(
            ipv6(b"1:2:3:4:5:6:7:8]"),
            address("1:2:3:4:5:6:7:8"),
            "full"
        );
        assert_eq!(ipv6(b"2001:db8::1]"), address("2001:db8::1"), "compressed");
        assert_eq!(ipv6(b"::]"), address("::"), "all zeros");
        assert_eq!(
            ipv6(b"1:2:3:4:5:6::]"),
            address("1:2:3:4:5:6::"),
            "six groups and ::"
        );
        assert_eq!(
            ipv6(b"1:2:3:4:5:6:192.0.2.1]"),
            address("1:2:3:4:5:6:192.0.2.1"),
            "full with IPv4",
        );
        assert_eq!(
            ipv6(b"::ffff:192.0.2.1]"),
            address("::ffff:192.0.2.1"),
            "compressed with IPv4",
        );
        assert_eq!(
            ipv6(b"::1.2.3.4]"),
            address("::1.2.3.4"),
            "only IPv4 after ::"
        );
    }

    #[test]
    fn an_ipv6_address_outside_the_grammar_is_refused() {
        assert_eq!(ipv6(b"1:2:3:4:5:6:7::]"), None, "seven groups and ::");
        assert_eq!(ipv6(b"1:2:3:4:5:6:7]"), None, "seven groups");
        assert_eq!(
            ipv6(b"1:2:3:4:5::1.2.3.4]"),
            None,
            "five groups, :: and IPv4"
        );
        assert_eq!(ipv6(b"1::2::3]"), None, "two ::");
        assert_eq!(ipv6(b"12345::]"), None, "five digits");
    }

    #[test]
    fn a_stray_dot_is_found_where_it_first_stands() {
        assert_eq!(first_stray_dot("a.b"), None, "single dots between atoms");
        assert_eq!(first_stray_dot(".a"), Some(0), "a leading dot");
        assert_eq!(first_stray_dot("a."), Some(1), "a trailing dot");
        assert_eq!(first_stray_dot("a..b"), Some(2), "the second of two dots");
        assert_eq!(first_stray_dot("."), Some(0), "a dot alone");
    }
}
