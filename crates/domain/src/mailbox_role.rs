// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Mailbox roles, which say what a mailbox is for, such as the inbox or the sent mail.
//!
//! The set of roles is open: the IANA registry of RFC 8457 grows, and a server may send a role
//! this crate does not know. A known role is held as a [`KnownRole`], and any other as its name,
//! which is private content.

use core::fmt;
use core::str::FromStr as _;

use crate::keyword::{KeywordError, grammar_error};
use crate::parsed::{ByteOffset, Parsed};
use crate::problems::Problems;

/// The most octets a role holds. RFC 8621 §2 sets no limit on a role; a role is read with the
/// grammar of a keyword, so it takes the keyword's limit too (RFC 8621 §4.1.1).
pub const ROLE_MAX_OCTETS: usize = 255;

/// Why text is not a mailbox role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum RoleError {
    /// The text is empty, which a role never is.
    #[error("a mailbox role is never empty")]
    Empty,
    /// The text is longer than [`ROLE_MAX_OCTETS`].
    #[error("a mailbox role is longer than {ROLE_MAX_OCTETS} octets")]
    TooLong,
    /// The text holds a character outside the printable ASCII that a role allows, or one of the
    /// characters `( ) { ] % * " \`.
    #[error("a mailbox role holds a character it may not hold, at octet {}", offset.get())]
    Forbidden {
        /// The first octet of the first such character.
        offset: ByteOffset,
    },
    /// The text holds an upper-case letter. RFC 8621 §2 gives roles in lower case.
    #[error("a mailbox role holds an upper-case letter, at octet {}", offset.get())]
    UpperCase {
        /// The first upper-case letter.
        offset: ByteOffset,
    },
    /// The text names no [`KnownRole`]. Only reading a known role gives it: any other role that
    /// keeps the grammar is a [`MailboxRole::Other`].
    #[error("the text names no mailbox role this crate knows")]
    Unknown,
}

/// A role this crate knows, from RFC 6154 §2, RFC 8457 and RFC 8621 §2.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    strum::Display,
    strum::EnumString,
    strum::EnumIter,
    strum::IntoStaticStr,
)]
#[strum(
    serialize_all = "lowercase",
    parse_err_ty = Problems<RoleError>,
    parse_err_fn = unknown_role
)]
pub enum KnownRole {
    /// Where new mail arrives.
    Inbox,
    /// A virtual mailbox that holds every message.
    All,
    /// Where messages are kept once dealt with.
    Archive,
    /// Drafts not yet sent.
    Drafts,
    /// A virtual mailbox that holds every flagged message.
    Flagged,
    /// Spam.
    Junk,
    /// Copies of the messages the user sent.
    Sent,
    /// Messages the user deleted.
    Trash,
    /// Messages the server judges important.
    Important,
}

impl KnownRole {
    /// The role's text, as a server sends it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.into()
    }
}

/// The error of reading text that names no [`KnownRole`], which carries nothing of the text.
fn unknown_role(_text: &str) -> Problems<RoleError> {
    Problems::from(RoleError::Unknown)
}

/// The name of a role this crate does not know, with the grammar of a
/// [`KeywordName`](crate::keyword::KeywordName), and never the name of a [`KnownRole`].
///
/// Only [`MailboxRole`]'s constructors make one, so that a known name is never held here.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoleName(Box<str>);

impl RoleName {
    /// The name's text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for RoleName {
    /// Writes the type's name only, since the name is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoleName")
    }
}

/// What a mailbox is for.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MailboxRole {
    /// A role this crate knows.
    Known(KnownRole),
    /// Any other role.
    Other(RoleName),
}

impl MailboxRole {
    /// The role typed by the user.
    ///
    /// # Errors
    ///
    /// [`RoleError::Empty`] when the text is empty, [`RoleError::TooLong`] when it holds more
    /// than [`ROLE_MAX_OCTETS`] octets, and otherwise, at the first octet that breaks a rule,
    /// [`RoleError::Forbidden`] or [`RoleError::UpperCase`].
    pub fn typed(text: &str) -> Result<Self, Problems<RoleError>> {
        if let Some(error) = grammar_error(text, ROLE_MAX_OCTETS) {
            return Err(Problems::from(role_error(error)));
        }
        Ok(KnownRole::from_str(text).map_or_else(
            |_unknown| Self::Other(RoleName(Box::from(text))),
            Self::Known,
        ))
    }

    /// The role sent by a server.
    ///
    /// Nothing is repaired: RFC 8621 §2 has a server send a role in lower case, and a mailbox
    /// whose role cannot be read is better shown with no role than with a guessed one. Text that
    /// breaks the grammar is refused as it is when typed.
    ///
    /// # Errors
    ///
    /// Those of [`MailboxRole::typed`].
    pub fn received(text: &str) -> Result<Parsed<Self>, Problems<RoleError>> {
        Self::typed(text).map(|role| Parsed::new(role, Vec::new()))
    }

    /// The role's text, in lower case.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Known(known) => known.as_str(),
            Self::Other(name) => name.as_str(),
        }
    }
}

impl fmt::Debug for MailboxRole {
    /// Writes a known role in full and hides the name of any other, which is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Known(known) => f.debug_tuple("Known").field(known).finish(),
            Self::Other(_) => f.write_str("Other(<private>)"),
        }
    }
}

/// The role error that matches an error of the shared keyword grammar.
const fn role_error(error: KeywordError) -> RoleError {
    match error {
        KeywordError::Empty => RoleError::Empty,
        KeywordError::TooLong => RoleError::TooLong,
        KeywordError::Forbidden { offset } => RoleError::Forbidden { offset },
        KeywordError::UpperCase { offset } => RoleError::UpperCase { offset },
        KeywordError::Unknown => RoleError::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator as _;

    use super::*;

    #[test]
    fn text_that_names_no_known_role_is_refused_with_the_module_error() {
        assert_eq!(
            "scheduled".parse::<KnownRole>(),
            Err(Problems::from(RoleError::Unknown)),
            "the text is not a known role, and the error carries none of it",
        );
    }

    #[test]
    fn roles_read_as_known_in_lower_case() {
        let names = [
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
        let known: Vec<KnownRole> = KnownRole::iter().collect();
        assert_eq!(known.len(), names.len(), "nine roles are known");
        for (name, expected) in names.into_iter().zip(known) {
            assert_eq!(
                MailboxRole::typed(name),
                Ok(MailboxRole::Known(expected)),
                "typed"
            );
            assert_eq!(
                MailboxRole::received(name),
                Ok(Parsed::new(MailboxRole::Known(expected), Vec::new())),
                "received, with no tolerance",
            );
            assert_eq!(expected.as_str(), name, "the text is in lower case");
        }
    }

    #[test]
    fn an_upper_case_role_is_refused_on_both_paths() {
        let refused = Problems::from(RoleError::UpperCase {
            offset: ByteOffset::new(0),
        });
        assert_eq!(MailboxRole::typed("Inbox"), Err(refused.clone()), "typed");
        assert_eq!(
            MailboxRole::received("Inbox"),
            Err(refused),
            "received is not repaired"
        );
    }

    #[test]
    fn a_role_keeps_the_keyword_grammar() {
        assert_eq!(ROLE_MAX_OCTETS, 255, "the bound of a keyword");
        assert_eq!(
            MailboxRole::typed(""),
            Err(Problems::from(RoleError::Empty))
        );
        assert_eq!(
            MailboxRole::typed(&"a".repeat(256)),
            Err(Problems::from(RoleError::TooLong))
        );
        assert_eq!(
            MailboxRole::typed("x y"),
            Err(Problems::from(RoleError::Forbidden {
                offset: ByteOffset::new(1)
            }))
        );
        assert_eq!(
            MailboxRole::typed("subscribed").map(|role| role.as_str().to_owned()),
            Ok(String::from("subscribed")),
            "an unknown role is kept",
        );
    }

    #[test]
    fn an_unknown_role_debug_prints_no_content() {
        let secret = MailboxRole::typed("secret").unwrap();
        assert_eq!(
            format!("{secret:?}"),
            "Other(<private>)",
            "the name is hidden"
        );
        let MailboxRole::Other(name) = &secret else {
            panic!("an unknown name is other");
        };
        assert_eq!(format!("{name:?}"), "RoleName", "the name is hidden");
        assert_eq!(
            format!("{:?}", MailboxRole::Known(KnownRole::Inbox)),
            "Known(Inbox)",
            "a known role is written in full",
        );
    }

    #[test]
    fn mailbox_role_text_form() {
        let text = ["inbox", "x-custom"]
            .into_iter()
            .map(|name| MailboxRole::typed(name).unwrap().as_str().to_owned())
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("mailbox_role_text_form", text);
    }
}
