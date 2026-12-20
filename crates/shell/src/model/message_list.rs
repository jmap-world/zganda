// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `MessageListModel` (declared in `model::message_list_model`), the list of messages
//! a `ListView` shows, as a `QAbstractListModel`.
//!
//! Qt calls the three overrides to read the list; the inherited `begin` and `end` functions and
//! `dataChanged` are how the list tells Qt and the views what changed.
//!
//! The list's state is a [`ListState`] in a `RefCell`, which only the GUI thread touches. Its
//! changes and the rows it asks for come from a source on another thread through an [`Inbox`]:
//! the source's [`Deliverer`](zganda_models::delivery::Deliverer) calls [`wake`] to queue a
//! drain, which replays a slice of what arrived. A row not held shows a placeholder and is asked
//! for; the asks of one turn of the event loop go to the source as one request.

use core::cell::{Cell, RefCell};
use core::fmt;
use core::pin::Pin;

use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QVariant};
use zganda_domain::entity::Message;
#[cfg(feature = "testing")]
use zganda_domain::id::Id;
use zganda_models::bracket::Bracket;
use zganda_models::delivery::{DRAIN_SLICE, Drained, Inbox};
use zganda_models::list::ListState;
use zganda_models::port::{Arrival, RequestSink};

use super::message_list_model::qobject;
use crate::model::queued::queue;
use crate::model::replay::{Replayer, Signal, replay_list, runs};
use crate::model::roles::Role;

/// The Rust side of `MessageListModel`: the list's state and, once connected, where its changes
/// come from and where its requests go.
#[derive(Default)]
pub struct MessageList {
    /// The rows' identifiers, the rows held and the rows asked for.
    state: RefCell<ListState<Message, Message>>,
    /// What the source sends: changes to the list, and the rows asked for.
    inbox: Option<Inbox<Arrival<Message, Message>>>,
    /// Where requests for rows go.
    requests: Option<Box<dyn RequestSink<Message>>>,
    /// Whether the source refused the last request. Its rows stay asked for, and nothing else
    /// retries it, so the next drain sends the request again: the source refuses while it is
    /// busy, and what it is busy with arrives as a drain.
    refused: Cell<bool>,
}

/// Written by hand, as the request sink has no `Debug`; it shows the state's counts only, never a
/// row, which may be private.
impl fmt::Debug for MessageList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessageList")
            .field("state", &self.state)
            .field("connected", &self.inbox.is_some())
            .field("refused", &self.refused.get())
            .finish_non_exhaustive()
    }
}

/// How a diff reaches the list's state and its Qt calls.
const REPLAYER: Replayer<qobject::MessageListModel, ListState<Message, Message>> = Replayer {
    state: state_of,
    signal,
};

/// The list's state, as [`replay_list`] reaches it.
fn state_of(model: &qobject::MessageListModel) -> &RefCell<ListState<Message, Message>> {
    &model.rust().state
}

/// A row of the list as Qt's `int`.
fn qt_row(row: usize) -> i32 {
    i32::try_from(row).expect("a list of at most ROW_MAX rows fits in Qt's int")
}

/// Makes the Qt call `signal` names, for [`replay_list`] alone.
fn signal(mut model: Pin<&mut qobject::MessageListModel>, signal: Signal) -> bool {
    let root = QModelIndex::default();
    // SAFETY: `replay` is the only caller, through `REPLAYER`, and it makes the `End` call of each
    // bracket after its `Begin` call, and only when that returned `true`.
    unsafe {
        match signal {
            Signal::Begin(Bracket::Insert { first, last }) => {
                model.begin_insert_rows(&root, first, last);
            }
            Signal::End(Bracket::Insert { first: _, last: _ }) => model.end_insert_rows(),
            Signal::Begin(Bracket::Remove { first, last }) => {
                model.begin_remove_rows(&root, first, last);
            }
            Signal::End(Bracket::Remove { first: _, last: _ }) => model.end_remove_rows(),
            Signal::Begin(Bracket::Move {
                first,
                last,
                destination,
            }) => return model.begin_move_rows(&root, first, last, &root, destination),
            Signal::End(Bracket::Move {
                first: _,
                last: _,
                destination: _,
            }) => model.end_move_rows(),
            Signal::Begin(Bracket::Reset) => model.begin_reset_model(),
            Signal::End(Bracket::Reset) => model.end_reset_model(),
            // Qt is told of new content after the change alone.
            Signal::Begin(Bracket::Change { first: _, last: _ }) => {}
            Signal::End(Bracket::Change { first, last }) => {
                rows_changed(model.as_mut(), first, last);
            }
        }
    }
    true
}

/// Tells the views that every role of rows `first` to `last` changed.
fn rows_changed(model: Pin<&mut qobject::MessageListModel>, first: i32, last: i32) {
    let root = QModelIndex::default();
    let top = model.index(first, 0, &root);
    let bottom = model.index(last, 0, &root);
    let roles: QList<i32> = Role::ALL.map(Role::qt).into_iter().collect();
    model.data_changed(&top, &bottom, &roles);
}

/// Queues a drain of the list's inbox. The source's deliverer calls it, from the source's thread,
/// when it puts an item in an inbox that had no drain queued.
pub fn wake(thread: &CxxQtThread<qobject::MessageListModel>) {
    queue(thread, qobject::MessageListModel::drain);
}

// Public, as Qt's `rowCount`, `data` and `roleNames` are, so that Rust can read the model the way
// a view does.
impl qobject::MessageListModel {
    /// How many rows the list holds; none under a valid parent, as a list has no children.
    #[must_use]
    pub fn row_count(&self, parent: &QModelIndex) -> i32 {
        if parent.is_valid() {
            return 0;
        }
        qt_row(self.state.borrow().len())
    }

    /// The value of `role` at the row of `index`: the row's, a placeholder's while the row is
    /// asked for, or an invalid variant for a role or row the list does not have. Never waits.
    #[must_use]
    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        #[cfg(feature = "testing")]
        crate::testing::measure::count_data_call();
        let (Some(known), Ok(row)) = (Role::from_qt(role), usize::try_from(index.row())) else {
            return QVariant::default();
        };
        if !index.is_valid() || index.column() != 0_i32 {
            return QVariant::default();
        }
        // The value is read as plain Rust and made a Qt value after the borrow ends.
        let (value, schedule) = {
            let mut state = self.state.borrow_mut();
            let (lookup, schedule) = state.lookup(row);
            (known.value(&lookup), schedule)
        };
        if schedule {
            queue(&self.qt_thread(), Self::send_request);
        }
        value.to_qt()
    }

    /// The name of each role, as QML delegates read them.
    #[must_use]
    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut names = QHash::<QHashPair_i32_QByteArray>::default();
        for role in Role::ALL {
            names.insert(role.qt(), role.qt_name());
        }
        names
    }

    /// Connects the list to its source: `inbox` brings what the source sends, and `requests`
    /// takes the rows the list asks for. What arrived before is replayed at once, and what was
    /// asked for before is sent.
    pub fn connect(
        mut self: Pin<&mut Self>,
        inbox: Inbox<Arrival<Message, Message>>,
        requests: Box<dyn RequestSink<Message>>,
    ) {
        {
            let mut list = self.as_mut().rust_mut();
            list.inbox = Some(inbox);
            list.requests = Some(requests);
        }
        self.as_mut().drain();
        self.send_request();
    }

    /// Replays at most [`DRAIN_SLICE`] arrivals, then queues itself again if more may wait, so
    /// that input and painting take their turn.
    fn drain(mut self: Pin<&mut Self>) {
        let mut taken = Vec::with_capacity(DRAIN_SLICE);
        let drained = self.inbox.as_ref().map_or(Drained::Empty, |inbox| {
            inbox.drain(DRAIN_SLICE, |arrival| taken.push(arrival))
        });
        let mut schedule = false;
        for arrival in taken {
            match arrival {
                Arrival::Diff(diff) => schedule |= replay_list(self.as_mut(), &REPLAYER, &diff),
                Arrival::Rows(rows) => {
                    let arrived = self.state.borrow_mut().answer(rows);
                    for (first, last) in runs(&arrived) {
                        rows_changed(self.as_mut(), qt_row(first), qt_row(last));
                    }
                }
            }
        }
        if matches!(drained, Drained::More) {
            queue(&self.qt_thread(), Self::drain);
        }
        if schedule || self.refused.get() {
            self.send_request();
        }
    }

    /// Offers the source every row asked for and not answered, as one request. A request the
    /// source refuses is not lost: its rows stay asked for, and the next drain offers it again.
    fn send_request(self: Pin<&mut Self>) {
        let Some(sink) = &self.requests else {
            return;
        };
        let Some(request) = self.state.borrow_mut().take_request() else {
            return;
        };
        let refused = sink.offer(request).is_err();
        self.refused.set(refused);
    }

    /// The identifier of each row, in order: the rows a test compares with the list the domain's
    /// `apply` gives.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn row_ids(&self) -> Vec<Id<Message>> {
        self.state.borrow().ids().to_vec()
    }
}
