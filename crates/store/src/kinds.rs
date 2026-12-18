// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The kinds of entity the store keeps, and the statements of each.

use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};
use zganda_domain::kind::Entity;

use crate::db::statement::Statement;

#[doc(hidden)]
pub mod __private;

/// An entity the store keeps: one of the domain's five entities. It is sealed by convention: see
/// [`__private`].
pub trait Stored: Entity + Sized + __private::Stored {}

/// An entity a server holds, whose identifiers each carry the server's reference. Every stored
/// kind is one but the account, which is made on this machine. It is sealed as [`Stored`] is.
pub trait Synced: Stored + __private::Synced {}

impl Stored for Account {}
impl Stored for Mailbox {}
impl Stored for Thread {}
impl Stored for Message {}
impl Stored for Identity {}

impl Synced for Mailbox {}
impl Synced for Thread {}
impl Synced for Message {}
impl Synced for Identity {}

/// A kind of entity whose identifiers carry a server reference: every kind but the account, so
/// that no request for references can name an account.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SyncedKind {
    /// A mailbox.
    Mailbox,
    /// A thread.
    Thread,
    /// A message.
    Message,
    /// An identity.
    Identity,
}

/// The kind of `K`.
pub(crate) const fn synced_kind<K: Synced>() -> SyncedKind {
    <K as __private::Synced>::SYNCED_KIND
}

/// The statements over the identifier table of a kind whose identifiers carry a server
/// reference.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct ReferenceStatements {
    /// The identifier of an account and a server reference.
    pub(crate) find: Statement,
    /// Assigns a new identifier to an account and a server reference, and returns it.
    pub(crate) insert: Statement,
}

/// The statements over `kind`'s identifier table.
pub(crate) const fn reference_statements(kind: SyncedKind) -> ReferenceStatements {
    match kind {
        SyncedKind::Mailbox => ReferenceStatements {
            find: Statement::FindMailboxId,
            insert: Statement::InsertMailboxId,
        },
        SyncedKind::Thread => ReferenceStatements {
            find: Statement::FindThreadId,
            insert: Statement::InsertThreadId,
        },
        SyncedKind::Message => ReferenceStatements {
            find: Statement::FindMessageId,
            insert: Statement::InsertMessageId,
        },
        SyncedKind::Identity => ReferenceStatements {
            find: Statement::FindIdentityId,
            insert: Statement::InsertIdentityId,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asserts that `K`'s statements find and insert in `K`'s own identifier table.
    fn uses_its_own_table<K: Synced>() {
        let table = format!("id_{} ", K::KIND);
        let statements = reference_statements(synced_kind::<K>());
        assert!(statements.find.sql().contains(&table), "{table}: find");
        assert!(statements.insert.sql().contains(&table), "{table}: insert");
    }

    #[test]
    fn each_synced_kind_has_its_own_table() {
        uses_its_own_table::<Mailbox>();
        uses_its_own_table::<Thread>();
        uses_its_own_table::<Message>();
        uses_its_own_table::<Identity>();
    }
}
