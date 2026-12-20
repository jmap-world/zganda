// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The filters and sort orders of the lists a view can show.

use crate::entity::{Account, Mailbox};
use crate::id::Id;
use crate::keyword::Keyword;

/// The mailboxes of one account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailboxFilter {
    account: Id<Account>,
}

impl MailboxFilter {
    /// The filter for the mailboxes of `account`.
    #[must_use]
    pub const fn new(account: Id<Account>) -> Self {
        Self { account }
    }

    /// The account whose mailboxes are listed.
    #[must_use]
    pub const fn account(&self) -> Id<Account> {
        self.account
    }
}

/// The order of a list of mailboxes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailboxSort {
    /// The order the server gives, then by name. The order of names is a collation the store
    /// applies.
    ServerOrderThenName,
}

/// A test on one keyword of a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeywordCondition {
    /// The message carries the keyword.
    Has(Keyword),
    /// The message does not carry the keyword.
    Lacks(Keyword),
}

/// The messages of one mailbox, optionally only those passing a keyword test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageFilter {
    mailbox: Id<Mailbox>,
    keyword: Option<KeywordCondition>,
}

impl MessageFilter {
    /// The filter for the messages of `mailbox` that pass `keyword`, or all of them when it is
    /// `None`.
    #[must_use]
    pub const fn new(mailbox: Id<Mailbox>, keyword: Option<KeywordCondition>) -> Self {
        Self { mailbox, keyword }
    }

    /// The mailbox whose messages are listed.
    #[must_use]
    pub const fn mailbox(&self) -> Id<Mailbox> {
        self.mailbox
    }

    /// The keyword test, if any.
    #[must_use]
    pub const fn keyword(&self) -> Option<&KeywordCondition> {
        self.keyword.as_ref()
    }
}

/// The field a list of messages is ordered by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageSortKey {
    /// The time the server received the message.
    ReceivedAt,
}

/// Which way an order runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// From the least to the greatest.
    Ascending,
    /// From the greatest to the least.
    Descending,
}

/// The order of a list of messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageSort {
    by: MessageSortKey,
    direction: Direction,
}

impl MessageSort {
    /// The order by `by` running `direction`.
    #[must_use]
    pub const fn new(by: MessageSortKey, direction: Direction) -> Self {
        Self { by, direction }
    }

    /// The field ordered by.
    #[must_use]
    pub const fn by(&self) -> MessageSortKey {
        self.by
    }

    /// The way the order runs.
    #[must_use]
    pub const fn direction(&self) -> Direction {
        self.direction
    }
}
