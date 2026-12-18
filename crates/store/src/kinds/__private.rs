// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The seal of the store's kind traits, which other crates must not implement.
//!
//! The seal holds by convention only, as the domain's does: a crate outside this one can name
//! it, and must not implement it. It is public, and hidden from the documentation, because a
//! trait that is private, or public inside a private module, cannot be a supertrait of a public
//! trait without the `unnameable_types` or the `private_bounds` lint firing.

use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};

use super::SyncedKind;

/// Implemented by each entity the store keeps, and by nothing else.
pub trait Stored {}

/// Implemented by each entity whose identifiers carry a server reference, and by nothing else.
pub trait Synced: Stored {
    /// The entity's kind, among those whose identifiers carry a server reference, so that a
    /// request for references can name no other kind.
    const SYNCED_KIND: SyncedKind;
}

impl Stored for Account {}
impl Stored for Mailbox {}
impl Stored for Thread {}
impl Stored for Message {}
impl Stored for Identity {}

impl Synced for Mailbox {
    const SYNCED_KIND: SyncedKind = SyncedKind::Mailbox;
}

impl Synced for Thread {
    const SYNCED_KIND: SyncedKind = SyncedKind::Thread;
}

impl Synced for Message {
    const SYNCED_KIND: SyncedKind = SyncedKind::Message;
}

impl Synced for Identity {
    const SYNCED_KIND: SyncedKind = SyncedKind::Identity;
}
