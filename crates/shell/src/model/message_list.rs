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
//! changes and the rows it asks for come from a view on another thread through an [`Inbox`]:
//! the sender's [`Deliverer`](zganda_models::delivery::Deliverer) calls [`wake`] to queue a
//! drain, which replays a slice of what arrived. A row not held shows a placeholder and is asked
//! for; the asks of one turn of the event loop go to the view as one request.

use core::cell::{Cell, RefCell};
use core::fmt;
use core::pin::Pin;

use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QVariant};
use zganda_domain::entity::Message;
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_models::bracket::Bracket;
use zganda_models::delivery::{DRAIN_SLICE, Drained, Inbox};
use zganda_models::list::ListState;
use zganda_models::port::{Arrival, RequestSink};
use zganda_runtime::view::ListSent;

use super::message_list_model::qobject;
use crate::model::convert::list_arrival;
use crate::model::queued::queue;
use crate::model::replay::{Replayer, Signal, replay, replay_list, runs};
use crate::model::roles::Role;
use crate::model::row::MessageRow;
#[cfg(feature = "testing")]
use crate::testing::measure::AskTimer;
use crate::write::write_if_differs;

/// The Rust side of `MessageListModel`: the list's state and, while attached to a view, where
/// its changes come from and where its requests go.
#[derive(Default)]
pub struct MessageList {
    /// The rows' identifiers, the rows held and the rows asked for.
    state: RefCell<ListState<Message, MessageRow>>,
    /// What the view sends: changes to the list, and the rows asked for.
    inbox: Option<Inbox<ListSent<Message>>>,
    /// Where requests for rows go.
    requests: Option<Box<dyn RequestSink<Message>>>,
    /// The attached view, until a row of it that cannot be read has been logged: one warning
    /// says so for all of them.
    unlogged: Option<Id<ViewDefinition>>,
    /// Whether a view is attached that has sent no change yet, so that the list may only look
    /// empty. The bridge's getter reads it.
    pub(super) loading: bool,
    /// Whether a call that offers a refused request again is queued, so that no second one is.
    retry_queued: Cell<bool>,
    /// How long the store takes to answer, for a measurement to read.
    #[cfg(feature = "testing")]
    ask_timer: AskTimer,
}

/// Written by hand, as the request sink has no `Debug`; it shows the state's counts only, never a
/// row, which may be private.
impl fmt::Debug for MessageList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessageList")
            .field("state", &self.state)
            .field("attached", &self.inbox.is_some())
            .field("retry_queued", &self.retry_queued.get())
            .finish_non_exhaustive()
    }
}

/// How a diff reaches the list's state and its Qt calls.
const REPLAYER: Replayer<qobject::MessageListModel, ListState<Message, MessageRow>> = Replayer {
    state: state_of,
    signal,
};

/// The list's state, as [`replay_list`] reaches it.
fn state_of(model: &qobject::MessageListModel) -> &RefCell<ListState<Message, MessageRow>> {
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

/// Queues a drain of the list's inbox. The view's deliverer calls it, from the view's thread,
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

    /// Empties the list and attaches it to the view `view`: `inbox` brings what the view sends, and
    /// `requests` takes the rows the list asks for. What arrived before is replayed at once, and
    /// what was asked for by then is sent.
    pub fn attach(
        mut self: Pin<&mut Self>,
        view: Id<ViewDefinition>,
        inbox: Inbox<ListSent<Message>>,
        requests: Box<dyn RequestSink<Message>>,
    ) {
        // Before the list is emptied, so that nothing takes the emptied list for an empty view.
        self.as_mut().set_loading(true);
        self.as_mut().empty();
        {
            let mut list = self.as_mut().rust_mut();
            list.inbox = Some(inbox);
            list.requests = Some(requests);
            list.unlogged = Some(view);
        }
        self.as_mut().drain();
        self.send_request();
    }

    /// Empties the list and forgets its view.
    pub fn detach(mut self: Pin<&mut Self>) {
        self.as_mut().empty();
        {
            let mut list = self.as_mut().rust_mut();
            list.inbox = None;
            list.requests = None;
            list.unlogged = None;
        }
        self.set_loading(false);
    }

    fn set_loading(mut self: Pin<&mut Self>, loading: bool) {
        if write_if_differs(&mut self.as_mut().rust_mut().loading, loading) {
            self.loading_changed();
        }
    }

    /// Takes every row and every ask out of the list, in one reset.
    fn empty(self: Pin<&mut Self>) {
        #[cfg(feature = "testing")]
        self.ask_timer.forget();
        replay(
            self,
            &REPLAYER,
            |_| Bracket::Reset,
            |state| *state = ListState::new(),
        );
    }

    /// Replays at most [`DRAIN_SLICE`] arrivals, then queues itself again if more may wait, so
    /// that input and painting take their turn.
    fn drain(mut self: Pin<&mut Self>) {
        let mut taken = Vec::with_capacity(DRAIN_SLICE);
        let drained = self.inbox.as_ref().map_or(Drained::Empty, |inbox| {
            inbox.drain(DRAIN_SLICE, |sent| taken.push(sent))
        });
        let mut schedule = false;
        for sent in taken {
            match list_arrival(sent) {
                Arrival::Diff(diff) => {
                    schedule |= replay_list(self.as_mut(), &REPLAYER, &diff);
                    // After the rows are in, so that the list is never empty and done in between.
                    self.as_mut().set_loading(false);
                }
                Arrival::Rows(rows) => {
                    #[cfg(feature = "testing")]
                    self.ask_timer.arrived();
                    if rows.iter().any(|(_, row)| row.0.is_err())
                        && let Some(view) = self.as_mut().rust_mut().unlogged.take()
                    {
                        tracing::warn!(view = view.get(), "row unreadable");
                    }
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
        if schedule {
            self.send_request();
        }
    }

    /// Offers the view every row asked for and not answered, as one request. A request that is
    /// refused is not lost: its rows stay asked for, and one call is queued that offers it
    /// again. Nothing else would: a view that refuses may send nothing that makes the list ask.
    fn send_request(self: Pin<&mut Self>) {
        let Some(sink) = &self.requests else {
            return;
        };
        let Some(request) = self.state.borrow_mut().take_request() else {
            return;
        };
        let refused = sink.offer(request).is_err();
        #[cfg(feature = "testing")]
        if !refused {
            self.ask_timer.taken();
        }
        if refused && !self.retry_queued.replace(true) {
            queue(&self.qt_thread(), Self::offer_again);
        }
    }

    /// The queued call that offers a refused request again. A detached list has no sink and
    /// offers nothing.
    fn offer_again(self: Pin<&mut Self>) {
        self.retry_queued.set(false);
        self.send_request();
    }

    /// The list's ask-to-arrival time, for a measurement.
    #[cfg(feature = "testing")]
    #[must_use]
    pub(crate) fn ask_timer(&self) -> &AskTimer {
        &self.ask_timer
    }

    /// The identifier of each row, in order: the rows a test compares with the list the domain's
    /// `apply` gives.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn row_ids(&self) -> Vec<Id<Message>> {
        self.state.borrow().ids().to_vec()
    }
}
