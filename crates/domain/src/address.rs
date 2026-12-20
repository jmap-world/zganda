// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! E-mail addresses: a local part, an `@`, and a domain name or an address literal.
//!
//! An address is read by the grammar of `Mailbox` in RFC 5321 §4.1.2, as RFC 6531 §3.3 extends it
//! to UTF-8, on one of two paths. [`EmailAddress::typed`] reads what the user typed, by the
//! grammar and limits in full. [`EmailAddress::received`] reads what a server sent, repairs
//! white space and a dot at the end of the domain, and keeps a long local part or one with stray
//! dots as sent, since a reply must reach it. Each repair is returned as data.
//!
//! An address, its local part and its host are private content: their `Debug` forms name their
//! types only, and they have no `Display`. The text is reached by [`EmailAddress::to_text`].

mod email_address;
mod grammar;
mod host;
mod local_part;
mod print;

pub use email_address::{ADDRESS_MAX_OCTETS, EmailAddress};
pub use host::Host;
pub use local_part::{LOCAL_PART_MAX_OCTETS, LOCAL_PART_RECEIVED_MAX_OCTETS, LocalPart};

use crate::domain_name::DomainNameError;
use crate::parsed::{ByteOffset, Parsed};

/// Whether `byte` is ASCII `atext` (RFC 5322 §3.2.3), for the spoofing checks, which judge a
/// local part by the same character classes as the grammar.
pub(crate) const fn is_ascii_atext(byte: u8) -> bool {
    grammar::is_ascii_atext(byte)
}

/// Whether `content` is a `Dot-string` of RFC 5321 §4.1.2, as RFC 6531 §3.3 extends it, which
/// is a `dot-atom-text` of RFC 5322 §3.2.3 whose `atext` holds every character outside ASCII.
pub(crate) fn is_dot_string(content: &str) -> bool {
    print::is_dot_string(content)
}

/// Why text is not an e-mail address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum AddressError {
    /// The input is longer than [`RECEIVED_INPUT_MAX_OCTETS`], so it was not read.
    ///
    /// [`RECEIVED_INPUT_MAX_OCTETS`]: crate::parsed::RECEIVED_INPUT_MAX_OCTETS
    #[error("the text of an address is longer than its bound, so it was not read")]
    InputTooLong,
    /// The input is not UTF-8.
    #[error("an address is not UTF-8, at octet {}", offset.get())]
    NotUtf8 {
        /// The first octet that is not part of a valid UTF-8 sequence.
        offset: ByteOffset,
    },
    /// The input is not a `Mailbox` of RFC 5321 §4.1.2.
    #[error("an address breaks the grammar of RFC 5321, at octet {}", offset.get())]
    Syntax {
        /// Where the grammar stops.
        offset: ByteOffset,
    },
    /// The text form of the local part is longer than its bound: [`LOCAL_PART_MAX_OCTETS`]
    /// when typed, [`LOCAL_PART_RECEIVED_MAX_OCTETS`] when received.
    #[error("the local part of an address is longer than its bound")]
    LocalPartTooLong,
    /// The text form of an address typed by the user is longer than [`ADDRESS_MAX_OCTETS`].
    #[error("an address is longer than {ADDRESS_MAX_OCTETS} octets")]
    AddressTooLong,
    /// The address literal is neither IPv4 nor IPv6, the only kinds a standard registers.
    #[error("an address literal is neither IPv4 nor IPv6")]
    UnsupportedLiteral,
    /// The domain is not a domain name.
    #[error("the domain of an address is not valid: {0}")]
    Domain(DomainNameError),
}

/// Checks the address reader on one arbitrary input.
///
/// Input that is not an address is accepted without complaint. An address that is received must
/// read again from its text form as the same address, with no tolerance that changes the text;
/// that text, when typed, must give the same address. Text that `typed` accepts must be received
/// as the same address with no tolerance. A fuzz target and the replay of its corpus call it, so
/// that both check one law.
///
/// # Panics
///
/// When any of those laws fails.
pub fn fuzz_one(bytes: &[u8]) {
    if let Ok(parsed) = EmailAddress::received(bytes) {
        let address = parsed.value();
        let text = address.to_text();
        let again = EmailAddress::received(text.as_bytes())
            .expect("a received address's text form must read again");
        assert_eq!(
            again.value(),
            address,
            "a received address's text form must read as the same address",
        );
        assert!(
            again
                .tolerances()
                .iter()
                .all(|tolerated| !tolerated.tolerance().changes_text()),
            "reading a received address's text form again must change nothing more",
        );
        if let Ok(typed) = EmailAddress::typed(&text) {
            assert_eq!(
                &typed, address,
                "a received address's text form, typed, must give the same address",
            );
        }
    }
    if let Ok(text) = core::str::from_utf8(bytes)
        && let Ok(typed) = EmailAddress::typed(text)
    {
        assert_eq!(
            EmailAddress::received(bytes),
            Ok(Parsed::new(typed, Vec::new())),
            "what typed accepts must be received as the same address, with no tolerance",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzz_one_accepts_what_is_not_an_address() {
        fuzz_one(&[0xff, 0xfe]);
        fuzz_one(b"");
        fuzz_one(b"a@");
        fuzz_one(b"@example.com");
        fuzz_one(b" a..b@Example.com. ");
        fuzz_one(b"\"john smith\"@example.com");
        fuzz_one(b"a@[IPv6:::ffff:192.0.2.1]");
    }

    #[test]
    fn address_errors_are_written_without_the_input() {
        assert_eq!(
            AddressError::Syntax {
                offset: ByteOffset::new(3)
            }
            .to_string(),
            "an address breaks the grammar of RFC 5321, at octet 3",
            "a syntax error names its offset",
        );
        assert_eq!(
            AddressError::Domain(DomainNameError::NotIdna).to_string(),
            "the domain of an address is not valid: a domain name breaks a rule of IDNA",
            "a domain's error is written within",
        );
    }
}
