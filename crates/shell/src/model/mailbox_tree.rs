// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `MailboxTreeModel` (declared in `model::mailbox_tree_model`), the mailboxes of an
//! account as a tree, shown by a `ListView` as a list of rows with their depth.
//!
//! The mailboxes arrive whole, each change with the content of the rows it brings, from a view
//! on another thread through an [`Inbox`]: the sender's
//! [`Deliverer`](zganda_models::delivery::Deliverer) calls [`wake`] to queue a drain, which
//! replays a slice of what arrived. A [`TreeState`] arranges
//! them as a tree and gives the diffs of the visible rows, which are replayed as the message
//! list's are; a row whose depth, children, expansion or content changed is announced with
//! `dataChanged`.

use core::cell::{Cell, RefCell};
use core::fmt;
use core::pin::Pin;

use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QString, QVariant};
use zganda_domain::entity::Mailbox;
use zganda_domain::id::Id;
use zganda_models::bracket::Bracket;
use zganda_models::delivery::{DRAIN_SLICE, Drained, Inbox};
#[cfg(feature = "testing")]
use zganda_models::tree::TreeRow;
use zganda_models::tree::{Arranged, CycleFound, TreeState};
use zganda_runtime::view::EagerSent;

use super::mailbox_tree_model::qobject;
use crate::model::convert::eager_diff;
use crate::model::queued::queue;
use crate::model::replay::{Replayer, Signal, replay, runs};
use crate::model::row::MailboxRow;
use crate::model::shown_tree::ShownTree;
use crate::model::tree_roles::TreeRole;
use crate::write::write_if_differs;

/// A function a test runs where a slot connected directly to the model runs.
#[cfg(feature = "testing")]
pub type Slot = fn(Pin<&mut qobject::MailboxTreeModel>);

/// The Rust side of `MailboxTreeModel`: the tree, the rows Qt has been told of, and where its
/// changes come from.
#[derive(Default)]
pub struct MailboxTree {
    /// The tree and the rows shown.
    shown: RefCell<ShownTree>,
    /// What the view sends: each change to the flat list of mailboxes, with their content.
    inbox: Option<Inbox<EagerSent<Mailbox>>>,
    /// The selected mailbox, which is kept when the tree is attached to another view: the
    /// selection is not the view's.
    selected: Cell<Option<Id<Mailbox>>>,
    /// The selected mailbox's name, empty while the tree has none to give. The bridge's getter
    /// reads it.
    pub(super) selected_name: QString,
    /// Whether a view is attached that has sent no change yet, so that the tree may only look
    /// empty. The bridge's getter reads it.
    pub(super) loading: bool,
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
            .field("attached", &self.inbox.is_some())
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

/// Queues a drain of the tree's inbox. The view's deliverer calls it, from the view's thread,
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
        let value = self.shown.borrow().value(row, known, self.selected.get());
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

    /// Shows the mailboxes under `row`; see `arrange_row`.
    pub fn expand(self: Pin<&mut Self>, row: i32) {
        self.arrange_row(row, TreeState::expand);
    }

    /// Hides the mailboxes under `row`; see `arrange_row`.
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
        change: fn(&mut TreeState<Mailbox, MailboxRow>, usize) -> Arranged<Mailbox>,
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

    /// Empties the tree and attaches it to a view: `inbox` brings what the view sends. What
    /// arrived before is replayed at once.
    pub fn attach(mut self: Pin<&mut Self>, inbox: Inbox<EagerSent<Mailbox>>) {
        // Before the tree is emptied, so that nothing takes the emptied tree for an empty view.
        self.as_mut().set_loading(true);
        self.as_mut().empty();
        self.as_mut().rust_mut().inbox = Some(inbox);
        self.drain();
    }

    /// Empties the tree and forgets its view.
    pub fn detach(mut self: Pin<&mut Self>) {
        self.as_mut().empty();
        self.as_mut().rust_mut().inbox = None;
        self.set_loading(false);
    }

    fn set_loading(mut self: Pin<&mut Self>, loading: bool) {
        if write_if_differs(&mut self.as_mut().rust_mut().loading, loading) {
            self.loading_changed();
        }
    }

    /// Takes every row out of the tree, in one reset.
    fn empty(mut self: Pin<&mut Self>) {
        self.showing.set(true);
        replay(
            self.as_mut(),
            &REPLAYER,
            |_| Bracket::Reset,
            |shown| *shown = ShownTree::default(),
        );
        self.showing.set(false);
        self.cycle_reported.set(None);
        self.note_selected_name();
    }

    /// Selects `mailbox`, or none. The views are told of the row that held the old selection
    /// and of the row that holds the new one, for each that is shown.
    pub fn set_selected(mut self: Pin<&mut Self>, mailbox: Option<Id<Mailbox>>) {
        let old = self.selected.replace(mailbox);
        if old == mailbox {
            return;
        }
        let rows: Vec<i32> = {
            let shown = self.shown.borrow();
            [old, mailbox]
                .into_iter()
                .flatten()
                .filter_map(|id| shown.row_of(id))
                .map(qt_row)
                .collect()
        };
        for row in rows {
            let root = QModelIndex::default();
            let index = self.index(row, 0, &root);
            let roles: QList<i32> = core::iter::once(TreeRole::Selected.qt()).collect();
            self.as_mut().data_changed(&index, &index, &roles);
            after_emission(self.as_mut());
        }
        self.note_selected_name();
    }

    /// Writes the selected mailbox's name, which a change of the selection or of the mailboxes
    /// may have made another.
    fn note_selected_name(mut self: Pin<&mut Self>) {
        let name = self.selected.get().map_or_else(QString::default, |id| {
            self.shown
                .borrow()
                .name(id)
                .map_or_else(QString::default, QString::from)
        });
        if write_if_differs(&mut self.as_mut().rust_mut().selected_name, name) {
            self.selected_name_changed();
        }
    }

    /// The identifier of the mailbox at the row `row`, if the tree shows one there.
    #[must_use]
    pub fn mailbox_at(&self, row: i32) -> Option<Id<Mailbox>> {
        let at = usize::try_from(row).ok()?;
        self.shown.borrow().id(at)
    }

    /// Replays at most [`DRAIN_SLICE`] changes, then queues itself again if more may wait, so
    /// that input and painting take their turn.
    fn drain(mut self: Pin<&mut Self>) {
        let mut taken = Vec::with_capacity(DRAIN_SLICE);
        let drained = self.inbox.as_ref().map_or(Drained::Empty, |inbox| {
            inbox.drain(DRAIN_SLICE, |change| taken.push(change))
        });
        for sent in taken {
            let change = eager_diff(sent);
            let arranged = self.shown.borrow_mut().arrange(|tree| tree.apply(change));
            self.note_cycle(arranged.cycle);
            self.as_mut().show(arranged);
            // After the rows are in, so that the tree is never empty and done in between.
            self.as_mut().set_loading(false);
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
        self.note_selected_name();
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
