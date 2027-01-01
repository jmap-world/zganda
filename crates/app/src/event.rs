// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Everything that can happen to the core.

use zganda_domain::entity::{Account, Mailbox};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;

use crate::failure::{RequestFailure, ViewFailure};
use crate::window::WindowId;

/// Something that happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The services are up.
    Started,
    /// The user asked for a window.
    WindowRequested,
    /// The user closed a window.
    WindowClosed(WindowId),
    /// The user chose a mailbox in a window.
    MailboxSelected {
        /// The window it was chosen in.
        window: WindowId,
        /// The chosen mailbox.
        mailbox: Id<Mailbox>,
    },
    /// A view could not open, or ended.
    ViewFailed {
        /// The view.
        view: Id<ViewDefinition>,
        /// Why.
        failure: ViewFailure,
    },
    /// What only a reply raises; a shell cannot build its content.
    Replied(Replied),
}

/// The answer to a request, which only the core can build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replied(pub(crate) Answer);

/// What each request was answered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Answer {
    /// The accounts the store holds.
    Accounts(Result<Vec<Id<Account>>, RequestFailure>),
    /// The inbox of the first account, if it has one.
    Inbox(Result<Option<Id<Mailbox>>, RequestFailure>),
}
