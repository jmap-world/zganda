// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The one place that writes the objects QML reads: each thing the core says has changed becomes a
//! property, a row or a model attached to another view.

use core::pin::Pin;

use cxx_qt::{CxxQtType as _, Threading as _};
use cxx_qt_lib::QString;
use zganda_app::{
    Change, Pane, Phase, RequestFailure, Selected, ViewFailure, WindowChange, WindowView,
};

use super::pinned::pinned;
use super::root_object::qobject::{Phase as PhaseCode, StartFailure, ZgandaRoot};
use super::session::ViewRequests;
use super::window;
use super::window_object::qobject::{Failure, ZgandaWindow};
use super::windows_model::qobject::WindowsModel;
use super::write::write_if_differs;
use crate::model::{mailbox_tree, message_list};

/// Why the receiving end of a view that a pane names is always there.
const END_COMES_FIRST: &str = "a view's outlet arrives before the change that names it";

/// Applies `changes` to the objects, in order. A value equal to the one shown emits no signal.
///
/// # Panics
///
/// When a change names a window that is not shown, or a view whose receiving end did not arrive
/// before it: the objects and the core have parted.
pub(crate) fn apply(mut root: Pin<&mut ZgandaRoot>, changes: Vec<Change>) {
    for change in changes {
        match change {
            Change::Phase(phase) => {
                // The name is written first: the window makes and announces its message once it sees
                // the code. Both come before the phase, which is never failed without them.
                let (code, name) = start_failure(phase);
                let shown = QString::from(name);
                if write_if_differs(&mut root.as_mut().rust_mut().failure_name, shown) {
                    root.as_mut().failure_name_changed();
                }
                if write_if_differs(&mut root.as_mut().rust_mut().failure_code, code) {
                    root.as_mut().failure_code_changed();
                }
                if write_if_differs(&mut root.as_mut().rust_mut().phase, phase_code(phase)) {
                    root.as_mut().phase_changed();
                }
            }
            // No object has a property for them yet.
            Change::TextSize(_) | Change::SingleKeys(_) => {}
            Change::WindowOpened(id, view) => {
                let WindowView {
                    mailboxes,
                    selected,
                    frame: _,
                } = view;
                let mut opened = window::open(id, root.handle());
                show_mailboxes(root.as_mut(), opened.pin_mut(), &mailboxes);
                show_selected(root.as_mut(), opened.pin_mut(), selected);
                windows(&root).insert(id, opened);
            }
            Change::WindowClosed(id) => windows(&root).remove(id),
            Change::Window(id, inner) => {
                let pointer = windows(&root)
                    .window(id)
                    .expect("a change names a window that is shown");
                // SAFETY: the model of windows owns the object and keeps its row while the change
                // is applied, and no other reference to it is used.
                let shown = unsafe { pinned(pointer) };
                match inner {
                    WindowChange::Mailboxes(pane) => show_mailboxes(root.as_mut(), shown, &pane),
                    WindowChange::Selected(selected) => {
                        show_selected(root.as_mut(), shown, selected);
                        #[cfg(feature = "testing")]
                        crate::testing::measure::hop_applied();
                    }
                    // The window has no property for them yet.
                    WindowChange::ReadingPane(_)
                    | WindowChange::Tree(_)
                    | WindowChange::Details(_)
                    | WindowChange::TreeWidth(_)
                    | WindowChange::ListWidth(_)
                    | WindowChange::ListHeight(_)
                    | WindowChange::Notices(_) => {}
                }
            }
        }
    }
}

/// The model of windows.
fn windows<'model>(root: &ZgandaRoot) -> Pin<&'model mut WindowsModel> {
    // SAFETY: the root owns the model and outlives each call of `apply`, which uses one such
    // reference at a time.
    unsafe { pinned(root.windows_model()) }
}

/// Shows `pane` in the window's mailbox tree.
fn show_mailboxes(root: Pin<&mut ZgandaRoot>, mut shown: Pin<&mut ZgandaWindow>, pane: &Pane) {
    let &Pane { view, failure } = pane;
    if write_if_differs(&mut shown.as_mut().rust_mut().mailboxes_view, Some(view)) {
        let end = root
            .rust_mut()
            .ends
            .mailboxes
            .remove(&view)
            .expect(END_COMES_FIRST);
        // SAFETY: the window owns the tree, and no other reference to it is used.
        let tree = unsafe { pinned(shown.mailboxes_model()) };
        let thread = tree.qt_thread();
        tree.attach(end.join(move || mailbox_tree::wake(&thread)));
    }
    if write_if_differs(
        &mut shown.as_mut().rust_mut().mailboxes_failure,
        failure_code(failure),
    ) {
        shown.mailboxes_failure_changed();
    }
}

/// Shows which mailbox is selected, and its messages in the window's list: none when no mailbox is.
fn show_selected(
    root: Pin<&mut ZgandaRoot>,
    mut shown: Pin<&mut ZgandaWindow>,
    selected: Option<Selected>,
) {
    let (mailbox, pane) = selected.map_or((None, None), |chosen| {
        let Selected { mailbox, messages } = chosen;
        (Some(mailbox), Some(messages))
    });
    let (view, failure) = pane.map_or((None, None), |messages| {
        let Pane { view, failure } = messages;
        (Some(view), failure)
    });
    // SAFETY: the window owns both models, and no other reference to either is used.
    let (tree, list) = unsafe {
        (
            pinned(shown.mailboxes_model()),
            pinned(shown.messages_model()),
        )
    };
    tree.set_selected(mailbox);
    if write_if_differs(&mut shown.as_mut().rust_mut().messages_view, view) {
        if let Some(named) = view {
            let end = root
                .rust_mut()
                .ends
                .messages
                .remove(&named)
                .expect(END_COMES_FIRST);
            let thread = list.qt_thread();
            let requests = ViewRequests {
                handle: shown.handle(),
                view: named,
            };
            list.attach(
                named,
                end.join(move || message_list::wake(&thread)),
                Box::new(requests),
            );
        } else {
            list.detach();
        }
    }
    if write_if_differs(
        &mut shown.as_mut().rust_mut().messages_failure,
        failure_code(failure),
    ) {
        shown.messages_failure_changed();
    }
}

/// The phase as QML names it.
const fn phase_code(phase: Phase) -> PhaseCode {
    match phase {
        Phase::Starting => PhaseCode::Starting,
        Phase::Ready => PhaseCode::Ready,
        Phase::NoAccount => PhaseCode::NoAccount,
        Phase::Failed(RequestFailure::Store) => PhaseCode::Failed,
    }
}

/// Why start-up failed, as QML names it, and the code's name; no name when it did not fail.
const fn start_failure(phase: Phase) -> (StartFailure, &'static str) {
    match phase {
        Phase::Starting | Phase::Ready | Phase::NoAccount => (StartFailure::NoFailure, ""),
        // A request that failed is the same to the user as data that could not be read.
        Phase::Failed(failure @ RequestFailure::Store) => (StartFailure::Data, failure.name()),
    }
}

/// A pane's failure as QML names it.
const fn failure_code(failure: Option<ViewFailure>) -> Failure {
    match failure {
        None => Failure::NoFailure,
        Some(ViewFailure::TooManyRows) => Failure::TooManyRows,
        Some(ViewFailure::TooManyHeld) => Failure::TooManyHeld,
        Some(ViewFailure::TooManyViews) => Failure::TooManyViews,
        Some(ViewFailure::Store) => Failure::Store,
        Some(ViewFailure::Closed) => Failure::Closed,
    }
}
