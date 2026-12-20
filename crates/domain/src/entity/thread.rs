// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A thread, the messages of one conversation.

use core::fmt;

use crate::entity::Account;
use crate::id::Id;

/// A thread of an account. Which messages it holds is a relation between many values, which the
/// store keeps, so the thread itself holds only its identifier and its account.
#[derive(Clone, PartialEq, Eq)]
pub struct Thread {
    id: Id<Self>,
    account: Id<Account>,
}

/// The parts a [`Thread`] is built from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadParts {
    /// The thread's identifier.
    pub id: Id<Thread>,
    /// The account the thread belongs to.
    pub account: Id<Account>,
}

impl Thread {
    /// The thread made of `parts`, which every pair of identifiers is.
    #[must_use]
    pub const fn new(parts: ThreadParts) -> Self {
        let ThreadParts { id, account } = parts;
        Self { id, account }
    }

    /// The thread's identifier.
    #[must_use]
    pub const fn id(&self) -> Id<Self> {
        self.id
    }

    /// The account the thread belongs to.
    #[must_use]
    pub const fn account(&self) -> Id<Account> {
        self.account
    }
}

impl fmt::Debug for Thread {
    /// Writes the type and the identifier only, as every entity's `Debug` does.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Thread")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}
