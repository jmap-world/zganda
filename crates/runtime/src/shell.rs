// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a front end gives the runtime.

use std::path::Path;

use zganda_app::{Change, Folder, WindowId};
use zganda_domain::diff::AggregateDiff;
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;

use crate::view::{EagerSent, ListSent, Outlet, RecordSent};

/// What only a front end can do for the core.
///
/// Every method is called on the core's thread and returns without waiting. The thread drops the
/// shell when it ends, so a shell must not own the [`Runtime`](crate::Runtime), whose end waits for
/// that thread.
///
/// A shell is asked for the outlet of a view before it is given the change that names the view. It
/// is asked once for each view the core opens, also for one that the store then refuses to open.
pub trait Shell: Send {
    /// Takes what changed in the view model, in order. The first changes are from the view model
    /// of a program that is starting and has no window.
    fn changes(&mut self, changes: Vec<Change>);

    /// Where the items of the message list `view` go.
    fn messages(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<ListSent<Message>>>;

    /// Where the items of the mailbox list `view` go.
    fn mailboxes(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<EagerSent<Mailbox>>>;

    /// Where the items of the mailbox record `view` go.
    fn mailbox(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Mailbox>>>;

    /// Where the items of the message record `view` go.
    fn message(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Message>>>;

    /// Where the items of the figure `view` go.
    fn count(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<AggregateDiff>>;

    /// Opens `folder`, which is at `path`, for the window `window` or for none. There may be no
    /// folder at `path`. A shell that does not open it for a window sends
    /// [`Event::FolderNotOpened`](zganda_app::Event::FolderNotOpened) with that window and folder
    /// through its [`Handle`](crate::Handle). With no window the core has no place for the refusal,
    /// and the shell shows it itself.
    fn open_folder(&mut self, window: Option<WindowId>, folder: Folder, path: &Path);
}
