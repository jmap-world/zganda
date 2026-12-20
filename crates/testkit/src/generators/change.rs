// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for changes and change sets.

use std::collections::BTreeSet;

use proptest::prelude::*;
use zganda_domain::change::{ChangeSet, ChangeSetParts, Changes};
use zganda_domain::id::Id;
use zganda_domain::kind::Entity;

/// The largest identifier number drawn. The range is small, so that two or three changes drawn
/// together often name the same identifiers and each case of how they combine is reached.
const LARGEST_ID: u64 = 8;

/// The most identifiers one changes value names.
const MOST_IDS: usize = 4;

/// What happened to one identifier.
#[derive(Debug, Clone, Copy)]
enum State {
    Created,
    Updated,
    Destroyed,
}

/// Any changes of a `K`, built by [`Changes::new`] from up to four identifiers numbered one to
/// eight, each given one state, so that the three sets are disjoint.
///
/// # Panics
///
/// When [`Changes::new`] refuses three disjoint sets, which it must accept, or [`Id::from_raw`]
/// refuses a number that is not zero. The test that draws the value then fails, instead of the
/// value being left out.
pub fn changes<K: Entity>() -> impl Strategy<Value = Changes<K>> {
    let any_state = prop_oneof![
        Just(State::Created),
        Just(State::Updated),
        Just(State::Destroyed)
    ];
    proptest::collection::btree_map(1..=LARGEST_ID, any_state, 0..=MOST_IDS).prop_map(|states| {
        let mut created = BTreeSet::new();
        let mut updated = BTreeSet::new();
        let mut destroyed = BTreeSet::new();
        for (raw, state) in states {
            let id = Id::from_raw(raw).expect("a number that is not zero is an identifier");
            let set = match state {
                State::Created => &mut created,
                State::Updated => &mut updated,
                State::Destroyed => &mut destroyed,
            };
            let _: bool = set.insert(id);
        }
        Changes::new(created, updated, destroyed).expect("three disjoint sets are changes")
    })
}

/// Any change set, built by [`ChangeSet::new`] from changes of each kind drawn by [`changes`].
pub fn change_set() -> impl Strategy<Value = ChangeSet> {
    (changes(), changes(), changes(), changes(), changes()).prop_map(
        |(accounts, mailboxes, messages, threads, identities)| {
            ChangeSet::new(ChangeSetParts {
                accounts,
                mailboxes,
                messages,
                threads,
                identities,
            })
        },
    )
}
