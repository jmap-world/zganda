// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The content of a model's row: the entity, or the fault of a stored row that could not be read.
//!
//! A damaged row stays in its model with its identifier, so that a delegate can say it is there.
//! It is not a row that is still loading, which the message list holds no content for at all.

use core::fmt;

use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_models::tree::Parented;
use zganda_runtime::view::Fetched;

/// One row of the message list.
pub struct MessageRow(pub Fetched<Message>);

/// One row of the mailbox tree.
pub struct MailboxRow(pub Fetched<Mailbox>);

/// A damaged mailbox's parent cannot be read, so it sits at the top of the tree. Its children
/// still name it, and stay under it.
impl Parented<Mailbox> for MailboxRow {
    fn parent(&self) -> Option<Id<Mailbox>> {
        self.0.as_ref().ok().and_then(Mailbox::parent)
    }
}

/// Written by hand so that it never shows a message, which is private.
impl fmt::Debug for MessageRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessageRow")
            .field("damaged", &self.0.is_err())
            .finish_non_exhaustive()
    }
}

/// Written by hand so that it never shows a mailbox, whose name is private.
impl fmt::Debug for MailboxRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailboxRow")
            .field("damaged", &self.0.is_err())
            .finish_non_exhaustive()
    }
}
