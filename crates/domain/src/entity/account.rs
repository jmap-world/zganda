// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An account on a server.

use core::fmt;

use crate::id::Id;
use crate::problems::Problems;
use crate::service::Services;
use crate::text::AccountName;

/// An account on a server: its name and the services it binds, of which there is at least one.
#[derive(Clone, PartialEq, Eq)]
pub struct Account {
    id: Id<Self>,
    name: AccountName,
    services: Services,
}

/// The parts an [`Account`] is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountParts {
    /// The account's identifier.
    pub id: Id<Account>,
    /// The account's name.
    pub name: AccountName,
    /// The services the account binds.
    pub services: Services,
}

/// Why parts are not an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum AccountError {
    /// The account binds no service, so there is nothing it can be used for.
    #[error("an account binds at least one service")]
    NoService,
}

impl Account {
    /// The account made of `parts`.
    ///
    /// # Errors
    ///
    /// [`AccountError::NoService`] when the set of services is empty.
    pub fn new(parts: AccountParts) -> Result<Self, Problems<AccountError>> {
        let AccountParts { id, name, services } = parts;
        if services.is_empty() {
            return Err(Problems::from(AccountError::NoService));
        }
        Ok(Self { id, name, services })
    }

    /// The account's identifier.
    #[must_use]
    pub const fn id(&self) -> Id<Self> {
        self.id
    }

    /// The account's name.
    #[must_use]
    pub const fn name(&self) -> &AccountName {
        &self.name
    }

    /// The services the account binds, never none.
    #[must_use]
    pub const fn services(&self) -> Services {
        self.services
    }
}

impl fmt::Debug for Account {
    /// Writes the type and the identifier only, since the name is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::Service;

    fn parts(services: Services) -> AccountParts {
        AccountParts {
            id: Id::from_raw(1).unwrap(),
            name: AccountName::typed("work").unwrap(),
            services,
        }
    }

    #[test]
    fn an_account_needs_a_service() {
        assert_eq!(
            Account::new(parts(Services::empty())),
            Err(Problems::from(AccountError::NoService)),
            "an account with no service is refused",
        );
        let account = Account::new(parts(Services::only(Service::Submission))).unwrap();
        assert_eq!(
            account.services(),
            Services::only(Service::Submission),
            "one service is enough"
        );
        assert_eq!(account.name().as_str(), "work", "the name is kept");
    }
}
