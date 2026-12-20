// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An e-mail address, and its two ways in: typed by the user and received from a server.

use core::fmt;

use super::grammar::{self, Dots, HostText};
use super::host::Host;
use super::local_part::{LOCAL_PART_MAX_OCTETS, LOCAL_PART_RECEIVED_MAX_OCTETS, LocalPart};
use super::{AddressError, print};
use crate::domain_name::{DomainName, DomainNameError};
use crate::parsed::{ByteOffset, Parsed, RECEIVED_INPUT_MAX_OCTETS, Tolerance, Tolerated};
use crate::problems::Problems;

/// The most octets the text form of an address typed by the user holds: the path of 256 octets
/// that RFC 5321 §4.5.3.1.3 allows, less its two angle brackets.
pub const ADDRESS_MAX_OCTETS: usize = 254;

/// An e-mail address: a local part and a host.
///
/// Two addresses are equal when their local parts are equal octet for octet and their hosts are
/// equal. An address read from a server is kept as it was read, since a reply must reach it: its
/// local part may be longer than RFC 5321 allows, or hold stray dots.
///
/// An address is private content: its `Debug` form names its type only, and it has no
/// `Display`. Its text is reached by [`EmailAddress::to_text`].
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EmailAddress {
    local_part: LocalPart,
    host: Host,
}

impl EmailAddress {
    /// The address typed by the user.
    ///
    /// The text must be a `Mailbox` of RFC 5321 §4.1.2, as RFC 6531 §3.3 extends it to UTF-8,
    /// with the domain read as [`DomainName::typed`] reads it. Its limits are those of RFC 5321
    /// §4.5.3.1, each measured on the text form: a local part of [`LOCAL_PART_MAX_OCTETS`] and a
    /// whole address of [`ADDRESS_MAX_OCTETS`].
    ///
    /// # Errors
    ///
    /// [`AddressError::InputTooLong`] when the text holds more than
    /// [`RECEIVED_INPUT_MAX_OCTETS`] octets, and [`AddressError::Syntax`] when it is not a
    /// `Mailbox`. Otherwise every one of these that applies, together:
    /// [`AddressError::LocalPartTooLong`], [`AddressError::Domain`] for each error of the
    /// domain, [`AddressError::UnsupportedLiteral`] for an address literal that is neither IPv4
    /// nor IPv6, and, when the host is read, [`AddressError::AddressTooLong`].
    pub fn typed(text: &str) -> Result<Self, Problems<AddressError>> {
        if text.len() > RECEIVED_INPUT_MAX_OCTETS {
            return Err(Problems::from(AddressError::InputTooLong));
        }
        let mailbox = grammar::read(text.as_bytes(), Dots::Strict).map_err(Problems::from)?;
        let local_part = LocalPart::new(mailbox.local_part);
        let mut errors = Vec::new();
        if local_part.to_text().len() > LOCAL_PART_MAX_OCTETS {
            errors.push(AddressError::LocalPartTooLong);
        }
        let host = match host(mailbox.host, |domain| {
            DomainName::typed(domain).map(|name| Parsed::new(name, Vec::new()))
        }) {
            Ok(parsed) => parsed.into_value(),
            Err(problems) => return Err(joined(errors, problems)),
        };
        let address = Self { local_part, host };
        if address.to_text().len() > ADDRESS_MAX_OCTETS {
            errors.push(AddressError::AddressTooLong);
        }
        Problems::from_vec(errors).map_or(Ok(address), Err)
    }

    /// The address sent by a server.
    ///
    /// The bytes are read as [`EmailAddress::typed`] reads text, with these repairs, each
    /// reported as a [`Tolerated`] at its offset in the bytes, in their order:
    ///
    /// - space, tab, carriage return and line feed before and after the address are removed,
    ///   with [`Tolerance::SurroundingWhiteSpace`] at 0 and where the trailing run starts;
    /// - a local part whose text form holds more than [`LOCAL_PART_MAX_OCTETS`] octets is kept,
    ///   up to [`LOCAL_PART_RECEIVED_MAX_OCTETS`], with [`Tolerance::LongLocalPart`] where the
    ///   local part starts;
    /// - a `Dot-string` whose dot leads, ends or follows another dot is kept as sent, with
    ///   [`Tolerance::LocalPartDots`] at the first such dot;
    /// - the domain is read as [`DomainName::received`] reads it, so a dot at its end is removed,
    ///   with [`Tolerance::DomainTrailingDot`].
    ///
    /// The limit on the whole address does not apply, since the local part may be longer.
    ///
    /// # Errors
    ///
    /// [`AddressError::InputTooLong`] when the bytes are more than [`RECEIVED_INPUT_MAX_OCTETS`],
    /// before they are read; [`AddressError::NotUtf8`] at the first octet that is not UTF-8;
    /// [`AddressError::Syntax`] where the bytes stop being a `Mailbox`. Otherwise every one of
    /// these that applies, together: [`AddressError::LocalPartTooLong`] for a text form of more
    /// than [`LOCAL_PART_RECEIVED_MAX_OCTETS`] octets, [`AddressError::Domain`] for each error
    /// of the domain, and [`AddressError::UnsupportedLiteral`].
    pub fn received(bytes: &[u8]) -> Result<Parsed<Self>, Problems<AddressError>> {
        if bytes.len() > RECEIVED_INPUT_MAX_OCTETS {
            return Err(Problems::from(AddressError::InputTooLong));
        }
        let start = bytes
            .iter()
            .position(|&byte| !is_white_space(byte))
            .unwrap_or(bytes.len());
        let end = bytes
            .iter()
            .rposition(|&byte| !is_white_space(byte))
            .map_or(start, |last| last.saturating_add(1));
        let body = bytes.get(start..end).unwrap_or_default();
        let mailbox = grammar::read(body, Dots::Lenient)
            .map_err(|error| Problems::from(shifted(error, start)))?;

        let mut tolerances = Vec::new();
        if start > 0 {
            tolerances.push(Tolerated::new(
                Tolerance::SurroundingWhiteSpace,
                ByteOffset::new(0),
            ));
        }
        let local_part = LocalPart::new(mailbox.local_part);
        let mut errors = Vec::new();
        let printed = local_part.to_text().len();
        if printed > LOCAL_PART_RECEIVED_MAX_OCTETS {
            errors.push(AddressError::LocalPartTooLong);
        } else if printed > LOCAL_PART_MAX_OCTETS {
            tolerances.push(Tolerated::new(
                Tolerance::LongLocalPart,
                ByteOffset::new(start),
            ));
        } else {
            // Within the limit of RFC 5321, so nothing is tolerated.
        }
        if let Some(dot) = mailbox.stray_dot {
            tolerances.push(Tolerated::new(
                Tolerance::LocalPartDots,
                ByteOffset::new(start.saturating_add(dot)),
            ));
        }
        let host = match host(mailbox.host, DomainName::received) {
            Ok(parsed) => parsed,
            Err(problems) => return Err(joined(errors, problems)),
        };
        if let Some(problems) = Problems::from_vec(errors) {
            return Err(problems);
        }
        // The host's offsets count from where the body starts.
        tolerances.extend(host.tolerances().iter().map(|tolerated| {
            Tolerated::new(
                tolerated.tolerance(),
                ByteOffset::new(tolerated.offset().get().saturating_add(start)),
            )
        }));
        if end < bytes.len() {
            tolerances.push(Tolerated::new(
                Tolerance::SurroundingWhiteSpace,
                ByteOffset::new(end),
            ));
        }
        let address = Self {
            local_part,
            host: host.into_value(),
        };
        Ok(Parsed::new(address, tolerances))
    }

    /// The part before the `@`.
    #[must_use]
    pub const fn local_part(&self) -> &LocalPart {
        &self.local_part
    }

    /// The part after the `@`.
    #[must_use]
    pub const fn host(&self) -> &Host {
        &self.host
    }

    /// The text form, `local@host`: the local part as [`LocalPart::to_text`] writes it, and the
    /// host as its ASCII form, `[192.0.2.1]` or `[IPv6:2001:db8::1]`.
    #[must_use]
    pub fn to_text(&self) -> String {
        format!("{}@{}", self.local_part.to_text(), print::host(&self.host))
    }
}

impl fmt::Debug for EmailAddress {
    /// Writes the type's name only, since the address is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EmailAddress")
    }
}

/// Whether `byte` is white space that a server may send around an address: a space, a tab, a
/// carriage return or a line feed.
const fn is_white_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

/// The host the grammar read, with a domain's text read by `domain`. A domain's tolerances are
/// counted from where the grammar's input starts.
fn host(
    syntax: HostText<'_>,
    domain: impl FnOnce(&str) -> Result<Parsed<DomainName>, Problems<DomainNameError>>,
) -> Result<Parsed<Host>, Problems<AddressError>> {
    match syntax {
        HostText::Domain { text, offset } => {
            let parsed = domain(text).map_err(|problems| {
                let errors = problems.iter().copied().map(AddressError::Domain).collect();
                // The list holds one error for each of the domain's, so it is never empty.
                Problems::from_vec(errors)
                    .unwrap_or_else(|| Problems::from(AddressError::Domain(*problems.first())))
            })?;
            let tolerances = parsed
                .tolerances()
                .iter()
                .map(|tolerated| {
                    Tolerated::new(
                        tolerated.tolerance(),
                        ByteOffset::new(tolerated.offset().get().saturating_add(offset)),
                    )
                })
                .collect();
            Ok(Parsed::new(Host::Domain(parsed.into_value()), tolerances))
        }
        HostText::Ipv4(address) => Ok(Parsed::new(Host::Ipv4(address), Vec::new())),
        HostText::Ipv6(address) => Ok(Parsed::new(Host::Ipv6(address), Vec::new())),
        HostText::General => Err(Problems::from(AddressError::UnsupportedLiteral)),
    }
}

/// The errors `first`, then those of `then`, in that order.
fn joined(first: Vec<AddressError>, then: Problems<AddressError>) -> Problems<AddressError> {
    let all = first.into_iter().chain(then.iter().copied()).collect();
    // The list holds the errors of `then`, so it is never empty.
    Problems::from_vec(all).unwrap_or(then)
}

/// `error` with its offset moved `by` octets later, for an error found in a part of the input.
const fn shifted(error: AddressError, by: usize) -> AddressError {
    match error {
        AddressError::NotUtf8 { offset } => AddressError::NotUtf8 {
            offset: ByteOffset::new(offset.get().saturating_add(by)),
        },
        AddressError::Syntax { offset } => AddressError::Syntax {
            offset: ByteOffset::new(offset.get().saturating_add(by)),
        },
        AddressError::InputTooLong
        | AddressError::LocalPartTooLong
        | AddressError::AddressTooLong
        | AddressError::UnsupportedLiteral
        | AddressError::Domain(_) => error,
    }
}

#[cfg(test)]
mod tests {
    use core::net::{Ipv4Addr, Ipv6Addr};

    use super::*;

    fn at(offset: usize) -> ByteOffset {
        ByteOffset::new(offset)
    }

    fn refused(errors: Vec<AddressError>) -> Option<Problems<AddressError>> {
        Problems::from_vec(errors)
    }

    fn tolerated(tolerance: Tolerance, offset: usize) -> Tolerated {
        Tolerated::new(tolerance, at(offset))
    }

    fn domain(text: &str) -> Host {
        Host::Domain(DomainName::typed(text).unwrap())
    }

    #[test]
    fn a_plain_address_reads_and_prints() {
        let address = EmailAddress::typed("john.smith@Example.COM").unwrap();
        assert_eq!(
            address.local_part().as_str(),
            "john.smith",
            "the local part"
        );
        assert_eq!(address.host(), &domain("example.com"), "the host");
        assert_eq!(address.to_text(), "john.smith@example.com", "the text form");
        assert_eq!(
            EmailAddress::received(b"john.smith@Example.COM"),
            Ok(Parsed::new(address, Vec::new())),
            "received, with no tolerance",
        );
        assert_eq!(
            EmailAddress::typed("John@example.com")
                .unwrap()
                .local_part()
                .as_str(),
            "John",
            "the local part keeps its case",
        );
    }

    #[test]
    fn needless_quotes_are_removed_so_both_forms_are_one_address() {
        let quoted = EmailAddress::typed("\"a\"@example.com").unwrap();
        let plain = EmailAddress::typed("a@example.com").unwrap();
        assert_eq!(quoted, plain, "\"a\"@x and a@x are one address");
        assert_eq!(quoted.to_text(), "a@example.com", "printed without quotes");
        assert_eq!(
            EmailAddress::typed("\"\\a.b\"@example.com"),
            EmailAddress::typed("a.b@example.com"),
            "a needless quoted pair too",
        );
        assert_eq!(
            EmailAddress::received(b"\"a\"@example.com"),
            Ok(Parsed::new(plain, Vec::new())),
            "received, with no tolerance",
        );
    }

    #[test]
    fn a_quoted_local_part_with_a_space_prints_its_quotes_again() {
        let parsed = EmailAddress::received(b"\"john smith\"@example.com").unwrap();
        assert_eq!(parsed.tolerances(), [], "no tolerance");
        let address = parsed.into_value();
        assert_eq!(
            address.local_part().as_str(),
            "john smith",
            "the space is kept"
        );
        assert_eq!(
            address.to_text(),
            "\"john smith\"@example.com",
            "the quotes are printed again"
        );
        assert_eq!(
            EmailAddress::received(address.to_text().as_bytes()),
            Ok(Parsed::new(address.clone(), Vec::new())),
            "the text form reads as the same address, with no tolerance",
        );
        assert_eq!(
            EmailAddress::typed(&address.to_text()),
            Ok(address),
            "and is typed as the same address",
        );
        let escaped = EmailAddress::typed("\"a\\\"b\\\\c\"@example.com").unwrap();
        assert_eq!(escaped.local_part().as_str(), "a\"b\\c", "quoted pairs");
        assert_eq!(
            escaped.to_text(),
            "\"a\\\"b\\\\c\"@example.com",
            "printed with a backslash before the quote and the backslash",
        );
    }

    #[test]
    fn a_utf8_local_part_and_a_unicode_domain_are_read() {
        let address = EmailAddress::typed("θσερ@παράδειγμα.δοκιμή").unwrap();
        assert_eq!(address.local_part().as_str(), "θσερ", "the local part");
        assert_eq!(address.host(), &domain("παράδειγμα.δοκιμή"), "the host");
        assert_eq!(
            address.to_text(),
            "θσερ@xn--hxajbheg2az3al.xn--jxalpdlp",
            "the host is printed in its ASCII form",
        );
        assert_eq!(
            EmailAddress::typed(&address.to_text()),
            Ok(address),
            "the text form reads back",
        );
        assert_eq!(
            EmailAddress::typed("\"θ σ\"@example.com")
                .unwrap()
                .local_part()
                .as_str(),
            "θ σ",
            "UTF-8 in a quoted string",
        );
    }

    #[test]
    fn address_literals_are_read() {
        let ipv4 = EmailAddress::typed("a@[192.0.2.1]").unwrap();
        assert_eq!(
            ipv4.host(),
            &Host::Ipv4(Ipv4Addr::new(192, 0, 2, 1)),
            "IPv4"
        );
        assert_eq!(ipv4.to_text(), "a@[192.0.2.1]", "IPv4 printed");
        let ipv6 = EmailAddress::typed("a@[IPv6:2001:db8::1]").unwrap();
        assert_eq!(
            ipv6.host(),
            &Host::Ipv6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1)),
            "IPv6",
        );
        assert_eq!(ipv6.to_text(), "a@[IPv6:2001:db8::1]", "IPv6 printed");
        let long = EmailAddress::typed("a@[ipv6:2001:0DB8:0:0:0:0:0:1]").unwrap();
        assert_eq!(long, ipv6, "the tag in any case, and every group written");
        assert_eq!(
            long.to_text(),
            "a@[IPv6:2001:db8::1]",
            "printed canonically"
        );
        for written in [
            "a@[IPv6:1:0:2:3:4:5:6:7]",
            "a@[IPv6:1:2:3:4:5:6:0:0]",
            "a@[IPv6:::ffff:192.0.2.1]",
            "a@[IPv6:1:2:3:4:5:6:192.0.2.1]",
        ] {
            let address = EmailAddress::typed(written).unwrap();
            assert_eq!(
                EmailAddress::typed(&address.to_text()),
                Ok(address),
                "{written} printed reads back",
            );
        }
        assert_eq!(
            EmailAddress::typed("a@[IPv6:::ffff:192.0.2.1]")
                .unwrap()
                .to_text(),
            "a@[IPv6:::ffff:192.0.2.1]",
            "an IPv4 address mapped to IPv6 is printed with its IPv4 form",
        );
        let zeros = EmailAddress::typed("a@[010.000.002.001]").unwrap();
        assert_eq!(
            zeros.to_text(),
            "a@[10.0.2.1]",
            "leading zeros are not printed"
        );
        assert_eq!(
            EmailAddress::typed("a@[256.0.0.1]"),
            Err(Problems::from(AddressError::Syntax { offset: at(6) })),
            "an octet past 255, refused where the last form tried, a general literal, stops",
        );
        assert_eq!(
            EmailAddress::typed("a@[IPv6:1:2]").map_err(|problems| *problems.first()),
            Err(AddressError::Syntax { offset: at(3) }),
            "an IPv6 tag with a broken address is no general literal",
        );
    }

    #[test]
    fn a_general_address_literal_is_refused() {
        let refusal = Err(Problems::from(AddressError::UnsupportedLiteral));
        assert_eq!(EmailAddress::typed("a@[x400:c=gb;a=b]"), refusal, "typed");
        assert_eq!(
            EmailAddress::received(b"a@[x400:c=gb;a=b]"),
            refusal.map(|address| Parsed::new(address, Vec::new())),
            "received",
        );
    }

    #[test]
    fn a_local_part_of_64_octets_is_typed_and_65_is_refused() {
        assert_eq!(LOCAL_PART_MAX_OCTETS, 64, "the bound of RFC 5321");
        let at_bound = format!("{}@example.com", "a".repeat(64));
        assert_eq!(
            EmailAddress::typed(&at_bound).map(|address| address.local_part().to_text().len()),
            Ok(64),
            "64 octets",
        );
        let past = format!("{}@example.com", "a".repeat(65));
        assert_eq!(
            EmailAddress::typed(&past),
            Err(Problems::from(AddressError::LocalPartTooLong)),
            "65 octets",
        );
        let quoted = format!("\"{}\"@example.com", " ".repeat(63));
        assert_eq!(
            EmailAddress::typed(&quoted),
            Err(Problems::from(AddressError::LocalPartTooLong)),
            "the quotes count, since the text form is measured",
        );
    }

    #[test]
    fn a_local_part_of_65_to_255_octets_is_received_and_accepted() {
        assert_eq!(LOCAL_PART_RECEIVED_MAX_OCTETS, 255, "the received bound");
        for length in [65, 255] {
            let text = format!("{}@example.com", "a".repeat(length));
            let parsed = EmailAddress::received(text.as_bytes()).unwrap();
            assert_eq!(
                parsed.tolerances(),
                [tolerated(Tolerance::LongLocalPart, 0)],
                "{length} octets are tolerated",
            );
            assert_eq!(
                parsed.value().to_text(),
                text,
                "{length} octets are kept as sent"
            );
        }
    }

    #[test]
    fn a_local_part_of_256_octets_is_refused_even_when_received() {
        let text = format!("{}@example.com", "a".repeat(256));
        assert_eq!(
            EmailAddress::received(text.as_bytes()),
            Err(Problems::from(AddressError::LocalPartTooLong)),
            "past the received bound",
        );
        let dotted = format!("{}..a@example.com", "a".repeat(252));
        assert_eq!(
            EmailAddress::received(dotted.as_bytes()),
            Err(Problems::from(AddressError::LocalPartTooLong)),
            "255 octets as sent, but 257 in the text form, which quotes them",
        );
    }

    #[test]
    fn doubled_leading_and_trailing_dots_are_accepted_only_when_received() {
        // The grammar stops at the first dot that no atom follows; the stray dot is the first
        // that leads, ends or follows another dot.
        for (text, stop, dot) in [
            ("a..b@example.com", 1, 2),
            (".a@example.com", 0, 0),
            ("a.@example.com", 1, 1),
        ] {
            assert_eq!(
                EmailAddress::typed(text).map_err(|problems| *problems.first()),
                Err(AddressError::Syntax { offset: at(stop) }),
                "{text} typed is refused at a dot",
            );
            let parsed = EmailAddress::received(text.as_bytes()).unwrap();
            assert_eq!(
                parsed.tolerances(),
                [tolerated(Tolerance::LocalPartDots, dot)],
                "{text} received",
            );
            let address = parsed.into_value();
            let written = text.split_once('@').map(|(local, _)| local);
            assert_eq!(
                Some(address.local_part().as_str()),
                written,
                "{text} is kept as written"
            );
            let printed = address.to_text();
            assert!(printed.starts_with('"'), "{text} is printed in quotes");
            assert_eq!(
                EmailAddress::received(printed.as_bytes()),
                Ok(Parsed::new(address.clone(), Vec::new())),
                "{text} printed reads as the same address, with no tolerance",
            );
            assert_eq!(
                EmailAddress::typed(&printed),
                Ok(address),
                "{text} printed is typed"
            );
        }
    }

    #[test]
    fn surrounding_white_space_and_a_trailing_domain_dot_are_removed_only_when_received() {
        let address = EmailAddress::typed("a@example.com").unwrap();
        let text = " \t a@example.com. \r\n";
        assert!(EmailAddress::typed(text).is_err(), "typed is refused");
        assert_eq!(
            EmailAddress::received(text.as_bytes()),
            Ok(Parsed::new(
                address.clone(),
                vec![
                    tolerated(Tolerance::SurroundingWhiteSpace, 0),
                    tolerated(Tolerance::DomainTrailingDot, 16),
                    tolerated(Tolerance::SurroundingWhiteSpace, 17),
                ],
            )),
            "each repair, at its offset",
        );
        assert_eq!(
            EmailAddress::received(b"a@example.com\n"),
            Ok(Parsed::new(
                address.clone(),
                vec![tolerated(Tolerance::SurroundingWhiteSpace, 13)],
            )),
            "trailing white space alone",
        );
        assert_eq!(
            EmailAddress::received(b"  a@example.com."),
            Ok(Parsed::new(
                address,
                vec![
                    tolerated(Tolerance::SurroundingWhiteSpace, 0),
                    tolerated(Tolerance::DomainTrailingDot, 15),
                ],
            )),
            "the domain's dot counted from the start of the input",
        );
        assert_eq!(
            EmailAddress::typed("a@example.com."),
            Err(Problems::from(AddressError::Domain(
                DomainNameError::DnsLength
            ))),
            "a trailing dot typed is refused",
        );
    }

    #[test]
    fn invalid_utf8_is_refused_at_its_offset() {
        let not_utf8 = |offset| Err(Problems::from(AddressError::NotUtf8 { offset: at(offset) }));
        assert_eq!(
            EmailAddress::received(b"ab\xff@example.com"),
            not_utf8(2),
            "in a dot string",
        );
        assert_eq!(
            EmailAddress::received(b"a\xce@example.com"),
            not_utf8(1),
            "a sequence cut short",
        );
        assert_eq!(
            EmailAddress::received(b"\"a \xed\xa0\x80\"@example.com"),
            not_utf8(3),
            "a surrogate in a quoted string",
        );
        assert_eq!(
            EmailAddress::received(b"  a@exam\xc0\xafple.com"),
            not_utf8(8),
            "an overlong form in the domain, counted from the start of the input",
        );
        assert_eq!(
            EmailAddress::received(b"a b\xff@example.com"),
            Err(Problems::from(AddressError::Syntax { offset: at(1) })),
            "a syntax error before it comes first",
        );
    }

    #[test]
    fn an_address_past_254_octets_is_refused_when_typed() {
        assert_eq!(ADDRESS_MAX_OCTETS, 254, "the bound of RFC 5321");
        let label = "a".repeat(63);
        // A local part of 64 octets, the `@`, and a domain of 63 + 1 + 63 + 1 + `last` octets.
        let domain = |last: usize| format!("{label}.{label}.{}", "a".repeat(last));
        let at_bound = format!("{}@{}", "a".repeat(64), domain(61));
        assert_eq!(at_bound.len(), 254, "the address is at the bound");
        assert_eq!(
            EmailAddress::typed(&at_bound).map(|address| address.to_text().len()),
            Ok(254),
            "254 octets",
        );
        let past = format!("{}@{}", "a".repeat(64), domain(62));
        assert_eq!(
            EmailAddress::typed(&past),
            Err(Problems::from(AddressError::AddressTooLong)),
            "255 octets",
        );
        assert_eq!(
            EmailAddress::received(past.as_bytes()).map(|parsed| parsed.tolerances().len()),
            Ok(0),
            "the whole address has no limit when received",
        );
    }

    #[test]
    fn a_long_local_part_and_a_long_domain_are_both_reported() {
        let text = format!("{}@{}.example", "a".repeat(65), "a".repeat(300));
        assert_eq!(
            EmailAddress::typed(&text),
            Err(refused(vec![
                AddressError::LocalPartTooLong,
                AddressError::Domain(DomainNameError::TooLong),
            ])
            .unwrap()),
            "both limits, in order",
        );
        let local_and_address = format!("{}@{}a", "a".repeat(65), "a.".repeat(100));
        assert_eq!(
            EmailAddress::typed(&local_and_address),
            Err(refused(vec![
                AddressError::LocalPartTooLong,
                AddressError::AddressTooLong,
            ])
            .unwrap()),
            "the local part's limit and the address's",
        );
    }

    #[test]
    fn input_past_1024_octets_is_refused_before_it_is_read() {
        let past = format!("{}\u{ff}", "a".repeat(RECEIVED_INPUT_MAX_OCTETS));
        let refusal = Err(Problems::from(AddressError::InputTooLong));
        assert_eq!(EmailAddress::typed(&past), refusal, "typed");
        let mut bytes = vec![b'a'; RECEIVED_INPUT_MAX_OCTETS];
        bytes.push(0xff);
        assert_eq!(
            EmailAddress::received(&bytes),
            refusal.map(|address| Parsed::new(address, Vec::new())),
            "received, though the input is not UTF-8",
        );
        let spaced = format!("{}a@example.com", " ".repeat(RECEIVED_INPUT_MAX_OCTETS));
        assert_eq!(
            EmailAddress::received(spaced.as_bytes()).map(Parsed::into_value),
            Err(Problems::from(AddressError::InputTooLong)),
            "white space counts toward the bound",
        );
        let at_bound = format!(
            "{}a@example.com",
            " ".repeat(RECEIVED_INPUT_MAX_OCTETS - 13)
        );
        assert_eq!(
            EmailAddress::received(at_bound.as_bytes()).map(Parsed::into_value),
            EmailAddress::typed("a@example.com"),
            "input at the bound is read",
        );
    }

    #[test]
    fn a_syntax_error_is_reported_where_it_is() {
        let syntax = |offset| Err(Problems::from(AddressError::Syntax { offset: at(offset) }));
        assert_eq!(EmailAddress::typed(""), syntax(0), "empty");
        assert_eq!(EmailAddress::typed("a"), syntax(1), "no @");
        assert_eq!(
            EmailAddress::typed("@example.com"),
            syntax(0),
            "no local part"
        );
        assert_eq!(EmailAddress::typed("a b@example.com"), syntax(1), "a space");
        assert_eq!(
            EmailAddress::typed("\"ab@example.com"),
            syntax(15),
            "an open quote"
        );
        assert_eq!(EmailAddress::typed("a\0@example.com"), syntax(1), "a NUL");
        assert_eq!(
            EmailAddress::typed("a@[192.0.2.1]x"),
            syntax(13),
            "after a literal"
        );
        assert_eq!(
            EmailAddress::typed("a@b@example.com"),
            Err(Problems::from(AddressError::Domain(
                DomainNameError::NotIdna
            ))),
            "a second @ is in the domain",
        );
        assert_eq!(
            EmailAddress::received(b"  a b@example.com"),
            syntax(3).map(|address| Parsed::new(address, Vec::new())),
            "counted from the start of the input",
        );
    }

    #[test]
    fn address_debug_prints_no_content() {
        let address = EmailAddress::typed("secret@example.com").unwrap();
        assert_eq!(format!("{address:?}"), "EmailAddress", "the address");
        assert_eq!(
            format!("{:?}", address.local_part()),
            "LocalPart",
            "the local part"
        );
        assert_eq!(format!("{:?}", address.host()), "Host", "the host");
        let literal = EmailAddress::typed("a@[192.0.2.1]").unwrap();
        assert_eq!(format!("{:?}", literal.host()), "Host", "a literal host");
    }

    #[test]
    fn email_address_text_form() {
        let text = [
            "john.smith@Example.com",
            "\"john smith\"@example.com",
            "a@[IPv6:2001:DB8:0:0:0:0:0:1]",
        ]
        .into_iter()
        .map(|written| EmailAddress::typed(written).unwrap().to_text())
        .collect::<Vec<_>>()
        .join("\n");
        insta::assert_snapshot!("email_address_text_form", text);
    }

    #[test]
    fn typed_reads_input_of_exactly_1024_octets() {
        let at_bound = format!("{}@example.com", "a".repeat(RECEIVED_INPUT_MAX_OCTETS - 12));
        assert_eq!(
            at_bound.len(),
            RECEIVED_INPUT_MAX_OCTETS,
            "the text is at the bound"
        );
        assert_eq!(
            EmailAddress::typed(&at_bound),
            Err(refused(vec![
                AddressError::LocalPartTooLong,
                AddressError::AddressTooLong,
            ])
            .unwrap()),
            "read, and refused for its parts' limits, not for its length",
        );
    }

    #[test]
    fn a_character_of_four_utf8_octets_is_read() {
        let text = "\u{20000}@example.com";
        let address = EmailAddress::typed(text).unwrap();
        assert_eq!(address.to_text(), text, "typed, and printed as written");
        assert_eq!(
            EmailAddress::received(text.as_bytes()).map(Parsed::into_value),
            Ok(address),
            "received as the same address",
        );
    }

    #[test]
    fn an_ipv6_literal_ending_in_ipv4_with_a_gap_holds_at_most_four_groups() {
        assert_eq!(
            EmailAddress::typed("a@[IPv6:1:2::3:4:192.0.2.1]")
                .unwrap()
                .host(),
            &Host::Ipv6(Ipv6Addr::new(1, 2, 0, 0, 3, 4, 0xc000, 0x0201)),
            "four groups, the gap and the IPv4 address",
        );
        assert!(
            EmailAddress::typed("a@[IPv6:1:2:3::4:5:192.0.2.1]").is_err(),
            "five groups beside the gap are refused",
        );
    }
}
