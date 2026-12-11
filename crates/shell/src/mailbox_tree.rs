// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! `MailboxTreeModel`, the mailboxes of an account as a tree, shown by a `ListView` as a list
//! of rows with their depth.
//!
//! The mailboxes arrive whole, each change with the content of the rows it brings, from a source
//! on another thread through an [`Inbox`]: the source's
//! [`Deliverer`](zganda_models::delivery::Deliverer) calls [`wake`] to queue a drain, which
//! replays a slice of what arrived. A [`TreeState`](zganda_models::tree::TreeState) arranges
//! them as a tree and gives the diffs of the visible rows, which are replayed as the message
//! list's are; a row whose depth, children, expansion or content changed is announced with
//! `dataChanged`.

use core::cell::{Cell, RefCell};
use core::fmt;
use core::pin::Pin;

use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _};
// The trait the transitive cast below implements, which its macro names unqualified.
use cxx_qt::casting::Upcast;
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QVariant};
use zganda_domain::entity::Mailbox;
use zganda_models::bracket::Bracket;
use zganda_models::delivery::{DRAIN_SLICE, Drained, Inbox};
use zganda_models::eager::EagerDiff;
#[cfg(feature = "testing")]
use zganda_models::tree::TreeRow;
use zganda_models::tree::{Arranged, CycleFound, TreeState};

use crate::model::queued::queue;
use crate::model::replay::{Replayer, Signal, replay, runs};
use crate::model::shown_tree::ShownTree;
use crate::model::tree_roles::TreeRole;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: aliases of `cxx-qt-lib`'s own types, declared through its own headers, and of the
    // Qt model classes the message list's bridge declares, so that both models upcast to the
    // same Rust type.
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
        include!(<QtCore/QAbstractListModel>);
        /// Qt's base class for a model of one column and no children.
        type QAbstractListModel = crate::model::message_list::qobject::QAbstractListModel;
    }

    extern "RustQt" {
        /// The mailbox tree, seen from QML. Rust creates it and hands it to a view, so QML
        /// cannot create one.
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qml_uncreatable]
        type MailboxTreeModel = super::MailboxTree;
    }

    // Drains are queued to the tree's own thread from the source's thread.
    impl cxx_qt::Threading for MailboxTreeModel {}

    extern "RustQt" {
        /// How many rows are shown; `parent` is always invalid, as the rows form a list.
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &MailboxTreeModel, parent: &QModelIndex) -> i32;

        /// The value of `role` at the row of `index`, or an invalid variant when there is none.
        #[cxx_override]
        fn data(self: &MailboxTreeModel, index: &QModelIndex, role: i32) -> QVariant;

        /// The names under which QML delegates read each role as a `required property`.
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &MailboxTreeModel) -> QHash_i32_QByteArray;

        /// Shows the mailboxes under the row `row`. A row that is not shown is ignored: QML may
        /// ask for a row that has just left.
        #[qinvokable]
        fn expand(self: Pin<&mut MailboxTreeModel>, row: i32);

        /// Hides the mailboxes under the row `row`. A row that is not shown is ignored, as for
        /// `expand`.
        #[qinvokable]
        fn collapse(self: Pin<&mut MailboxTreeModel>, row: i32);
    }

    // Qt's protected members, as the message list declares them: each `begin` call opens a
    // change that only its matching `end` call closes, so they are `unsafe`.
    extern "RustQt" {
        /// Announces that rows `first` to `last` of `parent` are about to be inserted.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_insert_rows`], follows once the rows are in place.
        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(
            self: Pin<&mut MailboxTreeModel>,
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
        unsafe fn end_insert_rows(self: Pin<&mut MailboxTreeModel>);

        /// Announces that rows `first` to `last` of `parent` are about to be removed.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_remove_rows`], follows once the rows are gone.
        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut MailboxTreeModel>,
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
        unsafe fn end_remove_rows(self: Pin<&mut MailboxTreeModel>);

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
            self: Pin<&mut MailboxTreeModel>,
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
        unsafe fn end_move_rows(self: Pin<&mut MailboxTreeModel>);

        /// Announces that every row is about to be replaced.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_reset_model`], follows once the rows are replaced.
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut MailboxTreeModel>);

        /// Ends the reset [`Self::begin_reset_model`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_reset_model` call.
        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut MailboxTreeModel>);
    }

    // SAFETY: from QtCore/qabstractitemmodel.h of Qt 6.12: `QModelIndex index(int row, int column
    // = 0, const QModelIndex &parent = QModelIndex()) const` is a public member of
    // `QAbstractListModel`, which returns an invalid index for a row or column outside the list.
    unsafe extern "RustQt" {
        /// The index of `row` and `column` under `parent`; invalid when there is no such row.
        #[inherit]
        fn index(
            self: &MailboxTreeModel,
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
        /// Declared as an inherited function, as the message list declares it.
        #[inherit]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut MailboxTreeModel>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QList_i32,
        );
    }

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `MailboxTreeModel(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates an empty tree with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "mailbox_tree_new"]
        fn make_unique() -> UniquePtr<MailboxTreeModel>;
    }

    impl UniquePtr<MailboxTreeModel> {}
}

// The tree reaches `QAbstractItemModel` through `QAbstractListModel`; CXX-Qt casts one step only.
cxx_qt::impl_transitive_cast!(
    qobject::MailboxTreeModel,
    crate::model::message_list::qobject::QAbstractListModel,
    crate::model::message_list::qobject::QAbstractItemModel
);

/// A function a test runs where a slot connected directly to the model runs.
#[cfg(feature = "testing")]
pub type Slot = fn(Pin<&mut qobject::MailboxTreeModel>);

/// The Rust side of `MailboxTreeModel`: the tree, the rows Qt has been told of, and where its
/// changes come from.
#[derive(Default)]
pub struct MailboxTree {
    /// The tree and the rows shown.
    shown: RefCell<ShownTree>,
    /// What the source sends: each change to the flat list of mailboxes, with their content.
    inbox: Option<Inbox<EagerDiff<Mailbox, Mailbox>>>,
    /// How many mailboxes lay on a cycle of parents when that was last reported, or `None` when
    /// the last change found no cycle. A source that resends the same mailboxes would otherwise
    /// write the same line on every change.
    cycle_reported: Cell<Option<usize>>,
    /// Whether a change is being shown: from its first Qt call to its last `dataChanged`. Qt
    /// runs the views' slots inside those calls, and a slot that expands or collapses a row then
    /// would change the rows under a change the views are still being told of.
    showing: Cell<bool>,
    /// How many lines about a cycle have been written, which a test reads.
    #[cfg(feature = "testing")]
    cycle_lines: Cell<usize>,
    /// What a test runs where a slot connected directly to the model runs: inside each end call
    /// of a change and inside each `dataChanged`.
    #[cfg(feature = "testing")]
    emitted: Cell<Option<Slot>>,
}

/// Written by hand, as the inbox has no `Debug` of its content; it shows the counts only, never
/// a mailbox, whose name is private.
impl fmt::Debug for MailboxTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailboxTree")
            .field("shown", &self.shown)
            .field("connected", &self.inbox.is_some())
            .field("cycle_reported", &self.cycle_reported.get())
            .field("showing", &self.showing.get())
            .finish_non_exhaustive()
    }
}

/// How a diff reaches the rows shown and their Qt calls.
const REPLAYER: Replayer<qobject::MailboxTreeModel, ShownTree> = Replayer {
    state: shown_of,
    signal,
};

/// The rows shown, as [`replay`] reaches them.
fn shown_of(model: &qobject::MailboxTreeModel) -> &RefCell<ShownTree> {
    &model.rust().shown
}

/// A row as Qt's `int`.
fn qt_row(row: usize) -> i32 {
    i32::try_from(row).expect("a tree of at most EAGER_MOST rows fits in Qt's int")
}

/// Makes the Qt call `signal` names, for [`replay`] alone.
fn signal(mut model: Pin<&mut qobject::MailboxTreeModel>, signal: Signal) -> bool {
    let root = QModelIndex::default();
    // SAFETY: `replay` is the only caller, through `REPLAYER`, and it makes the `End` call of each
    // bracket after its `Begin` call, and only when that returned `true`.
    unsafe {
        match signal {
            Signal::Begin(Bracket::Insert { first, last }) => {
                model.as_mut().begin_insert_rows(&root, first, last);
            }
            Signal::End(Bracket::Insert { first: _, last: _ }) => model.as_mut().end_insert_rows(),
            Signal::Begin(Bracket::Remove { first, last }) => {
                model.as_mut().begin_remove_rows(&root, first, last);
            }
            Signal::End(Bracket::Remove { first: _, last: _ }) => model.as_mut().end_remove_rows(),
            Signal::Begin(Bracket::Move {
                first,
                last,
                destination,
            }) => {
                return model
                    .as_mut()
                    .begin_move_rows(&root, first, last, &root, destination);
            }
            Signal::End(Bracket::Move {
                first: _,
                last: _,
                destination: _,
            }) => model.as_mut().end_move_rows(),
            Signal::Begin(Bracket::Reset) => model.as_mut().begin_reset_model(),
            Signal::End(Bracket::Reset) => model.as_mut().end_reset_model(),
            // Qt is told of new content after the change alone.
            Signal::Begin(Bracket::Change { first: _, last: _ }) => {}
            Signal::End(Bracket::Change { first, last }) => {
                rows_changed(model.as_mut(), first, last);
                // `rows_changed` has run the slots of `dataChanged` already.
                return true;
            }
        }
    }
    if matches!(signal, Signal::End(_)) {
        after_emission(model);
    }
    true
}

/// Runs what a test set to run where a direct slot on the signal just emitted runs.
#[cfg(feature = "testing")]
fn after_emission(model: Pin<&mut qobject::MailboxTreeModel>) {
    if let Some(slot) = model.emitted.get() {
        slot(model);
    }
}

/// Nothing to run outside tests: Qt runs the real slots inside the emission itself.
#[cfg(not(feature = "testing"))]
const fn after_emission(_model: Pin<&mut qobject::MailboxTreeModel>) {}

/// Tells the views that every role of rows `first` to `last` changed.
fn rows_changed(mut model: Pin<&mut qobject::MailboxTreeModel>, first: i32, last: i32) {
    let root = QModelIndex::default();
    let top = model.index(first, 0, &root);
    let bottom = model.index(last, 0, &root);
    let roles: QList<i32> = TreeRole::ALL.map(TreeRole::qt).into_iter().collect();
    model.as_mut().data_changed(&top, &bottom, &roles);
    after_emission(model);
}

/// The line written when `rows` mailboxes lie on a cycle of parents.
#[must_use]
pub fn cycle_message(rows: usize) -> String {
    format!("{rows} mailboxes form a cycle of parents and are shown at the top level")
}

/// Queues a drain of the tree's inbox. The source's deliverer calls it, from the source's thread,
/// when it puts an item in an inbox that had no drain queued.
pub fn wake(thread: &CxxQtThread<qobject::MailboxTreeModel>) {
    queue(thread, qobject::MailboxTreeModel::drain);
}

// Public, as Qt's `rowCount`, `data` and `roleNames` are, so that Rust can read the model the way
// a view does.
impl qobject::MailboxTreeModel {
    /// How many rows are shown; none under a valid parent, as the rows form a list.
    #[must_use]
    pub fn row_count(&self, parent: &QModelIndex) -> i32 {
        if parent.is_valid() {
            return 0;
        }
        qt_row(self.shown.borrow().len())
    }

    /// The value of `role` at the row of `index`, or an invalid variant for a role or row the
    /// tree does not have.
    #[must_use]
    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let (Some(known), Ok(row)) = (TreeRole::from_qt(role), usize::try_from(index.row())) else {
            return QVariant::default();
        };
        if !index.is_valid() || index.column() != 0_i32 {
            return QVariant::default();
        }
        // The value is read as plain Rust and made a Qt value after the borrow ends.
        let value = self.shown.borrow().value(row, known);
        value.map_or_else(QVariant::default, |found| found.to_qt())
    }

    /// The name of each role, as QML delegates read them.
    #[must_use]
    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut names = QHash::<QHashPair_i32_QByteArray>::default();
        for role in TreeRole::ALL {
            names.insert(role.qt(), role.qt_name());
        }
        names
    }

    /// Shows the mailboxes under `row`; see [`Self::arrange_row`].
    pub fn expand(self: Pin<&mut Self>, row: i32) {
        self.arrange_row(row, TreeState::expand);
    }

    /// Hides the mailboxes under `row`; see [`Self::arrange_row`].
    pub fn collapse(self: Pin<&mut Self>, row: i32) {
        self.arrange_row(row, TreeState::collapse);
    }

    /// Expands or collapses `row` by `change`. A row past the end is ignored, and so is any row
    /// asked for while a change is being shown, from a slot Qt calls inside one of the change's
    /// calls or its `dataChanged`: the row would name a row of a list the views are still being
    /// told of, and the calls still to come would name rows that are gone.
    fn arrange_row(
        self: Pin<&mut Self>,
        row: i32,
        change: fn(&mut TreeState<Mailbox, Mailbox>, usize) -> Arranged<Mailbox>,
    ) {
        let Ok(at) = usize::try_from(row) else {
            return;
        };
        if self.showing.get() {
            return;
        }
        let arranged = self.shown.borrow_mut().arrange(|tree| change(tree, at));
        self.show(arranged);
    }

    /// Connects the tree to its source: `inbox` brings what the source sends. What arrived
    /// before is replayed at once.
    pub fn connect(mut self: Pin<&mut Self>, inbox: Inbox<EagerDiff<Mailbox, Mailbox>>) {
        self.as_mut().rust_mut().inbox = Some(inbox);
        self.drain();
    }

    /// Replays at most [`DRAIN_SLICE`] changes, then queues itself again if more may wait, so
    /// that input and painting take their turn.
    fn drain(mut self: Pin<&mut Self>) {
        let mut taken = Vec::with_capacity(DRAIN_SLICE);
        let drained = self.inbox.as_ref().map_or(Drained::Empty, |inbox| {
            inbox.drain(DRAIN_SLICE, |change| taken.push(change))
        });
        for change in taken {
            let arranged = self.shown.borrow_mut().arrange(|tree| tree.apply(change));
            self.note_cycle(arranged.cycle);
            self.as_mut().show(arranged);
        }
        if matches!(drained, Drained::More) {
            queue(&self.qt_thread(), Self::drain);
        }
    }

    /// Writes a line for a cycle of parents a change found, unless the same cycle was the last
    /// reported and has not cleared since.
    fn note_cycle(&self, cycle: Option<CycleFound>) {
        let rows = cycle.map(|found| found.rows);
        if self.cycle_reported.replace(rows) != rows
            && let Some(looped) = rows
        {
            crate::report(&cycle_message(looped));
            #[cfg(feature = "testing")]
            self.cycle_lines
                .set(self.cycle_lines.get().saturating_add(1));
        }
    }

    /// Replays the diffs of `arranged`, each between its Qt calls, then tells the views of the
    /// rows whose values changed.
    ///
    /// # Panics
    ///
    /// When the diffs do not bring the rows shown to the tree's: the tree's diffs and its rows
    /// have parted, and nothing the model shows can be trusted.
    fn show(mut self: Pin<&mut Self>, arranged: Arranged<Mailbox>) {
        let Arranged {
            diffs,
            changed,
            cycle: _,
        } = arranged;
        // Nothing in between returns early: a failed check stops the program.
        self.showing.set(true);
        for diff in &diffs {
            replay(
                self.as_mut(),
                &REPLAYER,
                |shown| shown.bracket(diff),
                |shown| shown.step(diff),
            );
        }
        assert!(
            self.shown.borrow().caught_up(),
            "the tree's diffs bring the rows shown to the tree's rows",
        );
        for (first, last) in runs(&changed) {
            rows_changed(self.as_mut(), qt_row(first), qt_row(last));
        }
        self.showing.set(false);
    }

    /// The tree's visible rows, in order: the rows a test compares with a tree arranged apart.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn rows(&self) -> Vec<TreeRow<Mailbox>> {
        self.shown.borrow().rows().to_vec()
    }

    /// How many mailboxes lay on a cycle when that was last reported, or `None` when the last
    /// change found none.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn cycle_reported(&self) -> Option<usize> {
        self.cycle_reported.get()
    }

    /// Runs `slot` where a slot connected directly to the model would run: inside each end call
    /// of a change and inside each `dataChanged`.
    #[cfg(feature = "testing")]
    pub fn on_emitted(&self, slot: Slot) {
        self.emitted.set(Some(slot));
    }

    /// How many lines about a cycle have been written.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn cycle_lines(&self) -> usize {
        self.cycle_lines.get()
    }
}
