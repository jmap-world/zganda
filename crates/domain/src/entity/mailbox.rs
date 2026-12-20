// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A mailbox, which holds messages.

use core::fmt;

use crate::entity::Account;
use crate::id::Id;
use crate::mailbox_right::MailboxRights;
use crate::mailbox_role::MailboxRole;
use crate::number::SortOrder;
use crate::problems::Problems;
use crate::text::MailboxName;

/// Whether the user has subscribed to a mailbox (RFC 8621 §2, `isSubscribed`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subscription {
    /// The user has subscribed to the mailbox.
    Subscribed,
    /// The user has not subscribed to the mailbox.
    Unsubscribed,
}

/// A mailbox of an account: one level of the account's mailbox tree, which is never its own
/// parent.
#[derive(Clone, PartialEq, Eq)]
pub struct Mailbox {
    id: Id<Self>,
    account: Id<Account>,
    parent: Option<Id<Self>>,
    name: MailboxName,
    role: Option<MailboxRole>,
    sort_order: SortOrder,
    rights: MailboxRights,
    subscription: Subscription,
}

/// The parts a [`Mailbox`] is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailboxParts {
    /// The mailbox's identifier.
    pub id: Id<Mailbox>,
    /// The account the mailbox belongs to.
    pub account: Id<Account>,
    /// The mailbox's parent, or `None` at the top of the tree.
    pub parent: Option<Id<Mailbox>>,
    /// The mailbox's name, one level of the tree.
    pub name: MailboxName,
    /// The mailbox's role, if it has one.
    pub role: Option<MailboxRole>,
    /// The mailbox's place in the server's order.
    pub sort_order: SortOrder,
    /// The rights the user has on the mailbox.
    pub rights: MailboxRights,
    /// Whether the user has subscribed to the mailbox.
    pub subscription: Subscription,
}

/// Why parts are not a mailbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum MailboxError {
    /// The mailbox names itself as its parent, which would make a cycle of one.
    #[error("a mailbox is never its own parent")]
    OwnParent,
}

impl Mailbox {
    /// The mailbox made of `parts`.
    ///
    /// Only what the parts alone show is checked: whether the parent exists, and whether the tree
    /// has a longer cycle, depend on the other mailboxes.
    ///
    /// # Errors
    ///
    /// [`MailboxError::OwnParent`] when the parent is the mailbox itself.
    pub fn new(parts: MailboxParts) -> Result<Self, Problems<MailboxError>> {
        let MailboxParts {
            id,
            account,
            parent,
            name,
            role,
            sort_order,
            rights,
            subscription,
        } = parts;
        if parent == Some(id) {
            return Err(Problems::from(MailboxError::OwnParent));
        }
        Ok(Self {
            id,
            account,
            parent,
            name,
            role,
            sort_order,
            rights,
            subscription,
        })
    }

    /// The mailbox's identifier.
    #[must_use]
    pub const fn id(&self) -> Id<Self> {
        self.id
    }

    /// The account the mailbox belongs to.
    #[must_use]
    pub const fn account(&self) -> Id<Account> {
        self.account
    }

    /// The mailbox's parent, or `None` at the top of the tree; never the mailbox itself.
    #[must_use]
    pub const fn parent(&self) -> Option<Id<Self>> {
        self.parent
    }

    /// The mailbox's name, one level of the tree.
    #[must_use]
    pub const fn name(&self) -> &MailboxName {
        &self.name
    }

    /// The mailbox's role, if it has one.
    #[must_use]
    pub const fn role(&self) -> Option<&MailboxRole> {
        self.role.as_ref()
    }

    /// The mailbox's place in the server's order.
    #[must_use]
    pub const fn sort_order(&self) -> SortOrder {
        self.sort_order
    }

    /// The rights the user has on the mailbox.
    #[must_use]
    pub const fn rights(&self) -> MailboxRights {
        self.rights
    }

    /// Whether the user has subscribed to the mailbox.
    #[must_use]
    pub const fn subscription(&self) -> Subscription {
        self.subscription
    }
}

impl fmt::Debug for Mailbox {
    /// Writes the type and the identifier only, since the name is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mailbox")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(id: u64, parent: Option<u64>) -> MailboxParts {
        MailboxParts {
            id: Id::from_raw(id).unwrap(),
            account: Id::from_raw(1).unwrap(),
            parent: parent.map(|raw| Id::from_raw(raw).unwrap()),
            name: MailboxName::typed("Inbox").unwrap(),
            role: Some(MailboxRole::typed("inbox").unwrap()),
            sort_order: SortOrder::new(0),
            rights: MailboxRights::empty(),
            subscription: Subscription::Unsubscribed,
        }
    }

    #[test]
    fn a_mailbox_cannot_be_its_own_parent() {
        assert_eq!(
            Mailbox::new(parts(7, Some(7))),
            Err(Problems::from(MailboxError::OwnParent)),
            "a mailbox that is its own parent is refused",
        );
        let child = Mailbox::new(parts(7, Some(8))).unwrap();
        assert_eq!(
            child.parent(),
            Some(Id::from_raw(8).unwrap()),
            "another parent is kept"
        );
        let top = Mailbox::new(parts(7, None)).unwrap();
        assert_eq!(top.parent(), None, "a mailbox at the top has no parent");
        assert_eq!(
            top.subscription(),
            Subscription::Unsubscribed,
            "the subscription is kept"
        );
    }

    #[test]
    fn a_mailbox_keeps_its_role() {
        assert_eq!(
            Mailbox::new(parts(7, None)).unwrap().role(),
            Some(&MailboxRole::typed("inbox").unwrap()),
            "the role it was built with",
        );
        let plain = Mailbox::new(MailboxParts {
            role: None,
            ..parts(7, None)
        })
        .unwrap();
        assert_eq!(plain.role(), None, "no role");
    }
}
