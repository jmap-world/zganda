// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The record of a message: plain values stating what its bytes were made from, so that a test
//! can compare what a parser read with what was written.

/// What one message was made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The message's index in its corpus.
    pub index: u64,
    pub from: Address,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    /// The subject, decoded.
    pub subject: String,
    /// The `Date`, in Unix seconds; every `Date` is written in UTC, as `+0000`.
    pub date: i64,
    /// The `Message-ID`, without its angle brackets, as RFC 8621 gives it.
    pub message_id: String,
    /// The `In-Reply-To`, without its angle brackets.
    pub in_reply_to: Option<String>,
    /// The `References`, oldest first, each without its angle brackets: every message above a
    /// reply up to the one that started its thread, at most twelve.
    pub references: Vec<String>,
    pub mailbox: Mailbox,
    /// The keywords, in the order `Keyword` declares them.
    pub keywords: Vec<Keyword>,
    /// The length of the message's bytes, in octets.
    pub size: u64,
    pub body: Part,
}

/// A mailbox: a display name and an address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    /// The display name, decoded.
    pub name: String,
    pub email: String,
}

/// A node of the MIME tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Multipart {
        subtype: Multipart,
        parts: Vec<Self>,
    },
    Leaf(Leaf),
}

/// The subtype of a `multipart` part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Multipart {
    Alternative,
    Mixed,
}

/// A part that holds content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leaf {
    /// The media type, such as `text/plain`, without parameters.
    pub content_type: String,
    /// The `charset` parameter of a text part: `utf-8` or `us-ascii`.
    pub charset: Option<String>,
    pub encoding: Encoding,
    /// The file name of an attachment, decoded.
    pub file_name: Option<String>,
    /// The length of the content once its transfer encoding is undone, in octets.
    pub decoded_length: u64,
}

/// A `Content-Transfer-Encoding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    SevenBit,
    QuotedPrintable,
    Base64,
}

/// Every encoding, in the order `Mix::encoding_weights` gives their weights.
pub const ENCODINGS: [Encoding; 3] = [
    Encoding::SevenBit,
    Encoding::QuotedPrintable,
    Encoding::Base64,
];

impl Encoding {
    /// The value of `Content-Transfer-Encoding`, in lower case.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SevenBit => "7bit",
            Self::QuotedPrintable => "quoted-printable",
            Self::Base64 => "base64",
        }
    }
}

/// The mailbox a message is filed in, by its role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mailbox {
    Inbox,
    Archive,
    Sent,
    Drafts,
    Junk,
    Trash,
}

/// Every mailbox, in the order `Mix::mailbox_weights` gives their weights.
pub const MAILBOXES: [Mailbox; 6] = [
    Mailbox::Inbox,
    Mailbox::Archive,
    Mailbox::Sent,
    Mailbox::Drafts,
    Mailbox::Junk,
    Mailbox::Trash,
];

impl Mailbox {
    /// The role's name, as RFC 8621 and the IMAP special-use registry write it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Archive => "archive",
            Self::Sent => "sent",
            Self::Drafts => "drafts",
            Self::Junk => "junk",
            Self::Trash => "trash",
        }
    }
}

/// A keyword set on a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    Seen,
    Flagged,
    Answered,
    Draft,
    Forwarded,
    Junk,
}

/// Every keyword, in the order `Mix::keyword_per_mille` gives their chances.
pub const KEYWORDS: [Keyword; 6] = [
    Keyword::Seen,
    Keyword::Flagged,
    Keyword::Answered,
    Keyword::Draft,
    Keyword::Forwarded,
    Keyword::Junk,
];

impl Keyword {
    /// The keyword as RFC 8621 writes it, the IMAP name of RFC 5788's registry in lower case.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Seen => "$seen",
            Self::Flagged => "$flagged",
            Self::Answered => "$answered",
            Self::Draft => "$draft",
            Self::Forwarded => "$forwarded",
            Self::Junk => "$junk",
        }
    }
}
