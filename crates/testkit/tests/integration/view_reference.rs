// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The reference of the views: literal entities, and the lists, records and figures the
//! definitions must show of them.

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use zganda_domain::diff::Presence;
    use zganda_domain::entity::{
        Account, Attachments, Envelope, EnvelopeParts, Header, Mailbox, MailboxParts, Message,
        MessageParts, Subscription,
    };
    use zganda_domain::id::Id;
    use zganda_domain::keyword::{Keyword, KnownKeyword};
    use zganda_domain::kind::Kind;
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::{Count, MessageSize, SortOrder};
    use zganda_domain::text::{MailboxName, Preview};
    use zganda_domain::view::{
        AggregateDefinition, Direction, KeywordCondition, ListDefinition, ListView, MailboxFilter,
        MailboxSort, MessageFilter, MessageSort, MessageSortKey, RecordDefinition, ViewDefinition,
    };
    use zganda_testkit::generators::batch::{Assigned, Session};
    use zganda_testkit::store_oracle::State;
    use zganda_testkit::view_reference::{
        count, definitions, mailboxes, messages, presence_of_mailbox, presence_of_message,
    };

    fn id<K>(raw: u64) -> Id<K> {
        Id::from_raw(raw).unwrap()
    }

    fn mailbox(raw: u64, account: u64, name: &str, order: u64) -> Mailbox {
        Mailbox::new(MailboxParts {
            id: id(raw),
            account: id(account),
            parent: None,
            name: MailboxName::typed(name).unwrap(),
            role: None,
            sort_order: SortOrder::new(order),
            rights: MailboxRights::empty(),
            subscription: Subscription::Unsubscribed,
        })
        .unwrap()
    }

    fn message(raw: u64, in_mailboxes: &[u64], second: u8, keywords: &[KnownKeyword]) -> Message {
        let absent = EnvelopeParts {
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
        };
        let held: BTreeSet<Id<Mailbox>> = in_mailboxes.iter().map(|number| id(*number)).collect();
        Message::new(MessageParts {
            id: id(raw),
            account: id(1),
            thread: id(1),
            mailboxes: nonempty_collections::NEBTreeSet::try_from_set(held).unwrap(),
            keywords: keywords.iter().map(|k| Keyword::Known(*k)).collect(),
            size: MessageSize::new(1),
            received_at: format!("2026-01-01T00:00:{second:02}Z").parse().unwrap(),
            attachments: Attachments::Absent,
            preview: Preview::typed("").unwrap(),
            envelope: Envelope::new(absent),
        })
        .unwrap()
    }

    /// An empty state, which the tests fill with literal entities.
    fn state_of(mailbox_list: Vec<Mailbox>, message_list: Vec<Message>) -> State {
        let mut state = Session::new().read();
        state.mailboxes = mailbox_list.into_iter().map(|m| (m.id(), m)).collect();
        state.messages = message_list.into_iter().map(|m| (m.id(), m)).collect();
        state
    }

    fn list(
        mailbox: u64,
        keyword: Option<KeywordCondition>,
        direction: Direction,
    ) -> ListView<Message> {
        ListView::new(
            MessageFilter::new(id(mailbox), keyword),
            MessageSort::new(MessageSortKey::ReceivedAt, direction),
        )
    }

    fn ids(raws: &[u64]) -> Vec<Id<Message>> {
        raws.iter().map(|raw| id(*raw)).collect()
    }

    #[test]
    fn messages_are_ordered_by_time_then_identifier_and_reversed_as_a_whole() {
        let state = state_of(
            vec![mailbox(10, 1, "a", 0)],
            vec![
                message(5, &[10], 2, &[]),
                message(3, &[10], 2, &[]),
                message(4, &[10], 1, &[]),
                message(9, &[10], 3, &[]),
                message(7, &[11], 0, &[]),
            ],
        );
        assert_eq!(
            messages(&state, &list(10, None, Direction::Ascending)),
            ids(&[4, 3, 5, 9]),
            "oldest first; the tie at second 2 goes to the smaller identifier"
        );
        assert_eq!(
            messages(&state, &list(10, None, Direction::Descending)),
            ids(&[9, 5, 3, 4]),
            "the whole order reversed, the tie too"
        );
        assert_eq!(
            messages(&state, &list(12, None, Direction::Ascending)),
            ids(&[]),
            "a mailbox that holds nothing"
        );
    }

    #[test]
    fn a_message_in_two_mailboxes_is_in_both_lists() {
        let state = state_of(vec![], vec![message(1, &[10, 11], 0, &[])]);
        for mailbox in [10, 11] {
            assert_eq!(
                messages(&state, &list(mailbox, None, Direction::Ascending)),
                ids(&[1]),
                "listed in mailbox {mailbox}"
            );
        }
    }

    #[test]
    fn has_and_lacks_split_a_mailbox_and_lacks_of_an_unused_keyword_is_everything() {
        let state = state_of(
            vec![],
            vec![
                message(1, &[10], 1, &[KnownKeyword::Seen]),
                message(2, &[10], 2, &[]),
                message(3, &[10], 3, &[KnownKeyword::Seen, KnownKeyword::Flagged]),
            ],
        );
        let seen = Keyword::Known(KnownKeyword::Seen);
        let never = Keyword::typed("x-never-used").unwrap();
        let of = |condition| messages(&state, &list(10, Some(condition), Direction::Ascending));
        assert_eq!(of(KeywordCondition::Has(seen.clone())), ids(&[1, 3]), "has");
        assert_eq!(of(KeywordCondition::Lacks(seen)), ids(&[2]), "lacks");
        assert_eq!(
            of(KeywordCondition::Has(never.clone())),
            ids(&[]),
            "has unused"
        );
        assert_eq!(
            of(KeywordCondition::Lacks(never)),
            ids(&[1, 2, 3]),
            "lacks an unused keyword is everything"
        );
    }

    #[test]
    fn mailboxes_go_by_server_order_then_name_then_identifier_within_an_account() {
        let state = state_of(
            vec![
                mailbox(5, 1, "b", 1),
                mailbox(4, 1, "B", 1),
                mailbox(3, 1, "a", 2),
                mailbox(2, 1, "a", 0),
                mailbox(6, 1, "b", 1),
                mailbox(9, 2, "a", 0),
            ],
            vec![],
        );
        let view = ListView::new(MailboxFilter::new(id(1)), MailboxSort::ServerOrderThenName);
        let expected: Vec<Id<Mailbox>> = [2, 5, 6, 4, 3].map(id).to_vec();
        assert_eq!(
            mailboxes(&state, &view),
            expected,
            "order 0 first; at order 1 lower case before upper, then the identifier; the other \
             account's mailbox is left out"
        );
    }

    #[test]
    fn presence_and_counts_follow_the_entities() {
        let state = state_of(
            vec![mailbox(10, 1, "a", 0)],
            vec![
                message(1, &[10], 1, &[KnownKeyword::Seen]),
                message(2, &[10], 2, &[]),
            ],
        );
        assert_eq!(presence_of_mailbox(&state, id(10)), Presence::Present);
        assert_eq!(presence_of_mailbox(&state, id(11)), Presence::Absent);
        assert_eq!(presence_of_message(&state, id(2)), Presence::Present);
        assert_eq!(presence_of_message(&state, id(3)), Presence::Absent);
        let counted = |keyword| {
            count(
                &state,
                &AggregateDefinition::MessageCount(MessageFilter::new(id(10), keyword)),
            )
        };
        assert_eq!(counted(None), Count::new(2), "all");
        assert_eq!(
            counted(Some(KeywordCondition::Lacks(Keyword::Known(
                KnownKeyword::Seen
            )))),
            Count::new(1),
            "unread"
        );
    }

    #[test]
    fn definitions_cover_each_mailbox_each_keyword_in_use_and_one_never_used() {
        let state = state_of(
            vec![mailbox(10, 1, "a", 0)],
            vec![message(1, &[10], 1, &[KnownKeyword::Seen])],
        );
        let assigned = vec![
            Assigned {
                kind: Kind::Account,
                account: id::<Account>(1),
                reference: Vec::new(),
                id: 1,
            },
            Assigned {
                kind: Kind::Message,
                account: id(1),
                reference: b"m2".to_vec(),
                id: 2,
            },
        ];
        let found = definitions(&state, &assigned);
        let lists = found
            .iter()
            .filter(|d| matches!(d, ViewDefinition::List(ListDefinition::Messages(_))))
            .count();
        let counts = found
            .iter()
            .filter(|d| matches!(d, ViewDefinition::Aggregate(_)))
            .count();
        let records = found
            .iter()
            .filter(|d| matches!(d, ViewDefinition::Record(_)))
            .count();
        let boxes = found
            .iter()
            .filter(|d| matches!(d, ViewDefinition::List(ListDefinition::Mailboxes(_))))
            .count();
        // Conditions: none, and Has and Lacks of $seen and of the unused keyword.
        assert_eq!(lists, 5 * 2, "each condition in both directions");
        assert_eq!(counts, 5, "a count of each condition");
        assert_eq!(boxes, 1, "the assigned account's mailbox list");
        assert_eq!(
            records, 3,
            "the mailbox, the message put and the slot's message"
        );
        assert!(
            found.contains(&ViewDefinition::Record(RecordDefinition::Message(id(2)))),
            "a slot with no entity has a record"
        );
    }
}
