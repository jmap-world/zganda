// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the core asks a performer to do.

use zganda_domain::entity::{Account, Mailbox};
use zganda_domain::id::Id;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_domain::view::ViewDefinition;
use zganda_kit::{Operation, kind};

use crate::failure::RequestFailure;
use crate::window::WindowId;

/// Opens a view under an identifier the core chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenView {
    /// The identifier the view is to have.
    pub view: Id<ViewDefinition>,
    /// What the view shows.
    pub definition: ViewDefinition,
}

impl Operation for OpenView {
    type Kind = kind::Notify;
}

/// Closes a view the core opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseView {
    /// The view to close.
    pub view: Id<ViewDefinition>,
}

impl Operation for CloseView {
    type Kind = kind::Notify;
}

/// Shows a folder in the system's file manager.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFolder {
    /// The window it was asked for in, which is told if the folder does not open.
    pub window: Option<WindowId>,
    /// The folder to open.
    pub folder: Folder,
}

impl Operation for OpenFolder {
    type Kind = kind::Notify;
}

/// A folder the user can be shown. The core names it and never knows its path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    /// The one the log files are in.
    Log,
}

/// Asks for the accounts the store holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAccounts;

impl Operation for ListAccounts {
    type Kind = kind::Request<Result<Vec<Id<Account>>, RequestFailure>>;
}

/// Asks for the mailbox of an account that has a role, if there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindMailbox {
    /// The account to look in.
    pub account: Id<Account>,
    /// What the mailbox is for.
    pub role: MailboxRole,
}

impl Operation for FindMailbox {
    type Kind = kind::Request<Result<Option<Id<Mailbox>>, RequestFailure>>;
}
