// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The actions a user can take on messages.

use core::num::NonZeroUsize;
use std::collections::BTreeSet;

use nonempty_collections::NEBTreeSet;

use super::{CommandError, MAX_MESSAGES_PER_COMMAND};
use crate::entity::{MAX_KEYWORDS, Mailbox, Message};
use crate::id::Id;
use crate::keyword::Keyword;
use crate::problems::Problems;

/// What a command does. The set is closed, so that a new action stops the build wherever a
/// decision depends on it, `expand` first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Add and remove keywords on messages.
    SetKeywords(SetKeywords),
    /// Move messages from one mailbox to another.
    Move(Move),
    /// Delete messages.
    Delete(Delete),
}

/// Keywords added to and removed from messages.
///
/// The two sets share no keyword, at least one of them is not empty, and neither holds more than
/// [`MAX_KEYWORDS`]: a message cannot hold more, so a larger set could never be applied. At most
/// [`MAX_MESSAGES_PER_COMMAND`] messages are named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetKeywords {
    messages: NEBTreeSet<Id<Message>>,
    add: BTreeSet<Keyword>,
    remove: BTreeSet<Keyword>,
}

impl SetKeywords {
    /// The keywords `add` added to and `remove` removed from `messages`.
    ///
    /// # Errors
    ///
    /// [`CommandError::KeywordInBoth`] when a keyword is in both sets,
    /// [`CommandError::NothingToChange`] when both are empty,
    /// [`CommandError::TooManyKeywords`] when either holds more than [`MAX_KEYWORDS`], and
    /// [`CommandError::TooManyMessages`] when `messages` holds more than
    /// [`MAX_MESSAGES_PER_COMMAND`]. Every error found is returned.
    pub fn new(
        messages: NEBTreeSet<Id<Message>>,
        add: BTreeSet<Keyword>,
        remove: BTreeSet<Keyword>,
    ) -> Result<Self, Problems<CommandError>> {
        let mut errors = Vec::new();
        if names_too_many(messages.len()) {
            errors.push(CommandError::TooManyMessages);
        }
        if !add.is_disjoint(&remove) {
            errors.push(CommandError::KeywordInBoth);
        }
        if add.is_empty() && remove.is_empty() {
            errors.push(CommandError::NothingToChange);
        }
        if add.len() > MAX_KEYWORDS || remove.len() > MAX_KEYWORDS {
            errors.push(CommandError::TooManyKeywords);
        }
        Problems::from_vec(errors).map_or(
            Ok(Self {
                messages,
                add,
                remove,
            }),
            Err,
        )
    }

    /// The messages changed.
    #[must_use]
    pub const fn messages(&self) -> &NEBTreeSet<Id<Message>> {
        &self.messages
    }

    /// The keywords added.
    #[must_use]
    pub const fn add(&self) -> &BTreeSet<Keyword> {
        &self.add
    }

    /// The keywords removed.
    #[must_use]
    pub const fn remove(&self) -> &BTreeSet<Keyword> {
        &self.remove
    }
}

/// Messages moved from one mailbox to another, which is a different mailbox. At most
/// [`MAX_MESSAGES_PER_COMMAND`] messages are named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    messages: NEBTreeSet<Id<Message>>,
    from: Id<Mailbox>,
    to: Id<Mailbox>,
}

impl Move {
    /// `messages` moved from the mailbox `from` to the mailbox `to`.
    ///
    /// # Errors
    ///
    /// [`CommandError::SameMailbox`] when `from` and `to` are the same mailbox, and
    /// [`CommandError::TooManyMessages`] when `messages` holds more than
    /// [`MAX_MESSAGES_PER_COMMAND`]. Every error found is returned.
    pub fn new(
        messages: NEBTreeSet<Id<Message>>,
        from: Id<Mailbox>,
        to: Id<Mailbox>,
    ) -> Result<Self, Problems<CommandError>> {
        let mut errors = Vec::new();
        if names_too_many(messages.len()) {
            errors.push(CommandError::TooManyMessages);
        }
        if from == to {
            errors.push(CommandError::SameMailbox);
        }
        Problems::from_vec(errors).map_or(Ok(Self { messages, from, to }), Err)
    }

    /// The messages moved.
    #[must_use]
    pub const fn messages(&self) -> &NEBTreeSet<Id<Message>> {
        &self.messages
    }

    /// The mailbox the messages leave.
    #[must_use]
    pub const fn from(&self) -> Id<Mailbox> {
        self.from
    }

    /// The mailbox the messages enter.
    #[must_use]
    pub const fn to(&self) -> Id<Mailbox> {
        self.to
    }
}

/// Messages deleted, at most [`MAX_MESSAGES_PER_COMMAND`] of them. Whether they go to the trash or
/// are destroyed depends on the account and on where each message is, which `expand` decides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delete {
    messages: NEBTreeSet<Id<Message>>,
}

impl Delete {
    /// `messages` deleted.
    ///
    /// # Errors
    ///
    /// [`CommandError::TooManyMessages`] when `messages` holds more than
    /// [`MAX_MESSAGES_PER_COMMAND`].
    pub fn new(messages: NEBTreeSet<Id<Message>>) -> Result<Self, Problems<CommandError>> {
        if names_too_many(messages.len()) {
            return Err(Problems::from(CommandError::TooManyMessages));
        }
        Ok(Self { messages })
    }

    /// The messages deleted.
    #[must_use]
    pub const fn messages(&self) -> &NEBTreeSet<Id<Message>> {
        &self.messages
    }
}

/// Whether a command that names `count` messages names more than [`MAX_MESSAGES_PER_COMMAND`].
/// A rule of its own, so that it is tested at the bound without building a million identifiers.
const fn names_too_many(count: NonZeroUsize) -> bool {
    count.get() > MAX_MESSAGES_PER_COMMAND
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keyword::KnownKeyword;

    fn messages() -> NEBTreeSet<Id<Message>> {
        NEBTreeSet::new(Id::from_raw(1).expect("a test identifier is not zero"))
    }

    fn mailbox(raw: u64) -> Id<Mailbox> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    #[test]
    fn a_keyword_added_and_removed_is_refused() {
        let seen = BTreeSet::from([Keyword::Known(KnownKeyword::Seen)]);
        assert_eq!(
            SetKeywords::new(messages(), seen.clone(), seen),
            Err(Problems::from(CommandError::KeywordInBoth)),
            "a keyword in both sets",
        );
    }

    #[test]
    fn setting_no_keywords_is_refused() {
        assert_eq!(
            SetKeywords::new(messages(), BTreeSet::new(), BTreeSet::new()),
            Err(Problems::from(CommandError::NothingToChange)),
            "two empty sets change nothing",
        );
    }

    #[test]
    fn removing_keywords_without_adding_any_is_accepted() {
        let remove = BTreeSet::from([Keyword::Known(KnownKeyword::Seen)]);
        let set = SetKeywords::new(messages(), BTreeSet::new(), remove.clone())
            .expect("a keyword removed and none added changes something");
        assert!(set.add().is_empty(), "nothing is added");
        assert_eq!(set.remove(), &remove, "the keyword removed");
    }

    fn keywords(count: usize) -> BTreeSet<Keyword> {
        (0..count)
            .map(|number| {
                Keyword::typed(&format!("k{number}")).expect("a letter and digits are a keyword")
            })
            .collect()
    }

    #[test]
    fn a_command_sets_at_most_as_many_keywords_as_a_message_holds() {
        assert!(
            SetKeywords::new(messages(), keywords(MAX_KEYWORDS), BTreeSet::new()).is_ok(),
            "the most keywords added",
        );
        assert!(
            SetKeywords::new(messages(), BTreeSet::new(), keywords(MAX_KEYWORDS)).is_ok(),
            "the most keywords removed",
        );
        assert_eq!(
            SetKeywords::new(messages(), keywords(MAX_KEYWORDS + 1), BTreeSet::new()),
            Err(Problems::from(CommandError::TooManyKeywords)),
            "one more keyword added than a message holds",
        );
        assert_eq!(
            SetKeywords::new(messages(), BTreeSet::new(), keywords(MAX_KEYWORDS + 1)),
            Err(Problems::from(CommandError::TooManyKeywords)),
            "one more keyword removed than a message holds",
        );
    }

    #[test]
    fn keywords_added_and_others_removed_are_kept() {
        let add = BTreeSet::from([Keyword::Known(KnownKeyword::Seen)]);
        let remove = BTreeSet::from([Keyword::Known(KnownKeyword::Flagged)]);
        let set = SetKeywords::new(messages(), add.clone(), remove.clone())
            .expect("disjoint sets that are not both empty");
        assert_eq!(set.messages(), &messages(), "the messages given");
        assert_eq!(set.add(), &add, "the keywords added");
        assert_eq!(set.remove(), &remove, "the keywords removed");
    }

    #[test]
    fn a_move_to_the_same_mailbox_is_refused() {
        assert_eq!(
            Move::new(messages(), mailbox(2), mailbox(2)),
            Err(Problems::from(CommandError::SameMailbox)),
            "a move that goes nowhere",
        );
    }

    #[test]
    fn a_command_names_at_most_the_bound_of_messages() {
        let count = |raw| NonZeroUsize::new(raw).expect("a test count is not zero");
        assert!(!names_too_many(count(1)), "one message");
        assert!(
            !names_too_many(count(MAX_MESSAGES_PER_COMMAND)),
            "the most messages a command names",
        );
        assert!(
            names_too_many(count(MAX_MESSAGES_PER_COMMAND + 1)),
            "one message more than a command names",
        );
    }

    #[test]
    fn a_move_to_the_same_mailbox_and_too_many_messages_gives_both_errors() {
        let many = NEBTreeSet::try_from_set(
            (1..=u64::try_from(MAX_MESSAGES_PER_COMMAND + 1).expect("the bound fits in u64"))
                .map(|raw| Id::from_raw(raw).expect("a test identifier is not zero"))
                .collect(),
        )
        .expect("a test set of messages is not empty");
        let errors = Move::new(many.clone(), mailbox(2), mailbox(2))
            .expect_err("too many messages moved to the mailbox they leave");
        assert_eq!(
            errors.iter().copied().collect::<Vec<_>>(),
            [CommandError::TooManyMessages, CommandError::SameMailbox],
            "both errors, in order",
        );
        assert_eq!(
            Delete::new(many.clone()),
            Err(Problems::from(CommandError::TooManyMessages)),
            "one message more than a command names is not deleted",
        );
        let seen = BTreeSet::from([Keyword::Known(KnownKeyword::Seen)]);
        assert_eq!(
            SetKeywords::new(many, seen, BTreeSet::new()),
            Err(Problems::from(CommandError::TooManyMessages)),
            "one message more than a command names is not changed",
        );
    }

    #[test]
    fn a_delete_gives_back_its_messages() {
        let delete = Delete::new(messages()).expect("one message is a delete");
        assert_eq!(delete.messages(), &messages(), "the messages given");
    }

    #[test]
    fn a_move_gives_back_its_mailboxes() {
        let moved = Move::new(messages(), mailbox(2), mailbox(3)).expect("two mailboxes");
        assert_eq!(moved.messages(), &messages(), "the messages given");
        assert_eq!(moved.from(), mailbox(2), "the mailbox left");
        assert_eq!(moved.to(), mailbox(3), "the mailbox entered");
    }
}
