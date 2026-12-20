// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The text form of an address, as strict as the grammar is liberal.
//!
//! A local part is written as a `Dot-string` when its content is one, and as a `Quoted-string`
//! otherwise, which is the least quoting RFC 5321 §4.1.2 asks a sender to use. A host is written
//! in its ASCII form, or as an address literal of RFC 5321 §4.1.3.

use super::grammar::is_ascii_atext;
use super::host::Host;

/// The text form of a local part whose content is `content`.
pub(super) fn local_part(content: &str) -> String {
    if is_dot_string(content) {
        return String::from(content);
    }
    // The content holds only what a `Quoted-string` can hold: printable ASCII, the space, and
    // characters outside ASCII. Of these, only the quote and the backslash need a backslash.
    let mut text = String::with_capacity(content.len().saturating_add(2));
    text.push('"');
    for character in content.chars() {
        if matches!(character, '"' | '\\') {
            text.push('\\');
        }
        text.push(character);
    }
    text.push('"');
    text
}

/// Whether `content` is a `Dot-string` of RFC 5321 §4.1.2, as RFC 6531 §3.3 extends it: atoms of
/// `atext` or characters outside ASCII, joined by single dots.
pub(super) fn is_dot_string(content: &str) -> bool {
    content.split('.').all(|atom| {
        !atom.is_empty()
            && atom
                .bytes()
                .all(|byte| !byte.is_ascii() || is_ascii_atext(byte))
    })
}

/// The text form of a host.
pub(super) fn host(host: &Host) -> String {
    match host {
        Host::Domain(name) => String::from(name.as_ascii()),
        Host::Ipv4(address) => format!("[{address}]"),
        Host::Ipv6(address) => format!("[IPv6:{address}]"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dot_string_is_written_without_quotes() {
        assert_eq!(local_part("john.smith"), "john.smith", "atoms and dots");
        assert_eq!(local_part("θσερ"), "θσερ", "text outside ASCII");
        assert_eq!(
            local_part("a!#$%&'*+-/=?^_`{|}~"),
            "a!#$%&'*+-/=?^_`{|}~",
            "every atext"
        );
    }

    #[test]
    fn content_that_is_not_a_dot_string_is_quoted() {
        assert_eq!(local_part("john smith"), "\"john smith\"", "a space");
        assert_eq!(local_part("a..b"), "\"a..b\"", "two dots");
        assert_eq!(local_part(".a"), "\".a\"", "a leading dot");
        assert_eq!(local_part(""), "\"\"", "empty");
        assert_eq!(
            local_part("a\"b\\c"),
            "\"a\\\"b\\\\c\"",
            "a quote and a backslash"
        );
    }
}
