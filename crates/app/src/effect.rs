// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Every operation the core can ask for, as one type.

use zganda_kit::Request;

use crate::operation::{CloseView, FindMailbox, ListAccounts, OpenFolder, OpenView};

/// One operation asked for, with its identifier where a reply is expected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// A view to open.
    OpenView(OpenView),
    /// A view to close.
    CloseView(CloseView),
    /// A folder to show to the user.
    OpenFolder(OpenFolder),
    /// The accounts, to be listed.
    ListAccounts(Request<ListAccounts>),
    /// A mailbox, to be found.
    FindMailbox(Request<FindMailbox>),
}

impl From<OpenView> for Effect {
    fn from(operation: OpenView) -> Self {
        Self::OpenView(operation)
    }
}

impl From<CloseView> for Effect {
    fn from(operation: CloseView) -> Self {
        Self::CloseView(operation)
    }
}

impl From<OpenFolder> for Effect {
    fn from(operation: OpenFolder) -> Self {
        Self::OpenFolder(operation)
    }
}

impl From<Request<ListAccounts>> for Effect {
    fn from(request: Request<ListAccounts>) -> Self {
        Self::ListAccounts(request)
    }
}

impl From<Request<FindMailbox>> for Effect {
    fn from(request: Request<FindMailbox>) -> Self {
        Self::FindMailbox(request)
    }
}
