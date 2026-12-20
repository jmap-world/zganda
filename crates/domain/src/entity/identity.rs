// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An identity the user sends as.

use core::fmt;

use crate::address::EmailAddress;
use crate::entity::{Account, Correspondents};
use crate::id::Id;
use crate::text::DisplayName;

/// Whether the server lets the user remove an identity (RFC 8621 §6, `mayDelete`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Removal {
    /// The user may remove the identity.
    Allowed,
    /// The server refuses to remove the identity.
    Refused,
}

/// An identity of an account: the name and address the user sends as, and the correspondents a
/// message sent as it replies to and copies blindly.
#[derive(Clone, PartialEq, Eq)]
pub struct Identity {
    id: Id<Self>,
    account: Id<Account>,
    name: Option<DisplayName>,
    address: EmailAddress,
    reply_to: Correspondents,
    bcc: Correspondents,
    removal: Removal,
}

/// The parts an [`Identity`] is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityParts {
    /// The identity's identifier.
    pub id: Id<Identity>,
    /// The account the identity belongs to.
    pub account: Id<Account>,
    /// The name the user sends as, if any.
    pub name: Option<DisplayName>,
    /// The address the user sends from.
    pub address: EmailAddress,
    /// The correspondents a reply goes to.
    pub reply_to: Correspondents,
    /// The correspondents every message sent as this identity is copied to blindly.
    pub bcc: Correspondents,
    /// Whether the server lets the user remove the identity.
    pub removal: Removal,
}

impl Identity {
    /// The identity made of `parts`, which every set of valid parts is: the parts do not
    /// constrain one another.
    #[must_use]
    pub fn new(parts: IdentityParts) -> Self {
        let IdentityParts {
            id,
            account,
            name,
            address,
            reply_to,
            bcc,
            removal,
        } = parts;
        Self {
            id,
            account,
            name,
            address,
            reply_to,
            bcc,
            removal,
        }
    }

    /// The identity's identifier.
    #[must_use]
    pub const fn id(&self) -> Id<Self> {
        self.id
    }

    /// The account the identity belongs to.
    #[must_use]
    pub const fn account(&self) -> Id<Account> {
        self.account
    }

    /// The name the user sends as, if any.
    #[must_use]
    pub const fn name(&self) -> Option<&DisplayName> {
        self.name.as_ref()
    }

    /// The address the user sends from.
    #[must_use]
    pub const fn address(&self) -> &EmailAddress {
        &self.address
    }

    /// The correspondents a reply goes to.
    #[must_use]
    pub const fn reply_to(&self) -> &Correspondents {
        &self.reply_to
    }

    /// The correspondents every message sent as this identity is copied to blindly.
    #[must_use]
    pub const fn bcc(&self) -> &Correspondents {
        &self.bcc
    }

    /// Whether the server lets the user remove the identity.
    #[must_use]
    pub const fn removal(&self) -> Removal {
        self.removal
    }
}

impl fmt::Debug for Identity {
    /// Writes the type and the identifier only, since the name and the address are private
    /// content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Identity")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identity_keeps_its_name() {
        let name = DisplayName::typed("Alice").unwrap();
        let identity = Identity::new(IdentityParts {
            id: Id::from_raw(1).unwrap(),
            account: Id::from_raw(2).unwrap(),
            name: Some(name.clone()),
            address: EmailAddress::typed("alice@example.com").unwrap(),
            reply_to: Correspondents::new(Vec::new()).unwrap(),
            bcc: Correspondents::new(Vec::new()).unwrap(),
            removal: Removal::Allowed,
        });
        assert_eq!(identity.name(), Some(&name), "the name it was built with");
    }
}
