// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What each definition's view holds, computed from the entities alone with no SQL.
//!
//! A view's rows are found by a query in the store and kept by comparing queries. This module
//! shares none of that: it filters and sorts the entities of a [`State`] by the meaning the
//! domain gives a filter and a sort order, so a view that differs from it is wrong, whichever of
//! the store's two ways of keeping it was used.

use std::collections::BTreeSet;

use zganda_domain::diff::Presence;
use zganda_domain::entity::{Account, Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::kind::Kind;
use zganda_domain::number::Count;
use zganda_domain::view::{
    AggregateDefinition, Direction, KeywordCondition, ListDefinition, ListView, MailboxFilter,
    MailboxSort, MessageFilter, MessageSort, MessageSortKey, RecordDefinition, ViewDefinition,
};
use zganda_store::collation::compare;

use crate::generators::batch::Assigned;
use crate::store_oracle::State;

/// The name of a keyword no generated message carries.
pub const UNUSED_KEYWORD: &str = "x-never-used";

/// Whether `message` is in the list of `filter`: its mailboxes hold the mailbox and its keywords
/// pass the condition.
fn passes(message: &Message, filter: &MessageFilter) -> bool {
    message.mailboxes().contains(&filter.mailbox())
        && match filter.keyword() {
            None => true,
            Some(KeywordCondition::Has(keyword)) => message.keywords().contains(keyword),
            Some(KeywordCondition::Lacks(keyword)) => !message.keywords().contains(keyword),
        }
}

/// The identifiers of the message list `view`: by time of reception and then by identifier, both
/// reversed for a descending list.
#[must_use]
pub fn messages(state: &State, view: &ListView<Message>) -> Vec<Id<Message>> {
    let mut found: Vec<&Message> = state
        .messages
        .values()
        .filter(|message| passes(message, view.filter()))
        .collect();
    found.sort_by_key(|message| (message.received_at(), message.id().get()));
    let mut ids: Vec<Id<Message>> = found.into_iter().map(Message::id).collect();
    match view.sort().direction() {
        Direction::Ascending => {}
        Direction::Descending => ids.reverse(),
    }
    ids
}

/// The identifiers of the mailbox list `view`: the account's mailboxes by the server's order,
/// then by name in the store's display order, then by identifier.
#[must_use]
pub fn mailboxes(state: &State, view: &ListView<Mailbox>) -> Vec<Id<Mailbox>> {
    let mut found: Vec<&Mailbox> = state
        .mailboxes
        .values()
        .filter(|mailbox| mailbox.account() == view.filter().account())
        .collect();
    match view.sort() {
        MailboxSort::ServerOrderThenName => found.sort_by(|a, b| {
            a.sort_order()
                .cmp(&b.sort_order())
                .then_with(|| compare(a.name().as_str(), b.name().as_str()))
                .then_with(|| a.id().get().cmp(&b.id().get()))
        }),
    }
    found.into_iter().map(Mailbox::id).collect()
}

/// Whether the record of mailbox `id` shows an entity.
#[must_use]
pub fn presence_of_mailbox(state: &State, id: Id<Mailbox>) -> Presence {
    presence(state.mailboxes.contains_key(&id))
}

/// Whether the record of message `id` shows an entity.
#[must_use]
pub fn presence_of_message(state: &State, id: Id<Message>) -> Presence {
    presence(state.messages.contains_key(&id))
}

const fn presence(there: bool) -> Presence {
    if there {
        Presence::Present
    } else {
        Presence::Absent
    }
}

/// The figure `count`: how many messages pass its filter.
///
/// # Panics
///
/// Never in practice: the number of messages in memory fits 64 bits.
#[must_use]
pub fn count(state: &State, count: &AggregateDefinition) -> Count {
    match count {
        AggregateDefinition::MessageCount(filter) => {
            let held = state
                .messages
                .values()
                .filter(|message| passes(message, filter))
                .count();
            Count::new(u64::try_from(held).expect("a count in memory fits 64 bits"))
        }
    }
}

/// Every definition worth opening over `state` and the generator's slots.
///
/// Each mailbox has its list in both directions, plain and with `Has` and `Lacks` of each keyword
/// in use and of one never used; each account has its mailbox list; each mailbox and message has
/// a record, and each mailbox's filters a count.
///
/// A slot that holds no entity yet gets its views too: they open on nothing and come alive.
///
/// # Panics
///
/// When an identifier the generator assigned is zero, or the keyword of no generated message is
/// refused, neither of which happens.
#[must_use]
pub fn definitions(state: &State, assigned: &[Assigned]) -> Vec<ViewDefinition> {
    let of_kind = |kind: Kind| {
        assigned
            .iter()
            .filter(move |one| one.kind == kind)
            .map(|one| one.id)
    };
    let accounts: BTreeSet<Id<Account>> = of_kind(Kind::Account)
        .map(|raw| Id::from_raw(raw).expect("an assigned identifier is not zero"))
        .chain(state.accounts.keys().copied())
        .collect();
    let mailbox_ids: BTreeSet<Id<Mailbox>> = of_kind(Kind::Mailbox)
        .map(|raw| Id::from_raw(raw).expect("an assigned identifier is not zero"))
        .chain(state.mailboxes.keys().copied())
        .collect();
    let message_ids: BTreeSet<Id<Message>> = of_kind(Kind::Message)
        .map(|raw| Id::from_raw(raw).expect("an assigned identifier is not zero"))
        .chain(state.messages.keys().copied())
        .collect();
    let mut keywords: BTreeSet<Keyword> = state
        .messages
        .values()
        .flat_map(|message| message.keywords().iter().cloned())
        .collect();
    let _: bool =
        keywords.insert(Keyword::typed(UNUSED_KEYWORD).expect("the unused keyword is a keyword"));
    let conditions: Vec<Option<KeywordCondition>> = std::iter::once(None)
        .chain(keywords.iter().flat_map(|keyword| {
            [
                Some(KeywordCondition::Has(keyword.clone())),
                Some(KeywordCondition::Lacks(keyword.clone())),
            ]
        }))
        .collect();

    let mut found = Vec::new();
    for account in &accounts {
        found.push(ViewDefinition::List(ListDefinition::Mailboxes(
            ListView::new(
                MailboxFilter::new(*account),
                MailboxSort::ServerOrderThenName,
            ),
        )));
    }
    for mailbox in &mailbox_ids {
        found.push(ViewDefinition::Record(RecordDefinition::Mailbox(*mailbox)));
        for condition in &conditions {
            let filter = MessageFilter::new(*mailbox, condition.clone());
            for direction in [Direction::Ascending, Direction::Descending] {
                found.push(ViewDefinition::List(ListDefinition::Messages(
                    ListView::new(
                        filter.clone(),
                        MessageSort::new(MessageSortKey::ReceivedAt, direction),
                    ),
                )));
            }
            found.push(ViewDefinition::Aggregate(
                AggregateDefinition::MessageCount(filter),
            ));
        }
    }
    for message in &message_ids {
        found.push(ViewDefinition::Record(RecordDefinition::Message(*message)));
    }
    found
}
