// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the views thread reads from: a source of snapshots, so that the thread's loop knows
//! nothing of SQL and a test runs it over a model.

use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::number::Count;
use zganda_domain::view::{AggregateDefinition, ListView};

use crate::error::StoreError;
use crate::kinds::Stored;
use crate::reader::IdList;
use crate::seq::Seq;
use crate::views::sent::Fetched;

/// The rows that exist among those asked for, each with the identifier it was asked for.
pub type Rows<K> = Vec<(Id<K>, Fetched<K>)>;

/// Where snapshots begin.
pub trait Source {
    /// One snapshot, which sees the store as of one commit. Dropping it ends the snapshot.
    type Frame<'a>: Frame
    where
        Self: 'a;

    /// Begins a snapshot.
    ///
    /// # Errors
    ///
    /// A failure of the database; nothing is begun.
    fn begin(&mut self) -> Result<Self::Frame<'_>, StoreError>;
}

/// One snapshot: every read through it sees the same commit.
pub trait Frame {
    /// The number of the last commit the snapshot sees.
    fn seq(&self) -> Seq;

    /// The entity `id`, or none when it has no row.
    ///
    /// # Errors
    ///
    /// [`StoreError::Unreadable`] when its rows are not a valid entity; a database error
    /// otherwise.
    fn get<K: Stored>(&self, id: Id<K>) -> Result<Option<K>, StoreError>;

    /// The row of each of `ids` that exists, in the order asked, each with the identifier it
    /// was asked for. An entity that cannot be decoded is the fault of its one row.
    ///
    /// # Errors
    ///
    /// A database error when the read fails as a whole.
    fn get_many<K: Stored>(&self, ids: &IdList<K>) -> Result<Rows<K>, StoreError>;

    /// The number `count` asks for.
    ///
    /// # Errors
    ///
    /// A database error.
    fn count(&self, count: &AggregateDefinition) -> Result<Count, StoreError>;

    /// The messages of `view`, in its order: at most `most`, and one more when the list is
    /// longer, so that a list that is too long is found out without being read whole.
    ///
    /// # Errors
    ///
    /// A database error.
    fn messages(
        &self,
        view: &ListView<Message>,
        most: usize,
    ) -> Result<Vec<Id<Message>>, StoreError>;

    /// The messages among `candidates` that are in `view` now, in its order, each once.
    ///
    /// # Errors
    ///
    /// A database error.
    fn matching(
        &self,
        view: &ListView<Message>,
        candidates: &[Id<Message>],
    ) -> Result<Vec<Id<Message>>, StoreError>;

    /// Whether `a` comes before `b` in `view`'s order, or none when either is not in the view's
    /// mailbox. The keyword test is not asked.
    ///
    /// # Errors
    ///
    /// A database error.
    fn precedes(
        &self,
        view: &ListView<Message>,
        a: Id<Message>,
        b: Id<Message>,
    ) -> Result<Option<bool>, StoreError>;

    /// The mailboxes of `view`, in its order: at most `most`, and one more when the list is
    /// longer.
    ///
    /// # Errors
    ///
    /// A database error.
    fn mailboxes(
        &self,
        view: &ListView<Mailbox>,
        most: usize,
    ) -> Result<Vec<Id<Mailbox>>, StoreError>;
}
