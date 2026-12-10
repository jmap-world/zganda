// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
