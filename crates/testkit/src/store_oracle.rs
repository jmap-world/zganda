// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The oracle of the store's change sets: everything a reader sees, and the change set that
//! the difference between two such states is.
//!
//! It shares nothing with the store's writer but the readers, so a change set the writer
//! recorded wrongly differs from the one computed here.

use std::collections::{BTreeMap, BTreeSet};

use zganda_domain::change::{ChangeSet, ChangeSetParts, Changes};
use zganda_domain::cursor::{Cursor, CursorKey};
use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};
use zganda_domain::id::Id;
use zganda_domain::kind::Entity;
use zganda_store::bounds::{PAGE_MOST, READ_MOST};
use zganda_store::{IdList, Reader, Seq, Snapshot, Stored};

/// Everything a reader sees of a store, for a list of cursor keys.
///
/// A thread's value is the thread together with the identifiers of its messages: a thread holds
/// no field that a message joining or leaving it changes, yet a view of the conversation needs
/// to hear of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    /// The number of the last commit.
    pub seq: Seq,
    /// Every account.
    pub accounts: BTreeMap<Id<Account>, Account>,
    /// Every mailbox.
    pub mailboxes: BTreeMap<Id<Mailbox>, Mailbox>,
    /// Every thread, with its messages.
    pub threads: BTreeMap<Id<Thread>, (Thread, BTreeSet<Id<Message>>)>,
    /// Every message.
    pub messages: BTreeMap<Id<Message>, Message>,
    /// Every identity.
    pub identities: BTreeMap<Id<Identity>, Identity>,
    /// The cursor of each key asked for that has one.
    pub cursors: BTreeMap<CursorKey, Cursor>,
}

/// What `reader` sees now, with the cursors of `keys`, read in one snapshot.
///
/// # Panics
///
/// When a read fails, or a stored entity is not a valid value.
pub fn state(reader: &mut Reader, keys: &[CursorKey]) -> State {
    let snapshot = reader.snapshot().expect("a reader begins a snapshot");
    let messages = every::<Message>(&snapshot);
    let mut threads: BTreeMap<Id<Thread>, (Thread, BTreeSet<Id<Message>>)> =
        every::<Thread>(&snapshot)
            .into_iter()
            .map(|(id, thread)| (id, (thread, BTreeSet::new())))
            .collect();
    for (id, message) in &messages {
        if let Some((_, members)) = threads.get_mut(&message.thread()) {
            let _: bool = members.insert(*id);
        }
    }
    State {
        seq: snapshot.seq(),
        accounts: every(&snapshot),
        mailboxes: every(&snapshot),
        threads,
        messages,
        identities: every(&snapshot),
        cursors: cursors_in(&snapshot, keys),
    }
}

/// The cursor of each of `keys` that has one, as `reader` sees them now, without the entities.
///
/// # Panics
///
/// When a read fails.
pub fn cursors(reader: &mut Reader, keys: &[CursorKey]) -> BTreeMap<CursorKey, Cursor> {
    cursors_in(
        &reader.snapshot().expect("a reader begins a snapshot"),
        keys,
    )
}

/// The cursor of each of `keys` that has one, in `snapshot`.
///
/// # Panics
///
/// When a read fails.
fn cursors_in(snapshot: &Snapshot<'_>, keys: &[CursorKey]) -> BTreeMap<CursorKey, Cursor> {
    keys.iter()
        .filter_map(|key| {
            snapshot
                .cursor(key)
                .expect("a cursor is read")
                .map(|cursor| (key.clone(), cursor))
        })
        .collect()
}

/// Every entity of kind `K`, read page by page.
///
/// # Panics
///
/// When a read fails, an entity listed is not found, or its rows are not a valid value.
fn every<K: Stored>(snapshot: &Snapshot<'_>) -> BTreeMap<Id<K>, K> {
    let page_most = u16::try_from(PAGE_MOST).unwrap_or(u16::MAX);
    let mut ids = Vec::new();
    let mut after = None;
    loop {
        let page = snapshot
            .ids::<K>(after, page_most)
            .expect("a page of identifiers is read");
        let Some(last) = page.last() else {
            break;
        };
        after = Some(*last);
        ids.extend(page);
    }
    let mut entities = BTreeMap::new();
    for chunk in ids.chunks(READ_MOST) {
        let list = IdList::new(chunk.to_vec()).expect("a chunk is within the bound");
        let read = snapshot.get_many(&list).expect("the entities are read");
        for (id, answer) in chunk.iter().zip(read) {
            let entity = answer
                .expect("a stored entity is a valid value")
                .expect("a listed entity is found");
            drop(entities.insert(*id, entity));
        }
    }
    entities
}

/// The change set that turns `before` into `after`: what was created, what was destroyed, and
/// what is in both with another value.
#[must_use]
pub fn difference(before: &State, after: &State) -> ChangeSet {
    ChangeSet::new(ChangeSetParts {
        accounts: changes(&before.accounts, &after.accounts),
        mailboxes: changes(&before.mailboxes, &after.mailboxes),
        messages: changes(&before.messages, &after.messages),
        threads: changes(&before.threads, &after.threads),
        identities: changes(&before.identities, &after.identities),
    })
}

/// The changes that turn `before` into `after`, of one kind.
///
/// # Panics
///
/// When [`Changes::new`] refuses the three sets, which are disjoint by their making.
fn changes<K: Entity, V: PartialEq>(
    before: &BTreeMap<Id<K>, V>,
    after: &BTreeMap<Id<K>, V>,
) -> Changes<K> {
    let created = after
        .keys()
        .filter(|id| !before.contains_key(id))
        .copied()
        .collect();
    let destroyed = before
        .keys()
        .filter(|id| !after.contains_key(id))
        .copied()
        .collect();
    let updated = after
        .iter()
        .filter(|(id, value)| before.get(id).is_some_and(|earlier| earlier != *value))
        .map(|(id, _)| *id)
        .collect();
    Changes::new(created, updated, destroyed).expect("the three sets are disjoint")
}
