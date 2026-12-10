// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The kinds of entity.
//!
//! The set of kinds is closed, so that a new kind stops the build wherever a decision depends on
//! it.

/// A kind of entity, for values that must name a kind without a type parameter, such as errors
/// and diagnostics.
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
)]
#[strum(serialize_all = "lowercase")]
pub enum Kind {
    /// An account on a server.
    Account,
    /// A mailbox, which holds messages.
    Mailbox,
    /// A message.
    Message,
    /// A thread, the messages of one conversation.
    Thread,
    /// An identity the user sends as.
    Identity,
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator as _;

    use super::*;

    #[test]
    fn kind_text_reads_back() {
        for kind in Kind::iter() {
            assert_eq!(
                kind.to_string().parse::<Kind>(),
                Ok(kind),
                "a kind reads back from its text"
            );
        }
        assert_eq!(
            Kind::Mailbox.to_string(),
            "mailbox",
            "the text is in lower case"
        );
    }

    #[test]
    fn kind_text_form() {
        let text = Kind::iter()
            .map(|kind| kind.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("kind_text_form", text);
    }
}
