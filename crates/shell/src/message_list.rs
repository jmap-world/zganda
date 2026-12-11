// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! `MessageListModel`, the list of messages a `ListView` shows, as a `QAbstractListModel`.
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

use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _, ThreadingQueueError};
// The trait the transitive cast below implements, which its macro names unqualified.
use cxx_qt::casting::Upcast;
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QVariant};
use zganda_domain::entity::Message;
#[cfg(feature = "testing")]
use zganda_domain::id::Id;
use zganda_models::bracket::Bracket;
use zganda_models::delivery::{DRAIN_SLICE, Drained, Inbox};
use zganda_models::list::ListState;
use zganda_models::port::{Arrival, RequestSink};

use crate::model::replay::{Replayer, Signal, replay_list};
use crate::model::roles::Role;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: aliases of `cxx-qt-lib`'s own types, declared through its own headers.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qhash.h");
        /// Qt's hash from role number to role name, as `cxx-qt-lib` binds it.
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qlist.h");
        /// Qt's list of role numbers, as `cxx-qt-lib` binds it.
        type QList_i32 = cxx_qt_lib::QList<i32>;
        include!("cxx-qt-lib/qmodelindex.h");
        /// Qt's model index, as `cxx-qt-lib` binds it.
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvariant.h");
        /// Qt's variant, as `cxx-qt-lib` binds it.
        type QVariant = cxx_qt_lib::QVariant;
    }

    // SAFETY: `QAbstractItemModel` derives from `QObject` alone, and `QAbstractListModel` from
    // `QAbstractItemModel` alone (QtCore/qabstractitemmodel.h), which is what `#[qobject]` and
    // `#[base]` tell CXX-Qt for its casts.
    unsafe extern "C++Qt" {
        include!(<QtCore/QAbstractItemModel>);
        /// Qt's base class of every item model, which code that reads any model takes.
        #[qobject]
        type QAbstractItemModel;

        include!(<QtCore/QAbstractListModel>);
        /// Qt's base class for a model of one column and no children.
        #[qobject]
        #[base = QAbstractItemModel]
        type QAbstractListModel;
    }

    extern "RustQt" {
        /// The message list, seen from QML. Rust creates it and hands it to a view, so QML
        /// cannot create one.
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qml_uncreatable]
        type MessageListModel = super::MessageList;
    }

    // Drains and requests are queued to the list's own thread, from `data` and from the source's
    // thread.
    impl cxx_qt::Threading for MessageListModel {}

    extern "RustQt" {

        /// How many rows the list holds; `parent` is always invalid, as a list has no children.
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &MessageListModel, parent: &QModelIndex) -> i32;

        /// The value of `role` at the row of `index`, or an invalid variant when there is none.
        #[cxx_override]
        fn data(self: &MessageListModel, index: &QModelIndex, role: i32) -> QVariant;

        /// The names under which QML delegates read each role as a `required property`.
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &MessageListModel) -> QHash_i32_QByteArray;
    }

    // Qt's protected members, reached through the wrappers `#[inherit]` generates in the
    // subclass. Each `begin` call opens a change that only its matching `end` call closes; Qt
    // keeps the model in an inconsistent state in between, so they are `unsafe`.
    extern "RustQt" {
        /// Announces that rows `first` to `last` of `parent` are about to be inserted.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_insert_rows`], follows once the rows are in place.
        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(
            self: Pin<&mut MessageListModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        /// Ends the insertion [`Self::begin_insert_rows`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_insert_rows` call.
        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut MessageListModel>);

        /// Announces that rows `first` to `last` of `parent` are about to be removed.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_remove_rows`], follows once the rows are gone.
        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut MessageListModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        /// Ends the removal [`Self::begin_remove_rows`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_remove_rows` call.
        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut MessageListModel>);

        /// Announces that rows `first` to `last` of `source_parent` are about to move before
        /// row `destination_child` of `destination_parent`. Returns `false`, and announces
        /// nothing, when Qt refuses the move as a no-op or as a move into the moved rows.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_move_rows`], follows once the rows have moved,
        /// and only when this returned `true`.
        #[inherit]
        #[cxx_name = "beginMoveRows"]
        unsafe fn begin_move_rows(
            self: Pin<&mut MessageListModel>,
            source_parent: &QModelIndex,
            first: i32,
            last: i32,
            destination_parent: &QModelIndex,
            destination_child: i32,
        ) -> bool;

        /// Ends the move [`Self::begin_move_rows`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_move_rows` call, and only when that returned
        /// `true`.
        #[inherit]
        #[cxx_name = "endMoveRows"]
        unsafe fn end_move_rows(self: Pin<&mut MessageListModel>);

        /// Announces that every row is about to be replaced.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_reset_model`], follows once the rows are replaced.
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut MessageListModel>);

        /// Ends the reset [`Self::begin_reset_model`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_reset_model` call.
        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut MessageListModel>);
    }

    // SAFETY: from QtCore/qabstractitemmodel.h of Qt 6.12: `QModelIndex index(int row, int column
    // = 0, const QModelIndex &parent = QModelIndex()) const` is a public member of
    // `QAbstractListModel`, which returns an invalid index for a row or column outside the list.
    unsafe extern "RustQt" {
        /// The index of `row` and `column` under `parent`; invalid when the list has no such row.
        #[inherit]
        fn index(
            self: &MessageListModel,
            row: i32,
            column: i32,
            parent: &QModelIndex,
        ) -> QModelIndex;
    }

    // SAFETY: from QtCore/qabstractitemmodel.h and qtmetamacros.h of Qt 6.12: `void
    // dataChanged(const QModelIndex &topLeft, const QModelIndex &bottomRight, const QList<int>
    // &roles = QList<int>())` is a signal of `QAbstractItemModel`, and a signal is a public member
    // function (`Q_SIGNALS` is `public`) whose call emits it (`Q_EMIT` is empty).
    unsafe extern "RustQt" {
        /// Tells the views that `roles` of the rows from `top_left` to `bottom_right` changed.
        ///
        /// Declared as an inherited function that emits the signal, rather than with
        /// `#[qsignal]`: nothing in Rust connects to it, and `#[qsignal]` would also generate the
        /// connection functions, which carry no `#[must_use]` and no `Debug`.
        #[inherit]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut MessageListModel>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QList_i32,
        );
    }

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `MessageListModel(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates an empty list with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "message_list_new"]
        fn make_unique() -> UniquePtr<MessageListModel>;
    }

    impl UniquePtr<MessageListModel> {}
}

// The list reaches `QAbstractItemModel` through `QAbstractListModel`; CXX-Qt casts one step only.
cxx_qt::impl_transitive_cast!(
    qobject::MessageListModel,
    qobject::QAbstractListModel,
    qobject::QAbstractItemModel
);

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

/// Queues `call` to the list's thread. Only [`ThreadingQueueError::ObjectDestroyed`] is ignored:
/// the list is gone, so no view shows it. Any other error means Qt could not call into a live
/// list, which would leave it stale for good, so it stops the program.
fn queue(
    thread: &CxxQtThread<qobject::MessageListModel>,
    call: impl FnOnce(Pin<&mut qobject::MessageListModel>) + Send + 'static,
) {
    thread
        .queue(call)
        .or_else(|error| {
            if matches!(error, ThreadingQueueError::ObjectDestroyed) {
                Ok(())
            } else {
                Err(error)
            }
        })
        .expect("a call can be queued to a live list");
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

/// The runs of adjacent rows in `rows`, which are in order, as each run's first and last row.
fn runs(rows: &[usize]) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    for &row in rows {
        match found.last_mut() {
            Some((_, last)) if last.checked_add(1) == Some(row) => *last = row,
            Some(_) | None => found.push((row, row)),
        }
    }
    found
}
