// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Strategies for keywords, mailbox roles and rights, and for the text keywords are read from.

use proptest::prelude::*;
use proptest::sample::{select, subsequence};
use zganda_domain::keyword::{KEYWORD_MAX_OCTETS, Keyword};
use zganda_domain::mailbox_right::MailboxRights;
use zganda_domain::mailbox_role::{MailboxRole, ROLE_MAX_OCTETS};

/// The names of the known keywords, as RFC 8621 §4.1.1 writes them.
const KNOWN_KEYWORDS: [&str; 8] = [
    "$draft",
    "$seen",
    "$flagged",
    "$answered",
    "$forwarded",
    "$phishing",
    "$junk",
    "$notjunk",
];

/// The names of the known mailbox roles, in lower case.
const KNOWN_ROLES: [&str; 9] = [
    "inbox",
    "all",
    "archive",
    "drafts",
    "flagged",
    "junk",
    "sent",
    "trash",
    "important",
];

/// Text with the grammar of a keyword: printable ASCII in lower case without
/// `( ) { ] % * " \`, short or at the bound.
fn name_text(max_octets: usize) -> impl Strategy<Value = String> {
    let class = "[!#$&'+,./0-9:;<=>?@^_`a-z|}~\\-\\[]";
    let near_bound = max_octets.saturating_sub(5);
    prop_oneof![
        4 => proptest::string::string_regex(&format!("{class}{{1,40}}"))
            .expect("the class of a keyword's characters is a valid pattern"),
        1 => proptest::string::string_regex(&format!("{class}{{{near_bound},{max_octets}}}"))
            .expect("the class of a keyword's characters is a valid pattern"),
    ]
}

/// Any keyword, known or not, built by [`Keyword::typed`].
///
/// # Panics
///
/// When [`Keyword::typed`] refuses a known name or text with the keyword grammar, which it must
/// accept. The test that draws the value then fails, instead of the value being left out.
pub fn keyword() -> impl Strategy<Value = Keyword> {
    prop_oneof![
        select(KNOWN_KEYWORDS.as_slice()).prop_map(String::from),
        name_text(KEYWORD_MAX_OCTETS),
    ]
    .prop_map(|text| Keyword::typed(&text).expect("text with the keyword grammar is a keyword"))
}

/// Any mailbox role, known or not, built by [`MailboxRole::typed`].
///
/// # Panics
///
/// When [`MailboxRole::typed`] refuses a known name or text with the keyword grammar, which it
/// must accept. The test that draws the value then fails, instead of the value being left out.
pub fn mailbox_role() -> impl Strategy<Value = MailboxRole> {
    prop_oneof![
        select(KNOWN_ROLES.as_slice()).prop_map(String::from),
        name_text(ROLE_MAX_OCTETS),
    ]
    .prop_map(|text| MailboxRole::typed(&text).expect("text with the keyword grammar is a role"))
}

/// Any set of mailbox rights, from none to all nine.
pub fn mailbox_rights() -> impl Strategy<Value = MailboxRights> {
    let all: Vec<_> = MailboxRights::all().iter().collect();
    let count = all.len();
    subsequence(all, 0..=count).prop_map(|rights| rights.into_iter().collect())
}

/// Text for the input of a keyword's or a role's constructor.
///
/// Known names in a random mix of cases are drawn often, so that the reading of a known name in
/// upper case is tried. The rest is printable ASCII with upper case and the forbidden characters,
/// text with a space, DEL or a letter outside ASCII, text around the bound, and any text.
///
/// # Panics
///
/// When one of its fixed patterns is not a valid pattern, which they all are.
pub fn keyword_text() -> impl Strategy<Value = String> {
    let around_bound = KEYWORD_MAX_OCTETS.saturating_sub(5);
    let past_bound = KEYWORD_MAX_OCTETS.saturating_add(5);
    prop_oneof![
        3 => select(KNOWN_KEYWORDS.iter().chain(&KNOWN_ROLES).copied().collect::<Vec<_>>())
            .prop_flat_map(|name| {
                proptest::collection::vec(any::<bool>(), name.len()).prop_map(move |upper| {
                    name.chars()
                        .zip(upper)
                        .map(|(letter, up)| if up { letter.to_ascii_uppercase() } else { letter })
                        .collect::<String>()
                })
            }),
        3 => "[\\x21-\\x7e]{1,40}",
        1 => "[ -~\\x7f\u{e9}]{0,12}",
        1 => proptest::string::string_regex(&format!("[a-zA-Z$]{{{around_bound},{past_bound}}}"))
            .expect("letters around the bound are a valid pattern"),
        1 => "\\PC{0,12}",
    ]
}
