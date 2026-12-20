// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Views of one entity.

use crate::entity::{Mailbox, Message};
use crate::id::Id;

/// One entity, by its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordDefinition {
    /// A mailbox.
    Mailbox(Id<Mailbox>),
    /// A message.
    Message(Id<Message>),
}
