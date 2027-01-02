// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A shell that records what it is given, and the test's side of it.
//!
//! Every change and every outlet goes into one channel, in the order the core's thread gives
//! them, and each outlet sends the items of its view into a channel of its own. A test waits on
//! what arrives, never on the clock.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::Duration;

use zganda_app::{Change, Folder, Phase, WindowChange, WindowId, WindowView};
use zganda_domain::diff::AggregateDiff;
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_runtime::Shell;
use zganda_runtime::view::{EagerSent, ListSent, Outlet, RecordSent};

/// The longest wait for the core or the store, less than the limit of a test, so that a wait that
/// fails says what it waited for.
pub(super) const BOUND: Duration = Duration::from_secs(4);

/// The kind of outlet the shell was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Messages,
    Mailboxes,
    Mailbox,
    Message,
    Count,
}

/// What an outlet was offered.
#[derive(Debug)]
pub(super) enum Offered {
    Messages(ListSent<Message>),
    Mailboxes(EagerSent<Mailbox>),
    /// A record or a figure, which the core opens no view of.
    Other,
}

/// What the core's thread tells the test.
enum Told {
    Changes(Vec<Change>),
    Outlet(Id<ViewDefinition>, Kind, Receiver<Offered>),
    Folder(FolderAsked),
    Dropped,
}

/// A folder the shell was asked to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FolderAsked {
    pub(super) window: Option<WindowId>,
    pub(super) folder: Folder,
    pub(super) path: PathBuf,
}

/// The shell of a test.
pub(super) struct Recorder {
    told: Sender<Told>,
}

impl Recorder {
    /// A shell, and the test's side of it.
    pub(super) fn new() -> (Self, Front) {
        let (told, received) = mpsc::channel();
        let front = Front {
            told: received,
            changes: Vec::new(),
            phase: Phase::Starting,
            windows: BTreeMap::new(),
            opened: 0,
            closed: 0,
            views: BTreeMap::new(),
            folders: Vec::new(),
            dropped: false,
        };
        (Self { told }, front)
    }

    /// Tells the test, which may have stopped listening.
    fn tell(&self, told: Told) {
        drop(self.told.send(told));
    }

    /// An outlet of `view`, whose items `wrap` makes into what the test keeps.
    fn outlet<T: Send + 'static>(
        &self,
        view: Id<ViewDefinition>,
        kind: Kind,
        wrap: fn(T) -> Offered,
    ) -> Box<dyn Outlet<T>> {
        let (items, received) = mpsc::channel();
        self.tell(Told::Outlet(view, kind, received));
        Box::new(Recording { items, wrap })
    }
}

impl Shell for Recorder {
    fn changes(&mut self, changes: Vec<Change>) {
        self.tell(Told::Changes(changes));
    }

    fn messages(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<ListSent<Message>>> {
        self.outlet(view, Kind::Messages, Offered::Messages)
    }

    fn mailboxes(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<EagerSent<Mailbox>>> {
        self.outlet(view, Kind::Mailboxes, Offered::Mailboxes)
    }

    fn mailbox(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Mailbox>>> {
        self.outlet(view, Kind::Mailbox, |_| Offered::Other)
    }

    fn message(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Message>>> {
        self.outlet(view, Kind::Message, |_| Offered::Other)
    }

    fn count(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<AggregateDiff>> {
        self.outlet(view, Kind::Count, |_| Offered::Other)
    }

    fn open_folder(&mut self, window: Option<WindowId>, folder: Folder, path: &Path) {
        self.tell(Told::Folder(FolderAsked {
            window,
            folder,
            path: path.to_owned(),
        }));
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.tell(Told::Dropped);
    }
}

/// An outlet that sends into the test's channel, and takes and drops once the test let go of it.
struct Recording<T> {
    items: Sender<Offered>,
    wrap: fn(T) -> Offered,
}

impl<T: Send> Outlet<T> for Recording<T> {
    fn offer(&mut self, item: T) -> Result<(), T> {
        drop(self.items.send((self.wrap)(item)));
        Ok(())
    }
}

/// What the test has been told so far.
pub(super) struct Front {
    told: Receiver<Told>,
    /// Every change, in order.
    pub(super) changes: Vec<Change>,
    /// The phase the changes leave.
    pub(super) phase: Phase,
    /// The windows the changes leave.
    pub(super) windows: BTreeMap<WindowId, WindowView>,
    /// The windows opened so far.
    pub(super) opened: usize,
    /// The windows closed so far.
    pub(super) closed: usize,
    /// For each view, the kind of outlet asked for and the items it was offered.
    pub(super) views: BTreeMap<Id<ViewDefinition>, (Kind, Receiver<Offered>)>,
    /// Every folder asked to be opened, in order.
    pub(super) folders: Vec<FolderAsked>,
    /// Whether the shell was dropped.
    pub(super) dropped: bool,
}

impl Front {
    /// Takes what is told until `done` holds.
    pub(super) fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        while !done(self) {
            let told = self
                .told
                .recv_timeout(BOUND)
                .unwrap_or_else(|error| panic!("waiting for {what}: {error}: {:?}", self.changes));
            self.take(told);
        }
    }

    /// Takes what has been told already, without waiting.
    pub(super) fn drain(&mut self) {
        while let Ok(told) = self.told.try_recv() {
            self.take(told);
        }
    }

    /// Waits for the first window, and returns it.
    pub(super) fn first_window(&mut self) -> WindowId {
        self.until("the first window", |front| front.opened == 1);
        *self.windows.keys().next().expect("a window is open")
    }

    /// The next item offered to `view`.
    pub(super) fn item(&self, view: Id<ViewDefinition>) -> Offered {
        let (kind, items) = self.views.get(&view).expect("an outlet was asked for");
        items
            .recv_timeout(BOUND)
            .unwrap_or_else(|error| panic!("waiting for an item of {kind:?} {view:?}: {error}"))
    }

    /// The items offered to `view` and not taken yet.
    pub(super) fn offered(&self, view: Id<ViewDefinition>) -> Vec<Offered> {
        let (_kind, items) = self.views.get(&view).expect("an outlet was asked for");
        items.try_iter().collect()
    }

    /// Drops the items offered so far to every view.
    pub(super) fn forget_offered(&self) {
        for view in self.views.keys() {
            drop(self.offered(*view));
        }
    }

    /// Whether the store has let go of the outlet of `view`, once its items have been taken.
    pub(super) fn let_go(&self, view: Id<ViewDefinition>) -> bool {
        let (_kind, items) = self.views.get(&view).expect("an outlet was asked for");
        matches!(items.try_recv(), Err(TryRecvError::Disconnected))
    }

    /// The views the windows show.
    pub(super) fn shown(&self) -> Vec<Id<ViewDefinition>> {
        self.windows
            .values()
            .flat_map(|window| {
                let messages = window.selected.as_ref().map(|chosen| chosen.messages.view);
                [Some(window.mailboxes.view), messages]
            })
            .flatten()
            .collect()
    }

    /// Records one thing told, applying a change as a shell does to its own state.
    fn take(&mut self, told: Told) {
        match told {
            Told::Changes(changes) => {
                for change in changes {
                    self.apply(change.clone());
                    self.changes.push(change);
                }
            }
            Told::Outlet(view, kind, items) => {
                assert!(
                    self.views.insert(view, (kind, items)).is_none(),
                    "one outlet for each view"
                );
            }
            Told::Folder(asked) => self.folders.push(asked),
            Told::Dropped => self.dropped = true,
        }
    }

    fn apply(&mut self, change: Change) {
        match change {
            Change::Phase(phase) => self.phase = phase,
            // They are in `changes`, and no window depends on them.
            Change::TextSize(_) | Change::SingleKeys(_) => {}
            Change::WindowOpened(window, shown) => {
                self.opened = self.opened.saturating_add(1);
                assert!(self.windows.insert(window, shown).is_none(), "{window:?}");
            }
            Change::WindowClosed(window) => {
                self.closed = self.closed.saturating_add(1);
                assert!(self.windows.remove(&window).is_some(), "{window:?}");
            }
            Change::Window(window, inner) => {
                let shown = self
                    .windows
                    .get_mut(&window)
                    .expect("an inner change names a window that is there");
                match inner {
                    WindowChange::Mailboxes(mailboxes) => shown.mailboxes = mailboxes,
                    WindowChange::Selected(selected) => shown.selected = selected,
                    WindowChange::ReadingPane(place) => shown.frame.reading_pane = place,
                    WindowChange::Tree(tree) => shown.frame.tree = tree,
                    WindowChange::Details(details) => shown.frame.details = details,
                    WindowChange::TreeWidth(width) => shown.frame.tree_width = width,
                    WindowChange::ListWidth(width) => shown.frame.list_width = width,
                    WindowChange::ListHeight(height) => shown.frame.list_height = height,
                    WindowChange::Notices(notices) => shown.frame.notices = notices,
                }
            }
        }
        for view in self.shown() {
            assert!(
                self.views.contains_key(&view),
                "the shell is asked for the outlet of {view:?} before it is told of it"
            );
        }
    }
}
