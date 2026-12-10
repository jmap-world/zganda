// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The actions a user can take on messages.

use std::collections::BTreeSet;

use nonempty_collections::NEBTreeSet;

use super::CommandError;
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
/// [`MAX_KEYWORDS`]: a message cannot hold more, so a larger set could never be applied.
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
    /// [`CommandError::KeywordInBoth`] when a keyword is in both sets, and
    /// [`CommandError::NothingToChange`] when both are empty, and
    /// [`CommandError::TooManyKeywords`] when either holds more than [`MAX_KEYWORDS`].
    pub fn new(
        messages: NEBTreeSet<Id<Message>>,
        add: BTreeSet<Keyword>,
        remove: BTreeSet<Keyword>,
    ) -> Result<Self, Problems<CommandError>> {
        let mut errors = Vec::new();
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

/// Messages moved from one mailbox to another, which is a different mailbox.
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
    /// [`CommandError::SameMailbox`] when `from` and `to` are the same mailbox.
    pub fn new(
        messages: NEBTreeSet<Id<Message>>,
        from: Id<Mailbox>,
        to: Id<Mailbox>,
    ) -> Result<Self, Problems<CommandError>> {
        if from == to {
            return Err(Problems::from(CommandError::SameMailbox));
        }
        Ok(Self { messages, from, to })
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

/// Messages deleted. Whether they go to the trash or are destroyed depends on the account and on
/// where each message is, which `expand` decides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delete {
    messages: NEBTreeSet<Id<Message>>,
}

impl Delete {
    /// `messages` deleted.
    #[must_use]
    pub const fn new(messages: NEBTreeSet<Id<Message>>) -> Self {
        Self { messages }
    }

    /// The messages deleted.
    #[must_use]
    pub const fn messages(&self) -> &NEBTreeSet<Id<Message>> {
        &self.messages
    }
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
    fn a_move_gives_back_its_mailboxes() {
        let moved = Move::new(messages(), mailbox(2), mailbox(3)).expect("two mailboxes");
        assert_eq!(moved.messages(), &messages(), "the messages given");
        assert_eq!(moved.from(), mailbox(2), "the mailbox left");
        assert_eq!(moved.to(), mailbox(3), "the mailbox entered");
    }
}
