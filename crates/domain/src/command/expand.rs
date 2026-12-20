// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! How a command becomes the operations that carry it out.

use std::collections::BTreeSet;

use nonempty_collections::{NEBTreeSet, NEVec};

use super::{Action, Command, MailStoreOperation, Operation};
use crate::entity::{Mailbox, Message};
use crate::id::Id;

/// What `expand` needs to know about an account, read by the caller from the store at the time
/// the command is given.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccountFacts {
    /// The account's trash mailbox, if it has one.
    pub trash: Option<Id<Mailbox>>,
    /// Of the messages the command names, those that are in the trash and in no other mailbox.
    pub only_in_trash: BTreeSet<Id<Message>>,
}

/// The operations that carry out `command` in an account described by `facts`, in the order
/// they are to be performed.
///
/// Setting keywords and moving each give one operation. Deleting moves a message to the trash
/// when the account has one and the message is not already only there; a message only in the
/// trash, or every message when there is no trash, is destroyed. Each message of the command is
/// in exactly one operation.
#[must_use]
pub fn expand(command: &Command, facts: &AccountFacts) -> NEVec<Operation> {
    match command.action() {
        Action::SetKeywords(set) => {
            NEVec::new(Operation::MailStore(MailStoreOperation::SetKeywords {
                messages: set.messages().clone(),
                add: set.add().clone(),
                remove: set.remove().clone(),
            }))
        }
        Action::Move(moved) => {
            NEVec::new(Operation::MailStore(MailStoreOperation::ReplaceMailbox {
                messages: moved.messages().clone(),
                from: moved.from(),
                to: moved.to(),
            }))
        }
        Action::Delete(delete) => expand_delete(delete.messages(), facts),
    }
}

/// The operations that delete `messages`: those filed in the trash alone first, then those
/// destroyed.
fn expand_delete(messages: &NEBTreeSet<Id<Message>>, facts: &AccountFacts) -> NEVec<Operation> {
    let Some(trash) = facts.trash else {
        return NEVec::new(Operation::MailStore(MailStoreOperation::Destroy {
            messages: messages.clone(),
        }));
    };
    let (destroyed, filed): (BTreeSet<_>, BTreeSet<_>) = messages
        .iter()
        .copied()
        .partition(|id| facts.only_in_trash.contains(id));
    let file_alone = NEBTreeSet::try_from_set(filed).map(|set| {
        Operation::MailStore(MailStoreOperation::FileAlone {
            messages: set,
            mailbox: trash,
        })
    });
    let destroy = NEBTreeSet::try_from_set(destroyed)
        .map(|set| Operation::MailStore(MailStoreOperation::Destroy { messages: set }));
    NEVec::try_from_vec(file_alone.into_iter().chain(destroy).collect())
        .expect("each of a non-empty set of messages is either filed or destroyed")
}

#[cfg(test)]
mod tests {
    use crate::command::{Delete, Move, SetKeywords};
    use crate::entity::Account;
    use crate::keyword::{Keyword, KnownKeyword};

    use super::*;

    fn message(raw: u64) -> Id<Message> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    fn mailbox(raw: u64) -> Id<Mailbox> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    fn messages(raws: &[u64]) -> NEBTreeSet<Id<Message>> {
        NEBTreeSet::try_from_set(raws.iter().copied().map(message).collect())
            .expect("a test set of messages is not empty")
    }

    fn command(action: Action) -> Command {
        let account: Id<Account> = Id::from_raw(100).expect("a test identifier is not zero");
        Command::new(account, action)
    }

    fn delete(raws: &[u64]) -> Command {
        command(Action::Delete(
            Delete::new(messages(raws)).expect("a few messages are a delete"),
        ))
    }

    fn facts(trash: Option<u64>, only_in_trash: &[u64]) -> AccountFacts {
        AccountFacts {
            trash: trash.map(mailbox),
            only_in_trash: only_in_trash.iter().copied().map(message).collect(),
        }
    }

    fn file_alone(raws: &[u64], trash: u64) -> Operation {
        Operation::MailStore(MailStoreOperation::FileAlone {
            messages: messages(raws),
            mailbox: mailbox(trash),
        })
    }

    fn destroy(raws: &[u64]) -> Operation {
        Operation::MailStore(MailStoreOperation::Destroy {
            messages: messages(raws),
        })
    }

    #[test]
    fn set_keywords_expands_to_one_operation() {
        let add = BTreeSet::from([Keyword::Known(KnownKeyword::Seen)]);
        let set = SetKeywords::new(messages(&[1, 2]), add.clone(), BTreeSet::new())
            .expect("one keyword added");
        assert_eq!(
            expand(&command(Action::SetKeywords(set)), &facts(Some(9), &[])),
            NEVec::new(Operation::MailStore(MailStoreOperation::SetKeywords {
                messages: messages(&[1, 2]),
                add,
                remove: BTreeSet::new(),
            })),
            "one operation sets the keywords on every message",
        );
    }

    #[test]
    fn move_expands_to_replacing_one_mailbox() {
        let moved = Move::new(messages(&[1]), mailbox(2), mailbox(3)).expect("two mailboxes");
        assert_eq!(
            expand(&command(Action::Move(moved)), &facts(Some(9), &[])),
            NEVec::new(Operation::MailStore(MailStoreOperation::ReplaceMailbox {
                messages: messages(&[1]),
                from: mailbox(2),
                to: mailbox(3),
            })),
            "one operation replaces the mailbox left with the mailbox entered",
        );
    }

    #[test]
    fn delete_files_messages_elsewhere_in_the_trash_alone() {
        assert_eq!(
            expand(&delete(&[1, 2]), &facts(Some(9), &[])),
            NEVec::new(file_alone(&[1, 2], 9)),
            "messages outside the trash are filed in the trash alone",
        );
    }

    #[test]
    fn delete_destroys_messages_only_in_the_trash() {
        assert_eq!(
            expand(&delete(&[1, 2]), &facts(Some(9), &[1, 2])),
            NEVec::new(destroy(&[1, 2])),
            "messages only in the trash are destroyed",
        );
    }

    #[test]
    fn delete_with_both_kinds_gives_both_operations() {
        let mut expected = NEVec::new(file_alone(&[2, 4], 9));
        expected.push(destroy(&[1, 3]));
        assert_eq!(
            expand(&delete(&[1, 2, 3, 4]), &facts(Some(9), &[1, 3])),
            expected,
            "the messages elsewhere are filed in the trash, then those only in it are destroyed",
        );
    }

    #[test]
    fn delete_without_a_trash_destroys_everything() {
        assert_eq!(
            expand(&delete(&[1, 2]), &facts(None, &[1])),
            NEVec::new(destroy(&[1, 2])),
            "with no trash every message is destroyed",
        );
    }
}
