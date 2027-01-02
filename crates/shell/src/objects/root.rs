// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `ZgandaRoot` (declared in `objects::root_object`): the phase, the model of windows,
//! and the drain of what the core's thread sends.

use core::fmt;
use core::pin::Pin;
use std::collections::BTreeMap;

use cxx::UniquePtr;
use cxx_qt::{CxxQtType as _, Threading as _};
use cxx_qt_lib::QString;
use zganda_app::{Event, Folder, SingleKeys, TextSize, Zoom};
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_models::delivery::{DRAIN_SLICE, Drained};
use zganda_runtime::Handle;
use zganda_runtime::view::{EagerSent, ListSent};

use super::apply::apply;
use super::root_object::qobject;
use super::session::{self, Session, ToGui, ViewEnd};
use super::windows_model::qobject::{WindowsModel, windows_new};
use crate::model::queued::queue;
use crate::open;
use crate::write::write_if_differs;

/// The Rust side of `ZgandaRoot`. The phase and the failure are visible to the bridge beside
/// this module, whose generated getters read them.
pub struct Root {
    pub(super) phase: qobject::Phase,
    pub(super) failure_code: qobject::StartFailure,
    /// The name of the failure's code, empty when there is none.
    pub(super) failure_name: QString,
    /// The size of the text in percent of the system's.
    pub(super) text_size: i32,
    pub(super) single_keys: bool,
    /// Whether the folder of the log files, asked for by no window, was not opened.
    pub(super) log_folder_refused: bool,
    windows: UniquePtr<WindowsModel>,
    /// The running program; `None` only before the object is initialised.
    session: Option<Session>,
    /// The receiving ends no model is attached to yet.
    pub(super) ends: Ends,
}

/// Receiving ends, each under the identifier of its view.
#[derive(Default)]
pub(super) struct Ends {
    pub(super) mailboxes: BTreeMap<Id<ViewDefinition>, ViewEnd<EagerSent<Mailbox>>>,
    pub(super) messages: BTreeMap<Id<ViewDefinition>, ViewEnd<ListSent<Message>>>,
}

impl Default for Root {
    fn default() -> Self {
        Self {
            phase: qobject::Phase::Starting,
            failure_code: qobject::StartFailure::NoFailure,
            failure_name: QString::default(),
            text_size: i32::from(TextSize::default().percent()),
            single_keys: SingleKeys::default() == SingleKeys::On,
            log_folder_refused: false,
            windows: windows_new(),
            session: None,
            ends: Ends::default(),
        }
    }
}

/// Written by hand, as the receiving ends are not shown.
impl fmt::Debug for Root {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Root")
            .field("phase", &self.phase.repr)
            .field("failure_name", &self.failure_name)
            .field("session", &self.session)
            .finish_non_exhaustive()
    }
}

impl cxx_qt::Initialize for qobject::ZgandaRoot {
    /// Takes the running program and shows what it has sent so far, so that QML finds the objects
    /// as they are and not as they start.
    fn initialize(mut self: Pin<&mut Self>) {
        let session =
            session::take().expect("the runtime is started before the window's QML is loaded");
        let thread = self.qt_thread();
        session.join(move || queue(&thread, Self::drain));
        self.as_mut().rust_mut().session = Some(session);
        self.drain();
    }
}

impl qobject::ZgandaRoot {
    /// The model of windows.
    #[must_use]
    pub fn windows_model(&self) -> *mut WindowsModel {
        self.windows.as_mut_ptr()
    }

    /// The model of windows, for a test to read.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn window_list(&self) -> &WindowsModel {
        &self.windows
    }

    /// Has the receiving end of a mailbox list for `view` arrive, as the shell sends it before
    /// the change that names the view. Nothing is ever delivered to it.
    #[cfg(feature = "testing")]
    pub fn expect_mailboxes(self: Pin<&mut Self>, view: Id<ViewDefinition>) {
        drop(
            self.rust_mut()
                .ends
                .mailboxes
                .insert(view, session::silent_end()),
        );
    }

    /// The folder of the log files, empty when there is none.
    #[must_use]
    pub fn log_folder(&self) -> QString {
        open::shown(self.session().log_folder.as_deref())
    }

    /// Asks the core for the folder of the log files.
    pub fn open_log_folder(&self) {
        self.session().handle.send(Event::FolderAsked {
            window: None,
            folder: Folder::Log,
        });
    }

    /// The user has seen that the folder was not opened.
    pub fn dismiss_log_folder_refusal(self: Pin<&mut Self>) {
        self.set_log_folder_refused(false);
    }

    fn set_log_folder_refused(mut self: Pin<&mut Self>, refused: bool) {
        if write_if_differs(&mut self.as_mut().rust_mut().log_folder_refused, refused) {
            self.log_folder_refused_changed();
        }
    }

    /// Asks for the next larger text.
    pub fn zoom_in(&self) {
        self.session().handle.send(Event::Zoomed(Zoom::In));
    }

    /// Asks for the next smaller text.
    pub fn zoom_out(&self) {
        self.session().handle.send(Event::Zoomed(Zoom::Out));
    }

    /// Asks for the system's size of text.
    pub fn reset_zoom(&self) {
        self.session().handle.send(Event::Zoomed(Zoom::Reset));
    }

    /// Sends whether a key pressed alone is to be a shortcut.
    pub fn set_single_keys(&self, on: bool) {
        let keys = if on { SingleKeys::On } else { SingleKeys::Off };
        self.session().handle.send(Event::SingleKeysSet(keys));
    }

    /// Asks for one more window.
    pub fn request_window(&self) {
        self.session().handle.send(Event::WindowRequested);
    }

    /// The program's handle.
    pub(super) fn handle(&self) -> Handle {
        self.session().handle.clone()
    }

    /// The running program.
    fn session(&self) -> &Session {
        self.session
            .as_ref()
            .expect("the root has its session once initialised")
    }

    /// Takes at most [`DRAIN_SLICE`] items, then queues itself again if more may wait, so that
    /// input and painting take their turn.
    fn drain(mut self: Pin<&mut Self>) {
        let mut taken = Vec::with_capacity(DRAIN_SLICE);
        let drained = self.session.as_ref().map_or(Drained::Empty, |session| {
            session.inbox.drain(DRAIN_SLICE, |item| taken.push(item))
        });
        for item in taken {
            match item {
                ToGui::Changes(changes) => {
                    apply(self.as_mut(), changes);
                    // Each pane took the end of the view it names. What is left belongs to views
                    // the core closed before it showed them.
                    self.as_mut().rust_mut().ends = Ends::default();
                }
                ToGui::Messages(view, end) => {
                    drop(self.as_mut().rust_mut().ends.messages.insert(view, end));
                }
                ToGui::Mailboxes(view, end) => {
                    drop(self.as_mut().rust_mut().ends.mailboxes.insert(view, end));
                }
                ToGui::OpenFolder {
                    window,
                    folder,
                    path,
                } => {
                    let handle = self.handle();
                    let opened = open::requested(window, folder, &path, |event| handle.send(event));
                    // A window's refusal comes back from the core as its notice. The one with no
                    // window is this object's to say.
                    if window.is_none() {
                        self.as_mut().set_log_folder_refused(!opened);
                    }
                }
            }
        }
        if matches!(drained, Drained::More) {
            queue(&self.qt_thread(), Self::drain);
        }
    }
}
