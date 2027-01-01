// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `ZgandaWindow` (declared in `objects::window_object`): a window's two lists, why
//! either failed, and the two things the user can do in it.

use core::fmt;
use core::pin::Pin;

use cxx::UniquePtr;
use cxx_qt::CxxQtType as _;
use zganda_app::{Event, WindowId};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_runtime::Handle;

use super::pinned::pinned;
use super::window_object::qobject;
use crate::model::mailbox_tree_model::qobject::{MailboxTreeModel, mailbox_tree_new};
use crate::model::message_list_model::qobject::{MessageListModel, message_list_new};

/// The Rust side of `ZgandaWindow`. The failures are visible to the bridge beside this module,
/// whose generated getters read them.
pub struct Window {
    mailboxes: UniquePtr<MailboxTreeModel>,
    messages: UniquePtr<MessageListModel>,
    pub(super) mailboxes_failure: qobject::Failure,
    pub(super) messages_failure: qobject::Failure,
    /// The view the tree is attached to.
    pub(super) mailboxes_view: Option<Id<ViewDefinition>>,
    /// The view the list is attached to.
    pub(super) messages_view: Option<Id<ViewDefinition>>,
    /// Who the window is to the core; `None` only until [`open`] returns.
    sender: Option<Sender>,
}

/// What a window sends its events with.
struct Sender {
    id: WindowId,
    handle: Handle,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            mailboxes: mailbox_tree_new(),
            messages: message_list_new(),
            mailboxes_failure: qobject::Failure::NoFailure,
            messages_failure: qobject::Failure::NoFailure,
            mailboxes_view: None,
            messages_view: None,
            sender: None,
        }
    }
}

/// Written by hand, as the models are not shown.
impl fmt::Debug for Window {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Window")
            .field("id", &self.sender.as_ref().map(|sender| sender.id))
            .field("mailboxes_view", &self.mailboxes_view)
            .field("messages_view", &self.messages_view)
            .finish_non_exhaustive()
    }
}

/// The object of the window `id`, which shows nothing yet and sends its events through `handle`.
pub(super) fn open(id: WindowId, handle: Handle) -> UniquePtr<qobject::ZgandaWindow> {
    let mut window = qobject::window_new();
    window.pin_mut().rust_mut().sender = Some(Sender { id, handle });
    window
}

impl qobject::ZgandaWindow {
    /// The mailbox tree.
    #[must_use]
    pub fn mailboxes_model(&self) -> *mut MailboxTreeModel {
        self.mailboxes.as_mut_ptr()
    }

    /// The message list.
    #[must_use]
    pub fn messages_model(&self) -> *mut MessageListModel {
        self.messages.as_mut_ptr()
    }

    /// Who the window is to the core.
    fn sender(&self) -> &Sender {
        self.sender
            .as_ref()
            .expect("a window is made with its identifier")
    }

    /// The handle the window was made with.
    pub(super) fn handle(&self) -> Handle {
        self.sender().handle.clone()
    }

    /// Sends that the mailbox at the row `row` of the tree was chosen, if the tree shows one there.
    pub fn select_mailbox(&self, row: i32) {
        if let Some(mailbox) = self.mailboxes.mailbox_at(row) {
            let Sender { id, handle } = self.sender();
            #[cfg(feature = "testing")]
            crate::testing::measure::hop_asked();
            handle.send(Event::MailboxSelected {
                window: *id,
                mailbox,
            });
        }
    }

    /// Sends that the window was closed.
    pub fn close(&self) {
        let Sender { id, handle } = self.sender();
        handle.send(Event::WindowClosed(*id));
    }

    /// Empties both lists and lets go of their views.
    pub(super) fn detach(self: Pin<&mut Self>) {
        // SAFETY: the window owns both models, and no other reference to either is used here.
        let (tree, list) = unsafe {
            (
                pinned(self.mailboxes_model()),
                pinned(self.messages_model()),
            )
        };
        tree.detach();
        list.detach();
    }

    /// The mailbox tree, for a test to read.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn mailbox_tree(&self) -> &MailboxTreeModel {
        &self.mailboxes
    }

    /// The message list, for a test to read.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn message_list(&self) -> &MessageListModel {
        &self.messages
    }
}
