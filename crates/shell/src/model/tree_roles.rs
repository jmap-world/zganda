// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The roles of a mailbox row: the numbers Qt asks `data` for, the names QML delegates read them
//! under, and each role's value for a mailbox at its place in the tree.

use cxx_qt_lib::{ItemDataRole, QByteArray};
use zganda_domain::entity::Mailbox;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_models::tree::TreeRow;

use crate::model::roles::Value;
use crate::model::row::MailboxRow;

/// The role number after `role`.
const fn after(role: i32) -> i32 {
    role.checked_add(1)
        .expect("role numbers are far below the largest int")
}

// The role numbers, from the one after `Qt::UserRole`, as the message roles are numbered.
const NAME: i32 = after(ItemDataRole::UserRole.repr);
const ROLE: i32 = after(NAME);
const DEPTH: i32 = after(ROLE);
const EXPANDED: i32 = after(DEPTH);
const HAS_CHILDREN: i32 = after(EXPANDED);
const SELECTED: i32 = after(HAS_CHILDREN);
const DAMAGED: i32 = after(SELECTED);

/// What a delegate reads of a mailbox row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum TreeRole {
    /// The mailbox's name, one level of the tree.
    Name = NAME,
    /// The text of the mailbox's role, as the server sends it; empty when it has none.
    Role = ROLE,
    /// How many mailboxes the row sits under; 0 at the top level.
    Depth = DEPTH,
    /// Whether the rows under it are shown.
    Expanded = EXPANDED,
    /// Whether any mailbox sits directly under it, shown or not.
    HasChildren = HAS_CHILDREN,
    /// Whether the mailbox is the selected one.
    Selected = SELECTED,
    /// Whether the mailbox could not be read from the store. Its name and role are then empty.
    Damaged = DAMAGED,
}

impl TreeRole {
    /// Every role, in order of number.
    pub const ALL: [Self; 7] = [
        Self::Name,
        Self::Role,
        Self::Depth,
        Self::Expanded,
        Self::HasChildren,
        Self::Selected,
        Self::Damaged,
    ];

    /// The role's number, as Qt passes it to `data`.
    #[must_use]
    pub const fn qt(self) -> i32 {
        match self {
            Self::Name => NAME,
            Self::Role => ROLE,
            Self::Depth => DEPTH,
            Self::Expanded => EXPANDED,
            Self::HasChildren => HAS_CHILDREN,
            Self::Selected => SELECTED,
            Self::Damaged => DAMAGED,
        }
    }

    /// The role numbered `number`, if any.
    #[must_use]
    pub fn from_qt(number: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.qt() == number)
    }

    /// The name a QML delegate reads the role under.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Role => "role",
            Self::Depth => "depth",
            Self::Expanded => "expanded",
            Self::HasChildren => "hasChildren",
            Self::Selected => "selected",
            Self::Damaged => "damaged",
        }
    }

    /// The role's name as Qt's `roleNames` holds it.
    #[must_use]
    pub fn qt_name(self) -> QByteArray {
        QByteArray::from(self.name())
    }

    /// The role's value for the row shown as `shown`, which `selected` says is the selected one
    /// or not. There is neither a row nor a mailbox for a row that a change is about to remove,
    /// which reads as empty until it leaves. A damaged mailbox has no name and no role, and
    /// keeps its place in the tree.
    ///
    /// # Panics
    ///
    /// When the row's depth passes Qt's `int`, which a tree of at most
    /// [`EAGER_MOST`](zganda_models::eager::EAGER_MOST) rows never reaches.
    #[must_use]
    pub fn value(self, shown: Option<(&TreeRow<Mailbox>, &MailboxRow)>, selected: bool) -> Value {
        let mailbox = shown.and_then(|(_, content)| content.0.as_ref().ok());
        match self {
            Self::Name => Value::Text(
                mailbox.map_or_else(String::new, |read| read.name().as_str().to_owned()),
            ),
            Self::Role => Value::Text(
                mailbox
                    .and_then(Mailbox::role)
                    .map_or("", MailboxRole::as_str)
                    .to_owned(),
            ),
            Self::Depth => Value::Number(shown.map_or(0_i32, |(row, _)| {
                i32::try_from(row.depth).expect("a tree of at most EAGER_MOST rows fits in an int")
            })),
            Self::Expanded => Value::Flag(shown.is_some_and(|(row, _)| row.expanded)),
            Self::HasChildren => Value::Flag(shown.is_some_and(|(row, _)| row.has_children)),
            Self::Selected => Value::Flag(selected),
            Self::Damaged => Value::Flag(shown.is_some_and(|(_, content)| content.0.is_err())),
        }
    }
}
