// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What joins the objects to the running program: what the core's thread and the views send, and
//! the handle that sends the core events and asks for rows.
//!
//! The core's thread puts everything for the GUI thread in one channel, in the order it was made.
//! The channel has no bound, as the core's thread must not wait for the GUI thread; it makes a few
//! items for each event it takes, and events come at the speed of a user.
//!
//! The runtime starts before there is an object to drain a channel, so each channel's `Wake` is
//! set later, by the GUI thread, which then drains once for what arrived before.

use core::cell::Cell;
use core::fmt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::Duration;

use zganda_app::{Change, Folder, WindowId};
use zganda_domain::diff::AggregateDiff;
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_models::delivery::{DELIVERY_BOUND, Deliverer, Inbox, Unbounded, delivery, unbounded};
use zganda_models::port::{Request, RequestSink};
use zganda_runtime::view::{Discard, EagerSent, ListSent, Outlet, RecordSent, RowIds};
use zganda_runtime::{Handle, Runtime, Shell, StartError};

use crate::open::log_folder_of;

/// The name of the thread that stops the runtime.
const STOP_THREAD_NAME: &str = "zganda-stop";

/// What a sender calls when it finds no drain queued, once the GUI thread has set it.
///
/// Neither side waits for the other: `get` is one atomic load, and the cell is set once, by the GUI
/// thread. No drain is lost either. A sender raises its channel's flag and then reads the cell; the
/// GUI thread sets the cell and then drains, which clears the flag first. Both act on the flag with
/// a read-modify-write, so either the sender sees the cell set, or the drain sees what was sent.
#[derive(Clone, Default)]
struct Wake(Arc<OnceLock<Box<dyn Fn() + Send + Sync>>>);

impl Wake {
    /// Queues a drain, if there is an object to drain yet.
    fn call(&self) {
        if let Some(wake) = self.0.get() {
            wake();
        }
    }

    /// Has every later send that finds no drain queued call `wake`. The caller drains once after.
    fn set(&self, wake: impl Fn() + Send + Sync + 'static) {
        assert!(
            self.0.set(Box::new(wake)).is_ok(),
            "a channel is joined to one object"
        );
    }
}

/// What the core's thread sends the GUI thread.
pub(crate) enum ToGui {
    /// What changed in the view model.
    Changes(Vec<Change>),
    /// The receiving end of a message list, sent before the change that names its view.
    Messages(Id<ViewDefinition>, ViewEnd<ListSent<Message>>),
    /// The receiving end of a mailbox list, sent before the change that names its view.
    Mailboxes(Id<ViewDefinition>, ViewEnd<EagerSent<Mailbox>>),
    /// A folder to open, which is at `path`, for a window or for none.
    OpenFolder {
        window: Option<WindowId>,
        folder: Folder,
        path: PathBuf,
    },
}

/// The receiving end of one view.
pub(crate) struct ViewEnd<T> {
    inbox: Inbox<T>,
    wake: Wake,
}

impl<T> ViewEnd<T> {
    /// The view's inbox, whose sender calls `wake` from now on. The caller drains it once.
    pub(crate) fn join(self, wake: impl Fn() + Send + Sync + 'static) -> Inbox<T> {
        self.wake.set(wake);
        self.inbox
    }
}

/// A new view's two ends.
fn view_ends<T: Send>() -> (ViewOutlet<T>, ViewEnd<T>) {
    let (deliverer, inbox) = delivery(DELIVERY_BOUND);
    let wake = Wake::default();
    (
        ViewOutlet {
            deliverer,
            wake: wake.clone(),
        },
        ViewEnd { inbox, wake },
    )
}

/// A view's receiving end with no sender, for a test that makes up a change.
#[cfg(feature = "testing")]
pub(crate) fn silent_end<T: Send>() -> ViewEnd<T> {
    let (_outlet, end) = view_ends();
    end
}

/// The sending end of one view. Once its receiving end is gone it takes everything.
struct ViewOutlet<T> {
    deliverer: Deliverer<T>,
    wake: Wake,
}

impl<T: Send> Outlet<T> for ViewOutlet<T> {
    fn offer(&mut self, item: T) -> Result<(), T> {
        self.deliverer.try_send(item, || self.wake.call())
    }
}

/// What the core's thread calls.
struct QtShell {
    sender: Unbounded<ToGui>,
    wake: Wake,
}

impl QtShell {
    fn send(&self, item: ToGui) {
        self.sender.send(item, || self.wake.call());
    }
}

impl Shell for QtShell {
    fn changes(&mut self, changes: Vec<Change>) {
        self.send(ToGui::Changes(changes));
    }

    fn messages(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<ListSent<Message>>> {
        let (outlet, end) = view_ends();
        self.send(ToGui::Messages(view, end));
        Box::new(outlet)
    }

    fn mailboxes(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<EagerSent<Mailbox>>> {
        let (outlet, end) = view_ends();
        self.send(ToGui::Mailboxes(view, end));
        Box::new(outlet)
    }

    /// Nothing the core shows can name such a view yet, so its items have no reader.
    fn mailbox(&mut self, _view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Mailbox>>> {
        Box::new(Discard)
    }

    /// Nothing the core shows can name such a view yet, so its items have no reader.
    fn message(&mut self, _view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Message>>> {
        Box::new(Discard)
    }

    /// Nothing the core shows can name such a view yet, so its items have no reader.
    fn count(&mut self, _view: Id<ViewDefinition>) -> Box<dyn Outlet<AggregateDiff>> {
        Box::new(Discard)
    }

    /// The desktop is asked on the GUI thread, which Qt's desktop services need.
    fn open_folder(&mut self, window: Option<WindowId>, folder: Folder, path: &Path) {
        self.send(ToGui::OpenFolder {
            window,
            folder,
            path: path.to_owned(),
        });
    }
}

/// The GUI thread's side of the running program, for the root object.
pub struct Session {
    pub(crate) handle: Handle,
    pub(crate) inbox: Inbox<ToGui>,
    /// The folder of the log files, if there was one when the program started.
    pub(crate) log_folder: Option<PathBuf>,
    wake: Wake,
}

impl Session {
    /// Has each send that finds no drain queued call `wake`. The caller drains once after.
    pub(crate) fn join(&self, wake: impl Fn() + Send + Sync + 'static) {
        self.wake.set(wake);
    }
}

/// Written by hand, as what the inbox holds is not shown.
impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session").finish_non_exhaustive()
    }
}

/// Opens the store in `directory` and runs the core on it. The session is for [`put`].
///
/// # Errors
///
/// As [`zganda_runtime::start`]. Nothing is left running after an error.
pub fn start(directory: &Path) -> Result<(Runtime, Session), StartError> {
    let (sender, inbox) = unbounded();
    let wake = Wake::default();
    let shell = QtShell {
        sender,
        wake: wake.clone(),
    };
    let runtime = zganda_runtime::start(directory, Box::new(shell))?;
    let handle = runtime.handle();
    Ok((
        runtime,
        Session {
            handle,
            inbox,
            log_folder: log_folder_of(directory),
            wake,
        },
    ))
}

/// Stops `runtime` and returns whether it stopped within `bound`.
///
/// The runtime waits for its threads without a limit, so a thread of its own stops it. Past the
/// bound that thread is left to end with the process: every commit is in the store's log already.
#[must_use]
pub fn stop(runtime: Runtime, bound: Duration) -> bool {
    let (sender, stopped) = mpsc::channel();
    let started = thread::Builder::new()
        .name(STOP_THREAD_NAME.to_owned())
        .spawn(move || {
            runtime.stop();
            // Past the bound nobody waits for the word.
            sender.send(()).unwrap_or_default();
        });
    // A thread that could not start dropped the closure and the runtime in it, which ended it.
    started.is_err() || stopped.recv_timeout(bound).is_ok()
}

thread_local! {
    /// The session the next root object takes. QML creates that object, so it cannot be handed
    /// over as an argument.
    static WAITING: Cell<Option<Session>> = const { Cell::new(None) };
}

/// Leaves `session` for the root object that QML creates next on this thread, in place of any
/// that none took.
pub fn put(session: Session) {
    WAITING.set(Some(session));
}

/// The session left on this thread, if no root object has taken it.
pub(crate) fn take() -> Option<Session> {
    WAITING.take()
}

/// Where a message list asks for rows: the store's view it is attached to.
pub(crate) struct ViewRequests {
    pub(crate) handle: Handle,
    pub(crate) view: Id<ViewDefinition>,
}

impl RequestSink<Message> for ViewRequests {
    fn offer(&self, request: Request<Message>) -> Result<(), Request<Message>> {
        // A test build checks the two bounds against each other, in `testing::session`.
        let ids = RowIds::new(request.ids().to_vec())
            .expect("a list asks for no more rows at once than one read returns");
        self.handle.rows(self.view, ids).map_err(|_ids| request)
    }
}
