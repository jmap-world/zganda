// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a view shows, as a value: a list of rows, one record, or a figure computed over records.
//!
//! A definition holds identifiers and keywords, so it can be compared, kept as the key of an open
//! view and handed to a store, which alone knows how to answer it. Its derived `Debug` is safe to
//! log: a keyword outside the registry is private content, and `Keyword`'s `Debug` prints it as
//! `Other(<private>)`.

mod aggregate;
mod filter;
mod list;
mod record;

pub use aggregate::AggregateDefinition;
pub use filter::{
    Direction, KeywordCondition, MailboxFilter, MailboxSort, MessageFilter, MessageSort,
    MessageSortKey,
};
pub use list::{ListDefinition, ListView};
pub use record::RecordDefinition;

/// The most rows a list that is sent whole may hold.
///
/// Such a list is small by its nature, like the mailboxes of an account, and every change to it
/// carries the content of the rows it touches, so a longer one is cheaper to show a part at a
/// time. `zganda-models` holds an eager list to this number, and the store ends a view that
/// would pass it, so the two cannot differ.
pub const EAGER_ROWS_MOST: usize = 10_000;

// Checked when the crate is built. A bound of zero would end every eager list.
const _: () = assert!(EAGER_ROWS_MOST > 0, "an eager list holds a row");

/// What a view shows. The set is closed, so that a new kind of view stops the build wherever a
/// decision depends on it. An [`Id`](crate::id::Id) of this type names an open view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewDefinition {
    /// Rows of one kind of entity, filtered and sorted.
    List(ListDefinition),
    /// One entity.
    Record(RecordDefinition),
    /// A figure computed over entities.
    Aggregate(AggregateDefinition),
}

#[cfg(test)]
mod tests {
    use crate::entity::{Mailbox, Message};
    use crate::id::Id;
    use crate::keyword::{Keyword, KnownKeyword};
    use crate::kind::{Entity as _, Kind, Listed};

    use super::*;

    fn mailbox_id(raw: u64) -> Id<Mailbox> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    fn kind_of(definition: &ViewDefinition) -> Kind {
        match definition {
            ViewDefinition::List(ListDefinition::Mailboxes(view)) => match view.sort() {
                MailboxSort::ServerOrderThenName => Mailbox::KIND,
            },
            ViewDefinition::List(ListDefinition::Messages(view)) => {
                let sort = view.sort();
                match (sort.by(), sort.direction()) {
                    (MessageSortKey::ReceivedAt, Direction::Ascending | Direction::Descending) => {
                        match view.filter().keyword() {
                            None | Some(KeywordCondition::Has(_) | KeywordCondition::Lacks(_)) => {
                                Message::KIND
                            }
                        }
                    }
                }
            }
            ViewDefinition::Record(RecordDefinition::Mailbox(_)) => Mailbox::KIND,
            ViewDefinition::Record(RecordDefinition::Message(_))
            | ViewDefinition::Aggregate(AggregateDefinition::MessageCount(_)) => Message::KIND,
        }
    }

    #[test]
    fn a_definition_names_its_kind_without_a_wildcard() {
        let mailbox = mailbox_id(1);
        let message: Id<Message> = Id::from_raw(2).expect("a test identifier is not zero");
        let account = Id::from_raw(3).expect("a test identifier is not zero");
        let list = ViewDefinition::List(ListDefinition::Mailboxes(ListView::new(
            MailboxFilter::new(account),
            MailboxSort::ServerOrderThenName,
        )));
        let record = ViewDefinition::Record(RecordDefinition::Message(message));
        let count = ViewDefinition::Aggregate(AggregateDefinition::MessageCount(
            MessageFilter::new(mailbox, None),
        ));
        assert_eq!(kind_of(&list), Kind::Mailbox, "a mailbox list");
        assert_eq!(kind_of(&record), Kind::Message, "a message record");
        assert_eq!(kind_of(&count), Kind::Message, "a message count");
    }

    #[test]
    fn an_unread_count_is_a_count_of_messages_lacking_seen() {
        let unread = MessageFilter::new(
            mailbox_id(1),
            Some(KeywordCondition::Lacks(Keyword::Known(KnownKeyword::Seen))),
        );
        let definition = ViewDefinition::Aggregate(AggregateDefinition::MessageCount(unread));
        let ViewDefinition::Aggregate(AggregateDefinition::MessageCount(filter)) = &definition
        else {
            panic!("the definition is a message count");
        };
        assert_eq!(
            filter.keyword(),
            Some(&KeywordCondition::Lacks(Keyword::Known(KnownKeyword::Seen))),
            "unread lacks the seen keyword"
        );
        assert_eq!(filter.mailbox(), mailbox_id(1), "in the given mailbox");
        assert_eq!(
            definition.clone(),
            definition,
            "a definition equals its copy"
        );
    }

    fn takes<K: Listed>(_: ListView<K>) {}

    #[test]
    fn listed_kinds_tie_filters_to_their_entity() {
        takes(ListView::<Mailbox>::new(
            MailboxFilter::new(Id::from_raw(1).expect("a test identifier is not zero")),
            MailboxSort::ServerOrderThenName,
        ));
        takes(ListView::<Message>::new(
            MessageFilter::new(mailbox_id(1), None),
            MessageSort::new(MessageSortKey::ReceivedAt, Direction::Descending),
        ));
    }
}
