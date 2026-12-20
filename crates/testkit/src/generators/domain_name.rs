// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for domain names.

use proptest::prelude::*;
use proptest::sample::select;
use zganda_domain::domain_name::DomainName;

use super::matching;

/// Labels outside ASCII that UTS #46 accepts, in several scripts and both directions, written
/// as a user types them, some in upper case.
const UNICODE_LABELS: [&str; 10] = [
    "Bücher",
    "münchen",
    "παράδειγμα",
    "ПРИМЕР",
    "例え",
    "テスト",
    "한국",
    "उदाहरण",
    "مثال",
    "דוגמה",
];

/// A label of letters, digits and hyphens that the hyphen checks and the bidirectional rules
/// accept: it starts with a letter, ends with a letter or a digit, and never has two hyphens in
/// a row, so never at its third and fourth octets. It holds at most 43 octets.
fn ascii_label() -> impl Strategy<Value = String> {
    matching("[a-zA-Z][a-zA-Z0-9]{0,2}([a-zA-Z0-9]|-[a-zA-Z0-9]){0,20}")
}

/// Any domain name of two to four labels, each of letters, digits and hyphens or one of a fixed
/// list of labels outside ASCII, built by [`DomainName::typed`].
///
/// # Panics
///
/// When [`DomainName::typed`] refuses such a name, which it must accept: each label is valid,
/// and four labels hold well under the DNS's 253 octets. The test that draws the value then
/// fails, instead of the value being left out.
pub fn domain_name() -> impl Strategy<Value = DomainName> {
    let label = prop_oneof![
        3 => ascii_label(),
        1 => select(UNICODE_LABELS.as_slice()).prop_map(String::from),
    ];
    proptest::collection::vec(label, 2..=4).prop_map(|labels| {
        DomainName::typed(&labels.join("."))
            .expect("valid labels, few enough to be within the DNS's lengths, are a domain name")
    })
}
