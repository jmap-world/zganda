// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for commands and the account facts they expand against.

use std::collections::BTreeSet;

use nonempty_collections::NEBTreeSet;
use proptest::prelude::*;
use zganda_domain::command::{AccountFacts, Action, Command, Delete, Move, SetKeywords};
use zganda_domain::entity::Message;
use zganda_domain::id::Id;

use super::id::id;
use super::registry::keyword;

/// The most messages one command names.
const MOST_MESSAGES: usize = 6;

/// The most keywords one command sets.
const MOST_KEYWORDS: usize = 4;

/// One to [`MOST_MESSAGES`] messages.
///
/// # Panics
///
/// When a set drawn with at least one member is empty, which cannot happen.
fn messages() -> impl Strategy<Value = NEBTreeSet<Id<Message>>> {
    proptest::collection::btree_set(id(), 1..=MOST_MESSAGES).prop_map(|set| {
        NEBTreeSet::try_from_set(set).expect("a set drawn with at least one member is not empty")
    })
}

/// Any command of any action, built by the actions' constructors and [`Command::new`].
///
/// Keywords are drawn as one to four, each either added or removed, so that the two sets are
/// disjoint and not both empty. A move draws two mailboxes and keeps only distinct pairs.
///
/// # Panics
///
/// When [`SetKeywords::new`] refuses disjoint sets that are not both empty, [`Move::new`]
/// refuses two distinct mailboxes, or any of them or [`Delete::new`] refuses the few messages
/// drawn, all of which it must accept. The test that draws the value then fails, instead of the
/// value being left out.
pub fn command() -> impl Strategy<Value = Command> {
    let set_keywords = (
        messages(),
        proptest::collection::btree_map(keyword(), any::<bool>(), 1..=MOST_KEYWORDS),
    )
        .prop_map(|(messages, keywords)| {
            let mut add = BTreeSet::new();
            let mut remove = BTreeSet::new();
            for (keyword, added) in keywords {
                let set = if added { &mut add } else { &mut remove };
                let _: bool = set.insert(keyword);
            }
            Action::SetKeywords(
                SetKeywords::new(messages, add, remove)
                    .expect("disjoint sets that are not both empty set keywords"),
            )
        });
    let moved = (messages(), id(), id())
        .prop_filter("a move names two mailboxes", |(_, from, to)| from != to)
        .prop_map(|(messages, from, to)| {
            Action::Move(Move::new(messages, from, to).expect("two distinct mailboxes are a move"))
        });
    let delete = messages().prop_map(|messages| {
        Action::Delete(Delete::new(messages).expect("a few messages are a delete"))
    });
    (id(), prop_oneof![set_keywords, moved, delete])
        .prop_map(|(account, action)| Command::new(account, action))
}

/// Facts about the account of `command`: a trash or none, and any subset of the command's
/// messages as those only in the trash.
pub fn account_facts_for(command: &Command) -> impl Strategy<Value = AccountFacts> + use<> {
    let named: Vec<Id<Message>> = match command.action() {
        Action::SetKeywords(set) => set.messages().iter().copied().collect(),
        Action::Move(moved) => moved.messages().iter().copied().collect(),
        Action::Delete(delete) => delete.messages().iter().copied().collect(),
    };
    let most = named.len();
    (
        proptest::option::of(id()),
        proptest::sample::subsequence(named, 0..=most),
    )
        .prop_map(|(trash, only_in_trash)| AccountFacts {
            trash,
            only_in_trash: only_in_trash.into_iter().collect(),
        })
}
