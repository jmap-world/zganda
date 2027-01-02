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

use crate::failure::{Notice, RequestFailure, ViewFailure};
use crate::frame::{Details, Frame, ReadingPane, SingleKeys, Span, TextSize, TreePane};
use crate::window::WindowId;

/// What a shell shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewModel {
    /// Where start-up is.
    pub phase: Phase,
    /// The size of the text in every window.
    pub text_size: TextSize,
    /// Whether a key pressed alone is a shortcut.
    pub single_keys: SingleKeys,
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
    /// What the user chose about the window itself, and its notices.
    pub frame: Frame,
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
    /// The text size is another.
    TextSize(TextSize),
    /// The single keys were turned on or off.
    SingleKeys(SingleKeys),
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
    /// The reading pane is in another place.
    ReadingPane(ReadingPane),
    /// The tree of mailboxes was shown or hidden.
    Tree(TreePane),
    /// The details panel is to do something else.
    Details(Details),
    /// The tree of mailboxes has another width.
    TreeWidth(Span),
    /// The message list has another width.
    ListWidth(Span),
    /// The message list has another height.
    ListHeight(Option<Span>),
    /// The notices are others.
    Notices(Vec<Notice>),
}

impl Compare for ViewModel {
    type Change = Change;

    fn changes(&self, newer: &Self) -> Vec<Change> {
        let Self {
            phase,
            text_size,
            single_keys,
            windows,
        } = self;
        let Self {
            phase: newer_phase,
            text_size: newer_text_size,
            single_keys: newer_single_keys,
            windows: newer_windows,
        } = newer;
        let mut changes = Vec::new();
        compare::field(phase, newer_phase, Change::Phase, &mut changes);
        compare::field(text_size, newer_text_size, Change::TextSize, &mut changes);
        compare::field(
            single_keys,
            newer_single_keys,
            Change::SingleKeys,
            &mut changes,
        );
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
            frame,
        } = self;
        let Self {
            mailboxes: newer_mailboxes,
            selected: newer_selected,
            frame: newer_frame,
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
        changes.extend(frame.changes(newer_frame));
        changes
    }
}

// Each field of the frame is a change of its window, since a shell shows each on its own.
impl Compare for Frame {
    type Change = WindowChange;

    fn changes(&self, newer: &Self) -> Vec<WindowChange> {
        let Self {
            reading_pane,
            tree,
            details,
            tree_width,
            list_width,
            list_height,
            notices,
        } = self;
        let mut changes = Vec::new();
        compare::field(
            reading_pane,
            &newer.reading_pane,
            WindowChange::ReadingPane,
            &mut changes,
        );
        compare::field(tree, &newer.tree, WindowChange::Tree, &mut changes);
        compare::field(details, &newer.details, WindowChange::Details, &mut changes);
        compare::field(
            tree_width,
            &newer.tree_width,
            WindowChange::TreeWidth,
            &mut changes,
        );
        compare::field(
            list_width,
            &newer.list_width,
            WindowChange::ListWidth,
            &mut changes,
        );
        compare::field(
            list_height,
            &newer.list_height,
            WindowChange::ListHeight,
            &mut changes,
        );
        compare::field(notices, &newer.notices, WindowChange::Notices, &mut changes);
        changes
    }
}

/// Applies a change to a view model, as a shell does to its own state. The tests use it to hold
/// the comparison to its laws.
#[cfg(test)]
pub(crate) fn apply(view_model: &mut ViewModel, change: Change) {
    match change {
        Change::Phase(phase) => view_model.phase = phase,
        Change::TextSize(text_size) => view_model.text_size = text_size,
        Change::SingleKeys(single_keys) => view_model.single_keys = single_keys,
        Change::WindowOpened(window, shown) => {
            drop(view_model.windows.insert(window, shown));
        }
        Change::WindowClosed(window) => {
            drop(view_model.windows.remove(&window));
        }
        Change::Window(window, inner) => {
            let shown = view_model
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
            frame: Frame::default(),
        }
    }

    fn ready<const N: usize>(windows: [(WindowId, WindowView); N]) -> ViewModel {
        ViewModel {
            phase: Phase::Ready,
            text_size: TextSize::default(),
            single_keys: SingleKeys::Off,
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
    use crate::frame::Divider;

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

    fn spans(divider: Divider) -> impl Strategy<Value = Span> {
        select(vec![100, 150, 220]).prop_map(move |tenths| divider.clamp(tenths))
    }

    fn frames() -> impl Strategy<Value = Frame> {
        let places = select(vec![
            ReadingPane::Beside,
            ReadingPane::Below,
            ReadingPane::Hidden,
        ]);
        let trees = select(vec![TreePane::Shown, TreePane::Hidden]);
        let all_details = select(vec![Details::Automatic, Details::Open, Details::Closed]);
        let all_notices = select(vec![Vec::new(), vec![Notice::LogFolderNotOpened]]);
        (
            places,
            trees,
            all_details,
            spans(Divider::Tree),
            spans(Divider::List),
            option::of(spans(Divider::ListBelow)),
            all_notices,
        )
            .prop_map(
                |(reading_pane, tree, details, tree_width, list_width, list_height, notices)| {
                    Frame {
                        reading_pane,
                        tree,
                        details,
                        tree_width,
                        list_width,
                        list_height,
                        notices,
                    }
                },
            )
    }

    fn window_views() -> impl Strategy<Value = WindowView> {
        let selections =
            (ids(), panes()).prop_map(|(mailbox, messages)| Selected { mailbox, messages });
        (panes(), option::of(selections), frames()).prop_map(|(mailboxes, selected, frame)| {
            WindowView {
                mailboxes,
                selected,
                frame,
            }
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
        let start = TextSize::default();
        let sizes = select(vec![start.smaller(), start, start.larger()]);
        let keys = select(vec![SingleKeys::Off, SingleKeys::On]);
        (phases, sizes, keys, maps).prop_map(|(phase, text_size, single_keys, windows)| ViewModel {
            phase,
            text_size,
            single_keys,
            windows,
        })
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
            // A change of the program has no window, and `None` sorts before every window.
            let places: Vec<(Option<WindowId>, u8)> = older
                .changes(&newer)
                .iter()
                .map(|change| match change {
                    Change::Phase(_) => (None, 0),
                    Change::TextSize(_) => (None, 1),
                    Change::SingleKeys(_) => (None, 2),
                    Change::WindowOpened(window, _) | Change::WindowClosed(window) => {
                        (Some(*window), 0)
                    }
                    Change::Window(window, inner) => {
                        let place = match inner {
                            WindowChange::Mailboxes(_) => 0,
                            WindowChange::Selected(_) => 1,
                            WindowChange::ReadingPane(_) => 2,
                            WindowChange::Tree(_) => 3,
                            WindowChange::Details(_) => 4,
                            WindowChange::TreeWidth(_) => 5,
                            WindowChange::ListWidth(_) => 6,
                            WindowChange::ListHeight(_) => 7,
                            WindowChange::Notices(_) => 8,
                        };
                        (Some(*window), place)
                    }
                })
                .collect();
            prop_assert!(places.is_sorted_by(|before, after| before < after), "{places:?}");
        }
    }
}
