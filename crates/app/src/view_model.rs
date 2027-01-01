// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a shell shows, and what differs between two of its values.
//!
//! It names views by their identifiers and never carries a row: a shell reads the rows from the
//! view itself.

use std::collections::BTreeMap;

use zganda_domain::entity::Mailbox;
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_kit::{Compare, compare};

use crate::failure::{RequestFailure, ViewFailure};
use crate::window::WindowId;

/// What a shell shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewModel {
    /// Where start-up is.
    pub phase: Phase,
    /// The open windows.
    pub windows: BTreeMap<WindowId, WindowView>,
}

/// Where start-up is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Start-up is not finished.
    Starting,
    /// There is an account to show, and windows can be opened.
    Ready,
    /// The store holds no account.
    NoAccount,
    /// Start-up could not finish.
    Failed(RequestFailure),
}

/// What one window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowView {
    /// The view of the account's mailboxes.
    pub mailboxes: Pane,
    /// The mailbox the user chose in this window, if any.
    pub selected: Option<Selected>,
}

/// A part of a window that shows the rows of one view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pane {
    /// The view the rows come from.
    pub view: Id<ViewDefinition>,
    /// Why the view shows nothing new, if it failed.
    pub failure: Option<ViewFailure>,
}

/// A chosen mailbox, with the pane that shows its messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selected {
    /// The chosen mailbox.
    pub mailbox: Id<Mailbox>,
    /// The messages of the mailbox.
    pub messages: Pane,
}

/// One thing that differs between two view models, with its new value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// The phase is another.
    Phase(Phase),
    /// A window is there that was not.
    WindowOpened(WindowId, WindowView),
    /// A window is gone.
    WindowClosed(WindowId),
    /// Something differs in a window that is still there.
    Window(WindowId, WindowChange),
}

/// One thing that differs in a window, with its new value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowChange {
    /// The pane of the mailboxes is another. Its view may be the same as before, as when only
    /// its failure changed, so a shell compares the view before it attaches a list to it again.
    Mailboxes(Pane),
    /// The chosen mailbox or its pane is another. The pane's view may be the same as before, as
    /// when only its failure changed, so a shell compares the view before it attaches a list to
    /// it again.
    Selected(Option<Selected>),
}

impl Compare for ViewModel {
    type Change = Change;

    fn changes(&self, newer: &Self) -> Vec<Change> {
        let Self { phase, windows } = self;
        let Self {
            phase: newer_phase,
            windows: newer_windows,
        } = newer;
        let mut changes = Vec::new();
        compare::field(phase, newer_phase, Change::Phase, &mut changes);
        compare::keyed(
            windows,
            newer_windows,
            Change::WindowOpened,
            Change::WindowClosed,
            Change::Window,
            &mut changes,
        );
        changes
    }
}

impl Compare for WindowView {
    type Change = WindowChange;

    fn changes(&self, newer: &Self) -> Vec<WindowChange> {
        let Self {
            mailboxes,
            selected,
        } = self;
        let Self {
            mailboxes: newer_mailboxes,
            selected: newer_selected,
        } = newer;
        let mut changes = Vec::new();
        compare::field(
            mailboxes,
            newer_mailboxes,
            WindowChange::Mailboxes,
            &mut changes,
        );
        compare::field(
            selected,
            newer_selected,
            WindowChange::Selected,
            &mut changes,
        );
        changes
    }
}

/// Applies a change to a view model, as a shell does to its own state. The tests use it to hold
/// the comparison to its laws.
#[cfg(test)]
pub(crate) fn apply(view_model: &mut ViewModel, change: Change) {
    match change {
        Change::Phase(phase) => view_model.phase = phase,
        Change::WindowOpened(window, shown) => {
            let _: Option<WindowView> = view_model.windows.insert(window, shown);
        }
        Change::WindowClosed(window) => {
            let _: Option<WindowView> = view_model.windows.remove(&window);
        }
        Change::Window(window, inner) => {
            let shown = view_model
                .windows
                .get_mut(&window)
                .expect("an inner change names a window that is there");
            match inner {
                WindowChange::Mailboxes(mailboxes) => shown.mailboxes = mailboxes,
                WindowChange::Selected(selected) => shown.selected = selected,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;

    use super::*;

    fn id<K>(raw: u64) -> Id<K> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    fn window(raw: u64) -> WindowId {
        WindowId::new(NonZeroU64::new(raw).expect("a test identifier is not zero"))
    }

    fn pane(view: u64) -> Pane {
        Pane {
            view: id(view),
            failure: None,
        }
    }

    // Every window made here shows the same mailbox, through views of its own.
    fn window_view(mailboxes_view: u64, messages_view: u64) -> WindowView {
        WindowView {
            mailboxes: pane(mailboxes_view),
            selected: Some(Selected {
                mailbox: id(1),
                messages: pane(messages_view),
            }),
        }
    }

    fn ready<const N: usize>(windows: [(WindowId, WindowView); N]) -> ViewModel {
        ViewModel {
            phase: Phase::Ready,
            windows: BTreeMap::from(windows),
        }
    }

    #[test]
    fn a_changed_window_names_that_window_alone() {
        let older = ready([
            (window(1), window_view(1, 2)),
            (window(2), window_view(3, 4)),
        ]);
        let moved = Some(Selected {
            mailbox: id(2),
            messages: pane(5),
        });
        let newer = ready([
            (window(1), window_view(1, 2)),
            (
                window(2),
                WindowView {
                    selected: moved.clone(),
                    ..window_view(3, 4)
                },
            ),
        ]);
        assert_eq!(
            older.changes(&newer),
            [Change::Window(window(2), WindowChange::Selected(moved))]
        );
    }

    #[test]
    fn a_failed_pane_changes_only_its_field() {
        let failed = Pane {
            failure: Some(ViewFailure::TooManyViews),
            ..pane(1)
        };
        let older = ready([(window(1), window_view(1, 2))]);
        let newer = ready([(
            window(1),
            WindowView {
                mailboxes: failed.clone(),
                ..window_view(1, 2)
            },
        )]);
        assert_eq!(
            older.changes(&newer),
            [Change::Window(window(1), WindowChange::Mailboxes(failed))]
        );
    }

    #[test]
    fn a_window_closed_and_another_opened_in_one_step() {
        let older = ready([(window(1), window_view(1, 2))]);
        let newer = ready([(window(2), window_view(3, 4))]);
        assert_eq!(
            older.changes(&newer),
            [
                Change::WindowClosed(window(1)),
                Change::WindowOpened(window(2), window_view(3, 4)),
            ]
        );
    }
}

#[cfg(test)]
mod props {
    use std::num::NonZeroU64;

    use proptest::collection::btree_map;
    use proptest::option;
    use proptest::prelude::*;
    use proptest::sample::select;

    use super::*;

    // Identifiers and codes come from small ranges, so that two view models often share a
    // window or a whole field.
    fn numbers() -> impl Strategy<Value = NonZeroU64> {
        (1..5_u64).prop_map(|raw| NonZeroU64::new(raw).expect("the range starts at one"))
    }

    fn ids<K>() -> impl Strategy<Value = Id<K>> {
        numbers().prop_map(|number| {
            Id::from_raw(number.get()).expect("a number that is not zero is an identifier")
        })
    }

    fn panes() -> impl Strategy<Value = Pane> {
        let failures = select(vec![
            ViewFailure::TooManyRows,
            ViewFailure::TooManyHeld,
            ViewFailure::TooManyViews,
            ViewFailure::Store,
            ViewFailure::Closed,
        ]);
        (ids(), option::of(failures)).prop_map(|(view, failure)| Pane { view, failure })
    }

    fn window_views() -> impl Strategy<Value = WindowView> {
        let selections =
            (ids(), panes()).prop_map(|(mailbox, messages)| Selected { mailbox, messages });
        (panes(), option::of(selections)).prop_map(|(mailboxes, selected)| WindowView {
            mailboxes,
            selected,
        })
    }

    fn view_models() -> impl Strategy<Value = ViewModel> {
        let phases = select(vec![
            Phase::Starting,
            Phase::Ready,
            Phase::NoAccount,
            Phase::Failed(RequestFailure::Store),
        ]);
        let maps = btree_map(numbers().prop_map(WindowId::new), window_views(), 0..=4);
        (phases, maps).prop_map(|(phase, windows)| ViewModel { phase, windows })
    }

    proptest! {
        #[test]
        fn the_older_value_with_the_changes_applied_is_the_newer(
            older in view_models(),
            newer in view_models(),
        ) {
            let mut applied = older.clone();
            for change in older.changes(&newer) {
                apply(&mut applied, change);
            }
            prop_assert_eq!(applied, newer);
        }

        #[test]
        fn equal_values_give_no_change(view_model in view_models()) {
            prop_assert_eq!(view_model.changes(&view_model.clone()), []);
        }

        #[test]
        fn each_change_alone_alters_the_older_value(
            older in view_models(),
            newer in view_models(),
        ) {
            for change in older.changes(&newer) {
                let mut applied = older.clone();
                apply(&mut applied, change);
                prop_assert_ne!(&applied, &older);
            }
        }

        #[test]
        fn changes_come_in_declared_and_key_order(
            older in view_models(),
            newer in view_models(),
        ) {
            // The phase's change has no window, and `None` sorts before every window.
            let places: Vec<Option<(WindowId, u8)>> = older
                .changes(&newer)
                .iter()
                .map(|change| match change {
                    Change::Phase(_) => None,
                    Change::WindowOpened(window, _)
                    | Change::WindowClosed(window)
                    | Change::Window(window, WindowChange::Mailboxes(_)) => Some((*window, 0)),
                    Change::Window(window, WindowChange::Selected(_)) => Some((*window, 1)),
                })
                .collect();
            prop_assert!(places.is_sorted_by(|before, after| before < after), "{places:?}");
        }
    }
}
