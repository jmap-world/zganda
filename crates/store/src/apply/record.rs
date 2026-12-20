// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a batch changed, recorded as its operations run and made into a change set once it has
//! committed.

use std::collections::BTreeSet;

use zganda_domain::change::{ChangeSet, ChangeSetParts, Changes};
use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};
use zganda_domain::id::Id;
use zganda_domain::kind::Entity;

use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::StoreError;
use crate::row::Wrote;
use crate::row::code::id_column;

/// The identifiers of one kind that a batch created, updated and destroyed so far. An
/// identifier may be in more than one set until the batch commits: a thread created by one
/// operation is updated when a later message joins it.
pub(crate) struct Sets<K> {
    created: BTreeSet<Id<K>>,
    updated: BTreeSet<Id<K>>,
    destroyed: BTreeSet<Id<K>>,
}

impl<K: Entity> Sets<K> {
    const fn new() -> Self {
        Self {
            created: BTreeSet::new(),
            updated: BTreeSet::new(),
            destroyed: BTreeSet::new(),
        }
    }

    /// Records what writing entity `id` did to its row. A write that changed nothing records
    /// nothing, so that it is not published.
    pub(crate) fn wrote(&mut self, id: Id<K>, wrote: Wrote) {
        let set = match wrote {
            Wrote::Created => &mut self.created,
            Wrote::Updated => &mut self.updated,
            Wrote::Unchanged => return,
        };
        let _: bool = set.insert(id);
    }

    /// Records that entity `id` was destroyed.
    pub(crate) fn destroyed(&mut self, id: Id<K>) {
        let _: bool = self.destroyed.insert(id);
    }

    /// The changes, with an identifier created or destroyed by the batch taken out of the
    /// updated ones, since a subscriber reads it in full or forgets it either way.
    fn changes(self) -> Changes<K> {
        let Self {
            created,
            updated,
            destroyed,
        } = self;
        let only_updated = updated
            .into_iter()
            .filter(|id| !created.contains(id) && !destroyed.contains(id))
            .collect();
        Changes::new(created, only_updated, destroyed).expect(
            "a batch names each entity once, so none is both created and destroyed, and the \
             updated ones were made disjoint from both",
        )
    }
}

/// What a batch has changed so far, for every kind.
pub(crate) struct Record {
    pub(crate) accounts: Sets<Account>,
    pub(crate) mailboxes: Sets<Mailbox>,
    pub(crate) threads: Sets<Thread>,
    pub(crate) messages: Sets<Message>,
    pub(crate) identities: Sets<Identity>,
    /// The threads a message joined or left. A thread holds no field that a message changes,
    /// yet a view of the conversation must know, so each of them is updated when its row exists
    /// at commit.
    joined_or_left: BTreeSet<Id<Thread>>,
}

impl Record {
    /// A record of nothing.
    pub(crate) const fn new() -> Self {
        Self {
            accounts: Sets::new(),
            mailboxes: Sets::new(),
            threads: Sets::new(),
            messages: Sets::new(),
            identities: Sets::new(),
            joined_or_left: BTreeSet::new(),
        }
    }

    /// Records what writing message `id` did, given the thread its row named before, if it had
    /// a row, and the thread it names now.
    pub(crate) fn message_wrote(
        &mut self,
        id: Id<Message>,
        wrote: Wrote,
        before: Option<Id<Thread>>,
        now: Id<Thread>,
    ) {
        self.messages.wrote(id, wrote);
        if wrote != Wrote::Unchanged && before != Some(now) {
            self.joined_or_left.extend(before);
            let _: bool = self.joined_or_left.insert(now);
        }
    }

    /// Records that message `id` was destroyed, and left `thread`, the thread its row named.
    pub(crate) fn message_destroyed(&mut self, id: Id<Message>, thread: Id<Thread>) {
        self.messages.destroyed(id);
        let _: bool = self.joined_or_left.insert(thread);
    }

    /// Records as updated each thread a message joined or left whose row exists now. It runs
    /// after the batch's last operation and before it commits.
    pub(crate) fn threads_joined_or_left(&mut self, db: &Db) -> Result<(), StoreError> {
        for thread in &self.joined_or_left {
            let Some(column) = id_column(*thread) else {
                continue;
            };
            let row = db.query_row(Statement::ReadThread, &[Value::Integer(column)], |_| Ok(()))?;
            if row.is_some() {
                self.threads.wrote(*thread, Wrote::Updated);
            }
        }
        Ok(())
    }

    /// The change set of the committed batch.
    pub(crate) fn into_change_set(self) -> ChangeSet {
        let Self {
            accounts,
            mailboxes,
            threads,
            messages,
            identities,
            joined_or_left: _,
        } = self;
        ChangeSet::new(ChangeSetParts {
            accounts: accounts.changes(),
            mailboxes: mailboxes.changes(),
            messages: messages.changes(),
            threads: threads.changes(),
            identities: identities.changes(),
        })
    }
}
