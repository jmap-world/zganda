// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Everything that can happen to the core.

use zganda_domain::entity::{Account, Mailbox};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;

use crate::failure::{Notice, RequestFailure, ViewFailure};
use crate::frame::{Details, Divider, ReadingPane, SingleKeys, TreePane, Zoom};
use crate::operation::Folder;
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
    /// The user placed the reading pane of a window, or hid it.
    ReadingPanePlaced {
        /// The window.
        window: WindowId,
        /// Where the pane is to be.
        place: ReadingPane,
    },
    /// The user showed or hid the tree of mailboxes of a window.
    TreeShown {
        /// The window.
        window: WindowId,
        /// Whether the tree is to show.
        tree: TreePane,
    },
    /// The user opened or closed the details panel of a window, or left it to the window.
    DetailsSet {
        /// The window.
        window: WindowId,
        /// What the panel is to do.
        details: Details,
    },
    /// The user moved a divider of a window.
    DividerMoved {
        /// The window.
        window: WindowId,
        /// The divider.
        divider: Divider,
        /// The size it gives its pane, in tenths of the window's grid unit. It may be outside the
        /// divider's bounds.
        tenths: u16,
    },
    /// The user changed the text size.
    Zoomed(Zoom),
    /// The user turned the single keys on or off.
    SingleKeysSet(SingleKeys),
    /// The user asked for the failed views of a window again.
    ReconnectAsked(WindowId),
    /// The user asked to see a folder.
    FolderAsked {
        /// The window it was asked for in, if there was one.
        window: Option<WindowId>,
        /// The folder.
        folder: Folder,
    },
    /// The system did not open a folder.
    FolderNotOpened {
        /// The window it was asked for in, if there was one.
        window: Option<WindowId>,
        /// The folder.
        folder: Folder,
    },
    /// The user closed a notice of a window.
    NoticeDismissed {
        /// The window.
        window: WindowId,
        /// The notice.
        notice: Notice,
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
