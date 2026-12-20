// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The operations one service performs.

use std::collections::BTreeSet;

use nonempty_collections::NEBTreeSet;

use crate::entity::{Mailbox, Message};
use crate::id::Id;
use crate::keyword::Keyword;
use crate::service::Service;

/// One operation, grouped by the service that performs it. The set is closed, so that an
/// operation for another service stops the build wherever operations are routed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    /// An operation on the store of mailboxes and messages.
    MailStore(MailStoreOperation),
}

impl Operation {
    /// The service that performs this operation.
    #[must_use]
    pub const fn service(&self) -> Service {
        match self {
            Self::MailStore(_) => Service::MailStore,
        }
    }
}

/// An operation on the store of mailboxes and messages, over one or more messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailStoreOperation {
    /// Add and remove keywords.
    SetKeywords {
        /// The messages changed.
        messages: NEBTreeSet<Id<Message>>,
        /// The keywords added.
        add: BTreeSet<Keyword>,
        /// The keywords removed, none of which is added.
        remove: BTreeSet<Keyword>,
    },
    /// Take the messages out of one mailbox and put them in another, keeping every other mailbox
    /// they are in.
    ReplaceMailbox {
        /// The messages moved.
        messages: NEBTreeSet<Id<Message>>,
        /// The mailbox the messages leave.
        from: Id<Mailbox>,
        /// The mailbox the messages enter.
        to: Id<Mailbox>,
    },
    /// Put the messages in one mailbox and take them out of every other.
    FileAlone {
        /// The messages filed.
        messages: NEBTreeSet<Id<Message>>,
        /// The one mailbox the messages are in afterwards.
        mailbox: Id<Mailbox>,
    },
    /// Remove the messages from the store for good.
    Destroy {
        /// The messages destroyed.
        messages: NEBTreeSet<Id<Message>>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn messages() -> NEBTreeSet<Id<Message>> {
        NEBTreeSet::new(Id::from_raw(1).expect("a test identifier is not zero"))
    }

    fn mailbox(raw: u64) -> Id<Mailbox> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    #[test]
    fn every_operation_names_the_mail_store() {
        let operations = [
            MailStoreOperation::SetKeywords {
                messages: messages(),
                add: BTreeSet::new(),
                remove: BTreeSet::new(),
            },
            MailStoreOperation::ReplaceMailbox {
                messages: messages(),
                from: mailbox(2),
                to: mailbox(3),
            },
            MailStoreOperation::FileAlone {
                messages: messages(),
                mailbox: mailbox(2),
            },
            MailStoreOperation::Destroy {
                messages: messages(),
            },
        ];
        for operation in operations {
            assert_eq!(
                Operation::MailStore(operation).service(),
                Service::MailStore,
                "an operation on the mail store is performed by the mail store",
            );
        }
    }
}
