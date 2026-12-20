// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A message.

use core::fmt;
use std::collections::BTreeSet;

use nonempty_collections::NEBTreeSet;

use crate::entity::{Account, Envelope, Mailbox, Thread};
use crate::id::Id;
use crate::keyword::Keyword;
use crate::number::MessageSize;
use crate::problems::Problems;
use crate::text::Preview;
use crate::time::ReceivedAt;

/// The most keywords a message holds.
///
/// A message with more keywords than this is refused, which bounds its size. A person or a
/// filter sets a few keywords on a message, so the bound leaves wide room above that.
pub const MAX_KEYWORDS: usize = 1_024;

/// The most mailboxes one message is in.
///
/// A message in more mailboxes than this is refused, which bounds its size. A message is filed
/// in a few mailboxes, as labels are, so the bound leaves wide room above that.
pub const MAX_MAILBOXES_PER_MESSAGE: usize = 1_024;

/// The mailboxes a message is in, of which there is at least one (RFC 8621 §4.1.1,
/// `mailboxIds`). The set is ordered, so that iterating it gives the same order on every run.
pub type MessageMailboxes = NEBTreeSet<Id<Mailbox>>;

/// Whether a message has attachments (RFC 8621 §4.1.4, `hasAttachment`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Attachments {
    /// The message has at least one attachment.
    Present,
    /// The message has no attachment.
    Absent,
}

/// A message of an account: where it is filed, its keywords, and what the message list shows of
/// it.
#[derive(Clone, PartialEq, Eq)]
pub struct Message {
    id: Id<Self>,
    account: Id<Account>,
    thread: Id<Thread>,
    mailboxes: MessageMailboxes,
    keywords: BTreeSet<Keyword>,
    size: MessageSize,
    received_at: ReceivedAt,
    attachments: Attachments,
    preview: Preview,
    envelope: Envelope,
}

/// The parts a [`Message`] is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageParts {
    /// The message's identifier.
    pub id: Id<Message>,
    /// The account the message belongs to.
    pub account: Id<Account>,
    /// The thread the message belongs to.
    pub thread: Id<Thread>,
    /// The mailboxes the message is in.
    pub mailboxes: MessageMailboxes,
    /// The message's keywords.
    pub keywords: BTreeSet<Keyword>,
    /// The message's size.
    pub size: MessageSize,
    /// When the server received the message.
    pub received_at: ReceivedAt,
    /// Whether the message has attachments.
    pub attachments: Attachments,
    /// The server's preview of the message's body.
    pub preview: Preview,
    /// What the message list and threading need from the message's header.
    pub envelope: Envelope,
}

/// Why parts are not a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum MessageError {
    /// The message is in more mailboxes than a message holds.
    #[error("the message is in more mailboxes than a message holds")]
    TooManyMailboxes,
    /// The message has more keywords than a message holds.
    #[error("the message has more keywords than a message holds")]
    TooManyKeywords,
}

impl Message {
    /// The message made of `parts`.
    ///
    /// # Errors
    ///
    /// [`MessageError::TooManyMailboxes`] when the message is in more than
    /// [`MAX_MAILBOXES_PER_MESSAGE`] mailboxes, and [`MessageError::TooManyKeywords`] when it has
    /// more than [`MAX_KEYWORDS`] keywords; both when both hold.
    pub fn new(parts: MessageParts) -> Result<Self, Problems<MessageError>> {
        let MessageParts {
            id,
            account,
            thread,
            mailboxes,
            keywords,
            size,
            received_at,
            attachments,
            preview,
            envelope,
        } = parts;
        let mut errors = Vec::new();
        if mailboxes.len().get() > MAX_MAILBOXES_PER_MESSAGE {
            errors.push(MessageError::TooManyMailboxes);
        }
        if keywords.len() > MAX_KEYWORDS {
            errors.push(MessageError::TooManyKeywords);
        }
        if let Some(problems) = Problems::from_vec(errors) {
            return Err(problems);
        }
        Ok(Self {
            id,
            account,
            thread,
            mailboxes,
            keywords,
            size,
            received_at,
            attachments,
            preview,
            envelope,
        })
    }

    /// The message's identifier.
    #[must_use]
    pub const fn id(&self) -> Id<Self> {
        self.id
    }

    /// The account the message belongs to.
    #[must_use]
    pub const fn account(&self) -> Id<Account> {
        self.account
    }

    /// The thread the message belongs to.
    #[must_use]
    pub const fn thread(&self) -> Id<Thread> {
        self.thread
    }

    /// The mailboxes the message is in: at least one, and at most [`MAX_MAILBOXES_PER_MESSAGE`].
    #[must_use]
    pub const fn mailboxes(&self) -> &MessageMailboxes {
        &self.mailboxes
    }

    /// The message's keywords: at most [`MAX_KEYWORDS`].
    #[must_use]
    pub const fn keywords(&self) -> &BTreeSet<Keyword> {
        &self.keywords
    }

    /// The message's size.
    #[must_use]
    pub const fn size(&self) -> MessageSize {
        self.size
    }

    /// When the server received the message.
    #[must_use]
    pub const fn received_at(&self) -> ReceivedAt {
        self.received_at
    }

    /// Whether the message has attachments.
    #[must_use]
    pub const fn attachments(&self) -> Attachments {
        self.attachments
    }

    /// The server's preview of the message's body.
    #[must_use]
    pub const fn preview(&self) -> &Preview {
        &self.preview
    }

    /// What the message list and threading need from the message's header.
    #[must_use]
    pub const fn envelope(&self) -> &Envelope {
        &self.envelope
    }
}

impl fmt::Debug for Message {
    /// Writes the type and the identifier only, since the subject, the preview and the
    /// correspondents are private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Message")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::{EnvelopeParts, Header};

    fn id<K>(raw: u64) -> Id<K> {
        Id::from_raw(raw).unwrap()
    }

    fn parts(mailbox_count: usize, keyword_count: usize) -> MessageParts {
        let mut set = MessageMailboxes::new(id(1));
        for raw in 2..=mailbox_count {
            let _: bool = set.insert(id(u64::try_from(raw).unwrap()));
        }
        let keywords = (0..keyword_count)
            .map(|number| Keyword::typed(&format!("k{number}")).unwrap())
            .collect();
        MessageParts {
            id: id(1),
            account: id(1),
            thread: id(1),
            mailboxes: set,
            keywords,
            size: MessageSize::new(0),
            received_at: "2026-01-01T00:00:00Z".parse().unwrap(),
            attachments: Attachments::Present,
            preview: Preview::typed("").unwrap(),
            envelope: Envelope::new(EnvelopeParts {
                from: Header::Absent,
                sender: Header::Absent,
                reply_to: Header::Absent,
                to: Header::Absent,
                cc: Header::Absent,
                bcc: Header::Absent,
                subject: Header::Absent,
                sent_at: Header::Absent,
                message_id: Header::Absent,
                in_reply_to: Header::Absent,
                references: Header::Absent,
            }),
        }
    }

    #[test]
    fn a_message_with_too_many_keywords_and_mailboxes_reports_both() {
        let errors: Vec<MessageError> = Message::new(parts(1_025, 1_025))
            .unwrap_err()
            .iter()
            .copied()
            .collect();
        assert_eq!(
            errors,
            [
                MessageError::TooManyMailboxes,
                MessageError::TooManyKeywords
            ],
            "both failures are reported together",
        );
        assert_eq!(
            Message::new(parts(1, 1_025)),
            Err(Problems::from(MessageError::TooManyKeywords)),
            "too many keywords alone",
        );
        assert_eq!(
            Message::new(parts(1_025, 0)),
            Err(Problems::from(MessageError::TooManyMailboxes)),
            "too many mailboxes alone",
        );
    }

    #[test]
    fn keywords_and_mailboxes_at_1024_are_kept() {
        assert_eq!(MAX_KEYWORDS, 1_024, "the bound of a message's keywords");
        assert_eq!(
            MAX_MAILBOXES_PER_MESSAGE, 1_024,
            "the bound of a message's mailboxes"
        );
        let message = Message::new(parts(1_024, 1_024)).unwrap();
        assert_eq!(
            message.mailboxes().len().get(),
            1_024,
            "1,024 mailboxes are kept"
        );
        assert_eq!(message.keywords().len(), 1_024, "1,024 keywords are kept");
    }
}
