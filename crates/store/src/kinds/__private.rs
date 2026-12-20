// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The seal of the store's kind traits, which other crates must not implement.
//!
//! The seal holds by convention only, as the domain's does: a crate outside this one can name
//! it, and must not implement it. It is public, and hidden from the documentation, because a
//! trait that is private, or public inside a private module, cannot be a supertrait of a public
//! trait without the `unnameable_types` or the `private_bounds` lint firing.

use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};
use zganda_domain::id::Id;

use super::SyncedKind;
use crate::error::StoreError;
use crate::reader::Snapshot;
use crate::row::{account, identity, mailbox, message, thread};

/// The answer for each identifier of a list, in its order.
pub type Answers<K> = Result<Vec<Result<Option<K>, StoreError>>, StoreError>;

/// Implemented by each entity the store keeps, and by nothing else.
///
/// Its functions read the entity's rows in a snapshot. They take the snapshot rather than its
/// connection, because a function of a public trait cannot name the crate's private connection
/// type.
pub trait Stored: Sized {
    /// The entity `id`, or none when it has no row.
    ///
    /// # Errors
    ///
    /// `Unreadable` when the rows are not a valid entity; `Database` when SQLite fails.
    fn read(snapshot: &Snapshot<'_>, id: Id<Self>) -> Result<Option<Self>, StoreError>;

    /// The entity of each of `ids`, in their order, one answer for each.
    ///
    /// # Errors
    ///
    /// `Database` when SQLite fails as a whole; an unreadable row is that entity's answer.
    fn read_many(snapshot: &Snapshot<'_>, ids: &[Id<Self>]) -> Answers<Self>;
}

/// Implements [`Stored`] for an entity through the functions of its row module.
macro_rules! stored {
    ($entity:ty, $row:ident) => {
        impl Stored for $entity {
            fn read(snapshot: &Snapshot<'_>, id: Id<Self>) -> Result<Option<Self>, StoreError> {
                $row::read(snapshot.db(), id)
            }

            fn read_many(snapshot: &Snapshot<'_>, ids: &[Id<Self>]) -> Answers<Self> {
                $row::read_many(snapshot.db(), ids)
            }
        }
    };
}

stored!(Account, account);
stored!(Mailbox, mailbox);
stored!(Thread, thread);
stored!(Message, message);
stored!(Identity, identity);

/// Implemented by each entity whose identifiers carry a server reference, and by nothing else.
pub trait Synced: Stored {
    /// The entity's kind, among those whose identifiers carry a server reference, so that a
    /// request for references can name no other kind.
    const SYNCED_KIND: SyncedKind;
}

impl Synced for Mailbox {
    const SYNCED_KIND: SyncedKind = SyncedKind::Mailbox;
}

impl Synced for Thread {
    const SYNCED_KIND: SyncedKind = SyncedKind::Thread;
}

impl Synced for Message {
    const SYNCED_KIND: SyncedKind = SyncedKind::Message;
}

impl Synced for Identity {
    const SYNCED_KIND: SyncedKind = SyncedKind::Identity;
}
