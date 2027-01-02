// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `ZgandaWindow` (declared in `objects::window_object`): a window's two lists, why
//! either failed, its frame, and what the user can do in it.

use core::fmt;
use core::pin::Pin;

use cxx::UniquePtr;
use cxx_qt::CxxQtType as _;
use cxx_qt_lib::{QList, QString, QVariant};
use zganda_app::{Event, Folder, Frame, TreePane, ViewFailure, WindowId};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_runtime::Handle;

use super::frame::{details_code, details_of, divider_of, notice_of, place_code, place_of, tenths};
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
    /// The name of each pane's failure, empty when it has none.
    pub(super) mailboxes_code: QString,
    pub(super) messages_code: QString,
    /// Why each pane failed, if it did.
    pub(super) mailboxes_fault: Option<ViewFailure>,
    pub(super) messages_fault: Option<ViewFailure>,
    /// Whether asking again can mend the fault of each pane.
    pub(super) mailboxes_mendable: bool,
    pub(super) messages_mendable: bool,
    pub(super) reading_pane: qobject::ReadingPane,
    pub(super) tree_shown: bool,
    pub(super) details: qobject::Details,
    pub(super) tree_width: i32,
    pub(super) list_width: i32,
    /// 0 is half of the height there is.
    pub(super) list_height: i32,
    /// The notices, each as the number of its code, which `notices` gives QML.
    pub(super) notices: QList<i32>,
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
        let frame = Frame::default();
        Self {
            mailboxes: mailbox_tree_new(),
            messages: message_list_new(),
            mailboxes_failure: qobject::Failure::NoFailure,
            messages_failure: qobject::Failure::NoFailure,
            mailboxes_code: QString::default(),
            messages_code: QString::default(),
            mailboxes_fault: None,
            messages_fault: None,
            mailboxes_mendable: false,
            messages_mendable: false,
            reading_pane: place_code(frame.reading_pane),
            tree_shown: frame.tree == TreePane::Shown,
            details: details_code(frame.details),
            tree_width: tenths(Some(frame.tree_width)),
            list_width: tenths(Some(frame.list_width)),
            list_height: tenths(frame.list_height),
            notices: QList::default(),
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

    /// The notices as QML reads them.
    #[must_use]
    pub fn notices(&self) -> QVariant {
        QVariant::from(&self.notices)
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

    /// Sends where the reading pane is to be.
    pub fn place_reading_pane(&self, place: qobject::ReadingPane) {
        if let Some(chosen) = place_of(place) {
            let Sender { id, handle } = self.sender();
            handle.send(Event::ReadingPanePlaced {
                window: *id,
                place: chosen,
            });
        }
    }

    /// Sends whether the tree of mailboxes is to show.
    pub fn show_tree(&self, shown: bool) {
        let Sender { id, handle } = self.sender();
        handle.send(Event::TreeShown {
            window: *id,
            tree: if shown {
                TreePane::Shown
            } else {
                TreePane::Hidden
            },
        });
    }

    /// Sends what the details panel is to do.
    pub fn set_details(&self, details: qobject::Details) {
        if let Some(chosen) = details_of(details) {
            let Sender { id, handle } = self.sender();
            handle.send(Event::DetailsSet {
                window: *id,
                details: chosen,
            });
        }
    }

    /// Sends the size a divider gives its pane. The core holds it within the divider's bounds.
    pub fn move_divider(&self, divider: qobject::Divider, size: i32) {
        if let Some(moved) = divider_of(divider) {
            let Sender { id, handle } = self.sender();
            // A size the core's number cannot hold is taken as the nearest it can.
            let tenths = u16::try_from(size.max(0_i32)).unwrap_or(u16::MAX);
            handle.send(Event::DividerMoved {
                window: *id,
                divider: moved,
                tenths,
            });
        }
    }

    /// Sends that the failed views are wanted again.
    pub fn reconnect(&self) {
        let Sender { id, handle } = self.sender();
        handle.send(Event::ReconnectAsked(*id));
    }

    /// Tells the core that the view of the tree, or else of the list, failed, as the store does.
    ///
    /// # Panics
    ///
    /// When that pane has no view.
    #[cfg(feature = "testing")]
    pub(crate) fn fail_view(&self, tree: bool, failure: ViewFailure) {
        let view = if tree {
            self.mailboxes_view
        } else {
            self.messages_view
        };
        self.handle().send(Event::ViewFailed {
            view: view.expect("the pane has a view"),
            failure,
        });
    }

    /// Whether asking again can mend the fault of either pane.
    #[must_use]
    pub fn can_reconnect(&self) -> bool {
        self.mailboxes_mendable || self.messages_mendable
    }

    /// Asks the core for the folder of the log files, for this window.
    pub fn open_log_folder(&self) {
        let Sender { id, handle } = self.sender();
        handle.send(Event::FolderAsked {
            window: Some(*id),
            folder: Folder::Log,
        });
    }

    /// Sends that a notice was closed.
    pub fn dismiss_notice(&self, notice: qobject::Notice) {
        if let Some(closed) = notice_of(notice) {
            let Sender { id, handle } = self.sender();
            handle.send(Event::NoticeDismissed {
                window: *id,
                notice: closed,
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
