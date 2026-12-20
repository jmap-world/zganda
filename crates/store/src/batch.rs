// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A write as the store takes it: a bounded list of operations and the sync cursors that go with
//! them, all committed together or not at all.

use std::collections::BTreeMap;

use zganda_domain::cursor::{Cursor, CursorKey};
use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};
use zganda_domain::id::Id;
use zganda_domain::kind::{Entity as _, Kind};

use crate::bounds::{BATCH_CURSORS_MOST, BATCH_OPERATIONS_MOST};

/// One change to one entity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    /// Write an account, creating it or replacing its row.
    PutAccount(Account),
    /// Write a mailbox.
    PutMailbox(Mailbox),
    /// Write a thread.
    PutThread(Thread),
    /// Write a message. Boxed because a message is much larger than the other entities.
    PutMessage(Box<Message>),
    /// Write an identity.
    PutIdentity(Identity),
    /// Remove an account.
    DestroyAccount(Id<Account>),
    /// Remove a mailbox.
    DestroyMailbox(Id<Mailbox>),
    /// Remove a thread.
    DestroyThread(Id<Thread>),
    /// Remove a message.
    DestroyMessage(Id<Message>),
    /// Remove an identity.
    DestroyIdentity(Id<Identity>),
}

impl Operation {
    /// The entity the operation names: its kind and its identifier's number.
    #[must_use]
    pub fn names(&self) -> (Kind, u64) {
        match self {
            Self::PutAccount(account) => (Account::KIND, account.id().get().get()),
            Self::PutMailbox(mailbox) => (Mailbox::KIND, mailbox.id().get().get()),
            Self::PutThread(thread) => (Thread::KIND, thread.id().get().get()),
            Self::PutMessage(message) => (Message::KIND, message.id().get().get()),
            Self::PutIdentity(identity) => (Identity::KIND, identity.id().get().get()),
            Self::DestroyAccount(id) => (Account::KIND, id.get().get()),
            Self::DestroyMailbox(id) => (Mailbox::KIND, id.get().get()),
            Self::DestroyThread(id) => (Thread::KIND, id.get().get()),
            Self::DestroyMessage(id) => (Message::KIND, id.get().get()),
            Self::DestroyIdentity(id) => (Identity::KIND, id.get().get()),
        }
    }

    /// Whether the operation changes an account, which is data made on this machine that no
    /// server can restore. A batch holding one is flushed to the disk before its commit
    /// returns.
    pub(crate) const fn forced(&self) -> bool {
        match *self {
            Self::PutAccount(_) | Self::DestroyAccount(_) => true,
            Self::PutMailbox(_)
            | Self::PutThread(_)
            | Self::PutMessage(_)
            | Self::PutIdentity(_)
            | Self::DestroyMailbox(_)
            | Self::DestroyThread(_)
            | Self::DestroyMessage(_)
            | Self::DestroyIdentity(_) => false,
        }
    }
}

/// Why a list of operations and cursors is not a batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BatchError {
    /// The batch holds more operations than [`BATCH_OPERATIONS_MOST`].
    #[error("the batch holds too many operations")]
    TooManyOperations,
    /// Two operations name the same entity, so their order inside one transaction would decide
    /// the outcome. Both positions are reported.
    #[error("operations {first} and {second} name the same entity")]
    NamedTwice {
        /// The position of the first operation to name the entity.
        first: u16,
        /// The position of the second.
        second: u16,
    },
    /// The batch holds more cursors than [`BATCH_CURSORS_MOST`].
    #[error("the batch writes too many cursors")]
    TooManyCursors,
    /// Two cursors have one key.
    #[error("two cursors have the same key")]
    CursorKeyTwice,
    /// A list of server references to assign identifiers to holds more than
    /// [`ASSIGN_MOST`](crate::bounds::ASSIGN_MOST).
    #[error("the list holds too many server references")]
    TooManyReferences,
    /// A list of identifiers to read holds more than [`READ_MOST`](crate::bounds::READ_MOST).
    #[error("the list holds too many identifiers")]
    TooManyIdentifiers,
}

/// The operations and cursors the store commits together, within its bounds, with no entity
/// named twice and no cursor key repeated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    operations: Vec<Operation>,
    cursors: Vec<(CursorKey, Cursor)>,
}

impl Batch {
    /// A batch of `operations` and `cursors`. Either may be empty.
    ///
    /// # Errors
    ///
    /// A [`BatchError`] names the first rule the lists break.
    pub fn new(
        operations: Vec<Operation>,
        cursors: Vec<(CursorKey, Cursor)>,
    ) -> Result<Self, BatchError> {
        if operations.len() > BATCH_OPERATIONS_MOST {
            return Err(BatchError::TooManyOperations);
        }
        if cursors.len() > BATCH_CURSORS_MOST {
            return Err(BatchError::TooManyCursors);
        }

        let mut seen: BTreeMap<(Kind, u64), u16> = BTreeMap::new();
        // The count is bounded above, so the positions fit the `u16` that reports them.
        for (position, operation) in (0..=u16::MAX).zip(&operations) {
            if let Some(first) = seen.insert(operation.names(), position) {
                return Err(BatchError::NamedTwice {
                    first,
                    second: position,
                });
            }
        }

        let mut keys: Vec<&CursorKey> = Vec::with_capacity(cursors.len());
        for (key, _) in &cursors {
            if keys.contains(&key) {
                return Err(BatchError::CursorKeyTwice);
            }
            keys.push(key);
        }

        Ok(Self {
            operations,
            cursors,
        })
    }

    /// The operations, in the order given.
    #[must_use]
    pub fn operations(&self) -> &[Operation] {
        &self.operations
    }

    /// The cursors, in the order given.
    #[must_use]
    pub fn cursors(&self) -> &[(CursorKey, Cursor)] {
        &self.cursors
    }

    /// Whether any operation is forced.
    pub(crate) fn forced(&self) -> bool {
        self.operations.iter().any(Operation::forced)
    }
}

#[cfg(test)]
mod tests {
    use zganda_domain::cursor::CursorScope;
    use zganda_domain::entity::AccountParts;
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::AccountName;

    use super::*;

    fn id<K>(raw: u64) -> Id<K> {
        Id::from_raw(raw).unwrap()
    }

    fn destroy_messages(count: u64) -> Vec<Operation> {
        (1..=count)
            .map(|raw| Operation::DestroyMessage(id(raw)))
            .collect()
    }

    fn account(raw: u64) -> Account {
        Account::new(AccountParts {
            id: id(raw),
            name: AccountName::typed("a").unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap()
    }

    fn cursor_pair(scope: &[u8], value: &[u8]) -> (CursorKey, Cursor) {
        (
            CursorKey::new(
                id(1),
                Service::MailStore,
                CursorScope::from_bytes(scope).unwrap(),
            ),
            Cursor::from_bytes(value).unwrap(),
        )
    }

    #[test]
    fn an_empty_batch_is_accepted() {
        let batch = Batch::new(Vec::new(), Vec::new()).unwrap();
        assert_eq!(batch.operations(), []);
        assert_eq!(batch.cursors(), []);
        assert!(!batch.forced());
    }

    #[test]
    fn the_most_operations_are_accepted_and_one_more_refused() {
        let most = u64::try_from(BATCH_OPERATIONS_MOST).unwrap();
        let batch = Batch::new(destroy_messages(most), Vec::new()).unwrap();
        assert_eq!(batch.operations().len(), BATCH_OPERATIONS_MOST);
        assert_eq!(
            Batch::new(destroy_messages(most + 1), Vec::new()),
            Err(BatchError::TooManyOperations)
        );
    }

    #[test]
    fn the_most_cursors_are_accepted_and_one_more_refused() {
        let cursors = |count: usize| -> Vec<(CursorKey, Cursor)> {
            (0..count)
                .map(|n| cursor_pair(&u32::try_from(n).unwrap().to_be_bytes(), b"state"))
                .collect()
        };
        let batch = Batch::new(Vec::new(), cursors(BATCH_CURSORS_MOST)).unwrap();
        assert_eq!(batch.cursors().len(), BATCH_CURSORS_MOST);
        assert_eq!(
            Batch::new(Vec::new(), cursors(BATCH_CURSORS_MOST + 1)),
            Err(BatchError::TooManyCursors)
        );
    }

    #[test]
    fn an_entity_named_twice_is_refused_with_both_positions() {
        let operations = vec![
            Operation::DestroyMessage(id(5)),
            Operation::DestroyThread(id(5)),
            Operation::DestroyMailbox(id(9)),
            Operation::DestroyMessage(id(5)),
        ];
        assert_eq!(
            Batch::new(operations, Vec::new()),
            Err(BatchError::NamedTwice {
                first: 0,
                second: 3
            })
        );
    }

    #[test]
    fn an_entity_put_and_destroyed_is_named_twice() {
        let operations = vec![
            Operation::PutAccount(account(2)),
            Operation::DestroyMessage(id(1)),
            Operation::DestroyAccount(id(2)),
        ];
        assert_eq!(
            Batch::new(operations, Vec::new()),
            Err(BatchError::NamedTwice {
                first: 0,
                second: 2
            })
        );
    }

    #[test]
    fn one_number_in_two_kinds_is_two_entities() {
        let operations = vec![
            Operation::DestroyMessage(id(7)),
            Operation::DestroyThread(id(7)),
            Operation::DestroyMailbox(id(7)),
            Operation::DestroyIdentity(id(7)),
            Operation::DestroyAccount(id(7)),
        ];
        drop(Batch::new(operations, Vec::new()).unwrap());
    }

    #[test]
    fn a_cursor_key_twice_is_refused() {
        let cursors = vec![cursor_pair(b"a", b"one"), cursor_pair(b"a", b"two")];
        assert_eq!(
            Batch::new(Vec::new(), cursors),
            Err(BatchError::CursorKeyTwice)
        );
        let distinct = vec![cursor_pair(b"a", b"one"), cursor_pair(b"b", b"one")];
        drop(Batch::new(Vec::new(), distinct).unwrap());
    }

    #[test]
    fn only_account_operations_are_forced() {
        let with_account = Batch::new(
            vec![
                Operation::DestroyMessage(id(1)),
                Operation::PutAccount(account(1)),
                Operation::DestroyThread(id(1)),
            ],
            Vec::new(),
        )
        .unwrap();
        assert!(with_account.forced());

        let destroy_account =
            Batch::new(vec![Operation::DestroyAccount(id(1))], Vec::new()).unwrap();
        assert!(destroy_account.forced());

        let without = Batch::new(
            vec![
                Operation::DestroyMessage(id(1)),
                Operation::DestroyMailbox(id(1)),
                Operation::DestroyThread(id(1)),
                Operation::DestroyIdentity(id(1)),
            ],
            Vec::new(),
        )
        .unwrap();
        assert!(!without.forced());
    }

    #[test]
    fn an_operation_names_its_kind_and_number() {
        assert_eq!(
            Operation::PutAccount(account(3)).names(),
            (Kind::Account, 3)
        );
        assert_eq!(Operation::DestroyThread(id(4)).names(), (Kind::Thread, 4));
    }
}
