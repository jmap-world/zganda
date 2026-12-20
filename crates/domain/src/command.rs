// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the user asks to change, and the operations on a service that carry it out.
//!
//! A command states the user's intent in the user's terms: set keywords, move, delete. `expand`
//! turns it into operations, each of which one service performs. The expansion is pure: what it
//! needs to know about the account comes in as plain data from the caller that holds the store.

mod action;
mod expand;
mod operation;

pub use action::{Action, Delete, Move, SetKeywords};
pub use expand::{AccountFacts, expand};
pub use operation::{MailStoreOperation, Operation};

use crate::entity::Account;
use crate::id::Id;

/// The most messages one command names.
///
/// "Select all" in a mailbox of a million messages still fits. The bound does not size what is
/// sent to a server: the backend splits a command into batches of the size the server accepts.
pub const MAX_MESSAGES_PER_COMMAND: usize = 1_048_576;

/// One thing the user asks to change in one account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    account: Id<Account>,
    action: Action,
}

/// Why the parts of a command do not make one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum CommandError {
    /// A keyword is both added and removed.
    #[error("a keyword is both added and removed")]
    KeywordInBoth,
    /// No keyword is added and none is removed.
    #[error("no keyword is added and none is removed")]
    NothingToChange,
    /// More keywords are added, or more are removed, than a message can hold.
    #[error("more keywords are added or removed than a message can hold")]
    TooManyKeywords,
    /// The messages are moved to the mailbox they are moved from.
    #[error("messages are moved to the mailbox they are moved from")]
    SameMailbox,
    /// The command names more messages than [`MAX_MESSAGES_PER_COMMAND`].
    #[error("the command names more than {MAX_MESSAGES_PER_COMMAND} messages")]
    TooManyMessages,
}

impl Command {
    /// The command that does `action` in `account`.
    #[must_use]
    pub const fn new(account: Id<Account>, action: Action) -> Self {
        Self { account, action }
    }

    /// The account the command changes.
    #[must_use]
    pub const fn account(&self) -> Id<Account> {
        self.account
    }

    /// What the command does.
    #[must_use]
    pub const fn action(&self) -> &Action {
        &self.action
    }
}

#[cfg(test)]
mod tests {
    use nonempty_collections::NEBTreeSet;

    use super::*;

    #[test]
    fn a_command_gives_back_its_account_and_action() {
        let account = Id::from_raw(1).expect("a test identifier is not zero");
        let message = Id::from_raw(2).expect("a test identifier is not zero");
        let action =
            Action::Delete(Delete::new(NEBTreeSet::new(message)).expect("one message is a delete"));
        let command = Command::new(account, action.clone());
        assert_eq!(command.account(), account, "the account given");
        assert_eq!(command.action(), &action, "the action given");
    }
}
