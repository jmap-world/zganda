// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! A stored message copied with one part changed, which the benchmarks and the scenarios use to
//! make the next version of a message.

use zganda_domain::entity::{Message, MessageParts};

/// The parts `message` is made of.
fn parts_of(message: &Message) -> MessageParts {
    MessageParts {
        id: message.id(),
        account: message.account(),
        thread: message.thread(),
        mailboxes: message.mailboxes().clone(),
        keywords: message.keywords().clone(),
        size: message.size(),
        received_at: message.received_at(),
        attachments: message.attachments(),
        preview: message.preview().clone(),
        envelope: message.envelope().clone(),
    }
}

/// `message` with `change` made to its parts.
///
/// # Panics
///
/// When the changed parts are not a message.
#[must_use]
pub fn changed(message: &Message, change: impl FnOnce(&mut MessageParts)) -> Message {
    let mut parts = parts_of(message);
    change(&mut parts);
    Message::new(parts).expect("a stored message with one part changed is a message")
}
