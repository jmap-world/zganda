// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The kinds of entity the store keeps, and the statements of each.

use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};
use zganda_domain::kind::{Entity, Kind};

use crate::db::statement::Statement;

/// An entity the store keeps.
///
/// No other crate can implement it: `Entity` is sealed, so only the domain's entity types
/// implement it, and the orphan rule lets no crate but this one implement this crate's trait for
/// another crate's type.
pub trait Stored: Entity + Sized {}

/// An entity a server holds, whose identifiers each carry the server's reference. Every stored
/// kind is one but the account, which is made on this machine. It is sealed as [`Stored`] is.
pub trait Synced: Stored {}

impl Stored for Account {}
impl Stored for Mailbox {}
impl Stored for Thread {}
impl Stored for Message {}
impl Stored for Identity {}

impl Synced for Mailbox {}
impl Synced for Thread {}
impl Synced for Message {}
impl Synced for Identity {}

/// The statements over the identifier table of a kind whose identifiers carry a server
/// reference.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct ReferenceStatements {
    /// The identifier of an account and a server reference.
    pub(crate) find: Statement,
    /// Assigns a new identifier to an account and a server reference, and returns it.
    pub(crate) insert: Statement,
}

/// The statements over `kind`'s identifier table, or none for an account, whose identifiers
/// carry no server reference.
pub(crate) const fn reference_statements(kind: Kind) -> Option<ReferenceStatements> {
    match kind {
        Kind::Account => None,
        Kind::Mailbox => Some(ReferenceStatements {
            find: Statement::FindMailboxId,
            insert: Statement::InsertMailboxId,
        }),
        Kind::Thread => Some(ReferenceStatements {
            find: Statement::FindThreadId,
            insert: Statement::InsertThreadId,
        }),
        Kind::Message => Some(ReferenceStatements {
            find: Statement::FindMessageId,
            insert: Statement::InsertMessageId,
        }),
        Kind::Identity => Some(ReferenceStatements {
            find: Statement::FindIdentityId,
            insert: Statement::InsertIdentityId,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kinds of `Synced` are exactly those with statements over server references.
    #[test]
    fn every_synced_kind_has_reference_statements() {
        const fn has<K: Synced>() -> bool {
            reference_statements(K::KIND).is_some()
        }
        assert!(has::<Mailbox>(), "mailbox");
        assert!(has::<Thread>(), "thread");
        assert!(has::<Message>(), "message");
        assert!(has::<Identity>(), "identity");
        assert_eq!(
            reference_statements(Account::KIND),
            None,
            "an account has no server reference"
        );
    }
}
