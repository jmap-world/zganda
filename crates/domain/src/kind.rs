// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The kinds of entity.
//!
//! The set of kinds is closed, so that a new kind stops the build wherever a decision depends on
//! it.

use core::fmt::Debug;

use crate::entity::{Account, Identity, Mailbox, Message, Thread};
use crate::problems::Problems;
use crate::view::{MailboxFilter, MailboxSort, MessageFilter, MessageSort};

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
#[strum(
    serialize_all = "lowercase",
    parse_err_ty = Problems<KindError>,
    parse_err_fn = unknown_kind
)]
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

/// Why text is not a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum KindError {
    /// The text names no kind.
    #[error("the text names no kind of entity")]
    Unknown,
}

/// The error of reading text that names no [`Kind`], which carries nothing of the text.
fn unknown_kind(_text: &str) -> Problems<KindError> {
    Problems::from(KindError::Unknown)
}

/// The seal of this crate's traits that other crates must not implement, by convention only:
/// see the module's documentation.
#[doc(hidden)]
pub mod __private;

/// An entity of the mail domain, which a type parameter can name, as in `Id<Mailbox>`.
///
/// Only this crate's entity types implement it, so that code generic over an entity can rely on
/// the set of entities being the one [`Kind`] lists.
pub trait Entity: __private::Sealed {
    /// The entity's kind, for errors and diagnostics, which name a kind without a type
    /// parameter.
    const KIND: Kind;
}

impl __private::Sealed for Account {}
impl __private::Sealed for Mailbox {}
impl __private::Sealed for Message {}
impl __private::Sealed for Thread {}
impl __private::Sealed for Identity {}

impl Entity for Account {
    const KIND: Kind = Kind::Account;
}

impl Entity for Mailbox {
    const KIND: Kind = Kind::Mailbox;
}

impl Entity for Message {
    const KIND: Kind = Kind::Message;
}

impl Entity for Thread {
    const KIND: Kind = Kind::Thread;
}

impl Entity for Identity {
    const KIND: Kind = Kind::Identity;
}

/// An entity a view can list, tied to the filter that picks its rows and the sort that orders
/// them.
///
/// It is sealed with [`Entity`], so only this crate's entities implement it.
pub trait Listed: Entity {
    /// What picks the rows of a list of this entity.
    type Filter: Clone + Eq + Debug;
    /// What orders the rows of a list of this entity.
    type Sort: Clone + Eq + Debug;
}

impl Listed for Mailbox {
    type Filter = MailboxFilter;
    type Sort = MailboxSort;
}

impl Listed for Message {
    type Filter = MessageFilter;
    type Sort = MessageSort;
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator as _;

    use super::*;

    #[test]
    fn text_that_names_no_kind_is_refused_with_the_module_error() {
        assert_eq!(
            "note".parse::<Kind>(),
            Err(Problems::from(KindError::Unknown)),
            "the text is not a kind, and the error carries none of it",
        );
    }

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
    fn each_entity_names_its_kind() {
        assert_eq!(Account::KIND, Kind::Account, "an account");
        assert_eq!(Mailbox::KIND, Kind::Mailbox, "a mailbox");
        assert_eq!(Message::KIND, Kind::Message, "a message");
        assert_eq!(Thread::KIND, Kind::Thread, "a thread");
        assert_eq!(Identity::KIND, Kind::Identity, "an identity");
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
