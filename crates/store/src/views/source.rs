// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! What the views thread reads from: a source of snapshots, so that the thread's loop knows
//! nothing of SQL and a test runs it over a model.

use zganda_domain::id::Id;
use zganda_domain::number::Count;
use zganda_domain::view::AggregateDefinition;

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
}
