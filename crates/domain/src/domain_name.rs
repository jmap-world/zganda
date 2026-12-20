// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Domain names, such as the part of an address after the `@`.
//!
//! A domain name may be written in any script. It is read by the processing of UTS #46 §4, as
//! RFC 5891 §5 asks of a client, and held in its ASCII form, in which a label outside ASCII is an
//! A-label (`xn--` and Punycode). The ASCII form is in lower case, so two spellings of one name
//! are one value and compare equal. The Unicode form is made again from it for display.
//!
//! A domain name is private content: its `Debug` form names its type only, and it has no
//! `Display`. Its text is reached by [`DomainName::as_ascii`] and [`DomainName::to_unicode`].

use core::fmt;

use enumset::EnumSet;
use idna::uts46::{AsciiDenyList, DnsLength, Hyphens, Uts46, verify_dns_length};

use crate::parsed::{ByteOffset, Parsed, RECEIVED_INPUT_MAX_OCTETS, Tolerance, Tolerated};
use crate::problems::Problems;
use crate::spoof::{self, Skeleton, SpoofWarning};

/// The most octets a domain name holds in its ASCII form, the limit RFC 5321 §4.5.3.1.2 sets.
pub const DOMAIN_MAX_OCTETS: usize = 255;

/// Why text is not a domain name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum DomainNameError {
    /// The text is empty, or holds only characters that UTS #46 removes.
    #[error("a domain name is never empty")]
    Empty,
    /// The ASCII form is longer than [`DOMAIN_MAX_OCTETS`], or the input is longer than
    /// [`RECEIVED_INPUT_MAX_OCTETS`], which is checked before the input is read.
    #[error("a domain name, or the text it is read from, is longer than its bound")]
    TooLong,
    /// The text breaks a rule of UTS #46 processing: a character a host name may not hold, such
    /// as `_` or a space, a hyphen where a label may not have one, a broken bidirectional or
    /// joiner rule, or an `xn--` label that is not the A-label of a valid U-label.
    #[error("a domain name breaks a rule of IDNA")]
    NotIdna,
    /// The ASCII form has an empty label, a label longer than 63 octets, or more than 253 octets
    /// in all, or it ends in a dot.
    #[error("a domain name breaks a length rule of the DNS")]
    DnsLength,
}

/// A domain name, held in its ASCII form, in lower case.
///
/// The ASCII form holds 1 to [`DOMAIN_MAX_OCTETS`] octets, meets the checks of UTS #46 with
/// STD3 rules and hyphen checks, and meets the length rules of the DNS, without a dot at the end.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DomainName(Box<str>);

impl DomainName {
    /// The domain name typed by the user.
    ///
    /// The text is read by UTS #46 `ToASCII`, non-transitional, with STD3 rules, the hyphen
    /// checks and the DNS lengths verified. A dot at the end is refused, as it names the root of
    /// the DNS, which no mail domain is written with.
    ///
    /// # Errors
    ///
    /// [`DomainNameError::TooLong`] when the text holds more than [`RECEIVED_INPUT_MAX_OCTETS`]
    /// octets, [`DomainNameError::Empty`] when it is empty or holds only characters UTS #46
    /// removes, [`DomainNameError::NotIdna`] when it breaks a rule of UTS #46,
    /// [`DomainNameError::TooLong`] when its ASCII form holds more than [`DOMAIN_MAX_OCTETS`]
    /// octets, and [`DomainNameError::DnsLength`] when its ASCII form breaks a DNS length rule
    /// or ends in a dot.
    pub fn typed(text: &str) -> Result<Self, Problems<DomainNameError>> {
        if text.len() > RECEIVED_INPUT_MAX_OCTETS {
            return Err(Problems::from(DomainNameError::TooLong));
        }
        if text.is_empty() {
            return Err(Problems::from(DomainNameError::Empty));
        }
        // The lengths are verified here rather than by `DnsLength::Verify`, which runs the same
        // `verify_dns_length` after the same processing but returns an error that does not say
        // which check failed. Doing it here names the failure without changing what is refused.
        let ascii = Uts46::new()
            .to_ascii(
                text.as_bytes(),
                AsciiDenyList::STD3,
                Hyphens::Check,
                DnsLength::Ignore,
            )
            .map_err(|_refused| Problems::from(DomainNameError::NotIdna))?;
        if ascii.is_empty() {
            return Err(Problems::from(DomainNameError::Empty));
        }
        if ascii.len() > DOMAIN_MAX_OCTETS {
            return Err(Problems::from(DomainNameError::TooLong));
        }
        if !verify_dns_length(&ascii, false) {
            return Err(Problems::from(DomainNameError::DnsLength));
        }
        Ok(Self(Box::from(ascii)))
    }

    /// The domain name sent by a server.
    ///
    /// A dot at the end, which a server may copy from a DNS record, is removed, with one
    /// [`Tolerance::DomainTrailingDot`] at its offset. The rest is read as [`DomainName::typed`]
    /// reads it.
    ///
    /// # Errors
    ///
    /// [`DomainNameError::TooLong`] when the text, with its dot, holds more than
    /// [`RECEIVED_INPUT_MAX_OCTETS`] octets, and otherwise as [`DomainName::typed`], for the
    /// text without its dot at the end; text that is only a dot is [`DomainNameError::Empty`].
    pub fn received(text: &str) -> Result<Parsed<Self>, Problems<DomainNameError>> {
        if text.len() > RECEIVED_INPUT_MAX_OCTETS {
            return Err(Problems::from(DomainNameError::TooLong));
        }
        let (body, tolerances) = text.strip_suffix('.').map_or_else(
            || (text, Vec::new()),
            |without| {
                let dot = ByteOffset::new(without.len());
                (
                    without,
                    vec![Tolerated::new(Tolerance::DomainTrailingDot, dot)],
                )
            },
        );
        Self::typed(body).map(|name| Parsed::new(name, tolerances))
    }

    /// The ASCII form, in lower case, as it is sent on the wire and compared.
    #[must_use]
    pub fn as_ascii(&self) -> &str {
        &self.0
    }

    /// The Unicode form, for display: each A-label turned back into its U-label.
    ///
    /// Showing it is not safe on its own, since a U-label may look like another name; the
    /// spoofing checks decide whether it is shown.
    #[must_use]
    pub fn to_unicode(&self) -> String {
        // The name passed these checks when it was made, so the conversion reports no error and
        // the text holds no replacement character.
        let (unicode, _valid) =
            Uts46::new().to_unicode(self.0.as_bytes(), AsciiDenyList::STD3, Hyphens::Check);
        unicode.into_owned()
    }

    /// The confusable skeleton of the Unicode form, which is equal for names that may look the
    /// same (UTS #39 §4).
    #[must_use]
    pub fn skeleton(&self) -> Skeleton {
        Skeleton::of(&self.to_unicode())
    }

    /// The rules of the e-mail security profile (UTS #39 §3.3) that the Unicode form breaks: a
    /// label that mixes scripts beyond the profile's restriction level.
    #[must_use]
    pub fn spoof_warnings(&self) -> EnumSet<SpoofWarning> {
        spoof::domain_warnings(&self.to_unicode())
    }
}

impl fmt::Debug for DomainName {
    /// Writes the type's name only, since the name is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DomainName")
    }
}

/// Checks the domain name reader on one arbitrary input.
///
/// Bytes that are not UTF-8, and text that is not a domain name, are accepted without complaint.
/// A domain name that is read must be held in lower-case ASCII, and must read as the same name
/// from its ASCII form and from its Unicode form. A fuzz target and the replay of its corpus call
/// it, so that both check one law.
///
/// # Panics
///
/// When a domain name read from the bytes is not held in lower-case ASCII, or does not read back
/// as the same name from either of its forms.
pub fn fuzz_one(bytes: &[u8]) {
    let Ok(text) = core::str::from_utf8(bytes) else {
        return;
    };
    let Ok(parsed) = DomainName::received(text) else {
        return;
    };
    let name = parsed.value();
    assert!(
        name.as_ascii()
            .bytes()
            .all(|byte| byte.is_ascii() && !byte.is_ascii_uppercase()),
        "a domain name is held in lower-case ASCII",
    );
    assert_eq!(
        DomainName::typed(name.as_ascii()).as_ref(),
        Ok(name),
        "a domain name's ASCII form must read as the same name",
    );
    assert_eq!(
        DomainName::typed(&name.to_unicode()).as_ref(),
        Ok(name),
        "a domain name's Unicode form must read as the same name",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused(error: DomainNameError) -> Result<DomainName, Problems<DomainNameError>> {
        Err(Problems::from(error))
    }

    #[test]
    fn a_unicode_domain_is_held_as_ascii_in_lower_case() {
        let name = DomainName::typed("Bücher.Example").unwrap();
        assert_eq!(name.as_ascii(), "xn--bcher-kva.example", "the ASCII form");
        assert_eq!(name.to_unicode(), "bücher.example", "the Unicode form");
        assert_eq!(
            DomainName::typed("XN--BCHER-KVA.EXAMPLE"),
            Ok(name),
            "an A-label in upper case is the same name",
        );
    }

    #[test]
    fn an_xn_label_that_does_not_decode_is_refused() {
        assert_eq!(
            DomainName::typed("xn--a.example"),
            refused(DomainNameError::NotIdna),
            "Punycode that decodes to nothing valid",
        );
        assert_eq!(
            DomainName::typed("xn--ls8h-.example"),
            refused(DomainNameError::NotIdna),
            "a label that ends in a hyphen",
        );
    }

    #[test]
    fn a_label_of_64_octets_is_refused() {
        let at_bound = format!("{}.example", "a".repeat(63));
        let past = format!("{}.example", "a".repeat(64));
        assert_eq!(
            DomainName::typed(&at_bound).map(|name| name.as_ascii().len()),
            Ok(71),
            "a label of 63 octets",
        );
        assert_eq!(
            DomainName::typed(&past),
            refused(DomainNameError::DnsLength),
            "a label of 64 octets",
        );
    }

    #[test]
    fn a_name_past_255_octets_is_refused() {
        assert_eq!(DOMAIN_MAX_OCTETS, 255, "the bound of RFC 5321");
        let label = "a".repeat(63);
        // Four labels of 63 octets and three dots: 255 octets.
        let at_bound = [label.as_str(); 4].join(".");
        let past = format!("{at_bound}a");
        assert_eq!(at_bound.len(), 255, "the name is at the bound");
        assert_eq!(
            DomainName::typed(&past),
            refused(DomainNameError::TooLong),
            "past the bound",
        );
        assert_eq!(
            DomainName::typed(&at_bound),
            refused(DomainNameError::DnsLength),
            "the DNS allows 253 octets without the dot at the end",
        );
        let longest = format!("{}.{}.{}.{}", label, label, label, "a".repeat(61));
        assert_eq!(
            DomainName::typed(&longest).map(|name| name.as_ascii().len()),
            Ok(253),
            "253 octets are a domain name",
        );
    }

    #[test]
    fn input_at_the_bound_is_read_and_input_past_it_is_refused() {
        assert_eq!(RECEIVED_INPUT_MAX_OCTETS, 1_024, "the bound on input");
        // U+00AD SOFT HYPHEN is two octets, and UTS #46 removes it, so this input of 1,024
        // octets maps to a short name.
        let at_bound = format!("ab{}.example", "\u{ad}".repeat(507));
        assert_eq!(
            at_bound.len(),
            RECEIVED_INPUT_MAX_OCTETS,
            "the input is at the bound"
        );
        let name = DomainName::typed("ab.example").unwrap();
        assert_eq!(
            DomainName::typed(&at_bound),
            Ok(name.clone()),
            "typed at the bound"
        );
        assert_eq!(
            DomainName::received(&at_bound),
            Ok(Parsed::new(name, Vec::new())),
            "received at the bound",
        );
        let past = format!("a{at_bound}");
        assert_eq!(past.len(), 1_025, "the input is one octet past the bound");
        assert_eq!(
            DomainName::typed(&past),
            refused(DomainNameError::TooLong),
            "typed past"
        );
        assert_eq!(
            DomainName::received(&past).map(Parsed::into_value),
            refused(DomainNameError::TooLong),
            "received past",
        );
        let past_with_dot = format!("{at_bound}.");
        assert_eq!(
            DomainName::received(&past_with_dot).map(Parsed::into_value),
            refused(DomainNameError::TooLong),
            "the dot at the end counts toward the bound",
        );
    }

    #[test]
    fn an_underscore_is_refused() {
        assert_eq!(
            DomainName::typed("_dmarc.example.com"),
            refused(DomainNameError::NotIdna),
            "STD3 rules allow letters, digits and hyphens only",
        );
        assert_eq!(
            DomainName::typed("a b.example"),
            refused(DomainNameError::NotIdna),
            "nor a space",
        );
    }

    #[test]
    fn a_trailing_dot_is_refused_when_typed_and_removed_when_received() {
        assert_eq!(
            DomainName::typed("example.com."),
            refused(DomainNameError::DnsLength),
            "a dot at the end typed",
        );
        let name = DomainName::typed("example.com").unwrap();
        assert_eq!(
            DomainName::received("example.com."),
            Ok(Parsed::new(
                name.clone(),
                vec![Tolerated::new(
                    Tolerance::DomainTrailingDot,
                    ByteOffset::new(11)
                )],
            )),
            "a dot at the end received is removed, at its offset",
        );
        assert_eq!(
            DomainName::received("example.com"),
            Ok(Parsed::new(name, Vec::new())),
            "without the dot, no tolerance",
        );
        assert_eq!(
            DomainName::received("example.com..").map(Parsed::into_value),
            refused(DomainNameError::DnsLength),
            "only one dot is removed",
        );
        assert_eq!(
            DomainName::received(".").map(Parsed::into_value),
            refused(DomainNameError::Empty),
            "a dot alone",
        );
        assert_eq!(
            DomainName::typed(""),
            refused(DomainNameError::Empty),
            "empty"
        );
    }

    #[test]
    fn domain_debug_prints_no_content() {
        let name = DomainName::typed("secret.example").unwrap();
        assert_eq!(format!("{name:?}"), "DomainName", "the name is hidden");
    }

    #[test]
    fn fuzz_one_accepts_what_is_not_a_domain_name() {
        fuzz_one(&[0xff, 0xfe]);
        fuzz_one(b"");
        fuzz_one(b"_.example");
        fuzz_one(b"B\xc3\xbccher.example.");
    }

    #[test]
    fn domain_name_text_form() {
        let text = ["example.com", "Bücher.Example", "παράδειγμα.example"]
            .into_iter()
            .map(|written| {
                let name = DomainName::typed(written).unwrap();
                format!("{} {}", name.as_ascii(), name.to_unicode())
            })
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("domain_name_text_form", text);
    }
}
