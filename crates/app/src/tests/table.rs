// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One test for each case of what `update` does.

use zganda_domain::mailbox_role::{KnownRole, MailboxRole};
use zganda_domain::view::ViewDefinition;
use zganda_kit::testing::ByHand;
use zganda_kit::{App as _, Compare as _, Core};

use super::support::{
    account, answer, asking_accounts, asking_inbox, mailbox, mailboxes_of, messages_of, pane, pass,
    ready, shown, step, text_size, view, window, window_view,
};
use crate::event::Answer;
use crate::{
    Change, Client, CloseView, Details, Divider, Effect, Event, FindMailbox, Folder, Frame, Model,
    Notice, OpenFolder, OpenView, Pane, Phase, ReadingPane, Replied, RequestFailure, Selected,
    SingleKeys, Span, TreePane, ViewFailure, ViewModel, WindowChange, WindowView, Zoom,
};

fn opened(raw: u64, definition: ViewDefinition) -> Effect {
    Effect::OpenView(OpenView {
        view: view(raw),
        definition,
    })
}

fn closed(raw: u64) -> Effect {
    Effect::CloseView(CloseView { view: view(raw) })
}

fn select(raw_window: u64, raw_mailbox: u64) -> Event {
    Event::MailboxSelected {
        window: window(raw_window),
        mailbox: mailbox(raw_mailbox),
    }
}

fn view_failed(raw: u64) -> Event {
    view_failed_with(raw, ViewFailure::TooManyRows)
}

fn view_failed_with(raw: u64, failure: ViewFailure) -> Event {
    Event::ViewFailed {
        view: view(raw),
        failure,
    }
}

fn divider_moved(raw_window: u64, divider: Divider, tenths: u16) -> Event {
    Event::DividerMoved {
        window: window(raw_window),
        divider,
        tenths,
    }
}

fn log_folder_asked(raw_window: Option<u64>) -> Event {
    Event::FolderAsked {
        window: raw_window.map(window),
        folder: Folder::Log,
    }
}

fn log_folder_not_opened(raw_window: Option<u64>) -> Event {
    Event::FolderNotOpened {
        window: raw_window.map(window),
        folder: Folder::Log,
    }
}

/// One event of each kind that is about the frame, the notices or the failed panes of a window.
/// Each of them would change a window that is there, or ask for something, in some state of it.
fn frame_events(raw_window: u64) -> [Event; 8] {
    let about = window(raw_window);
    [
        Event::ReadingPanePlaced {
            window: about,
            place: ReadingPane::Below,
        },
        Event::TreeShown {
            window: about,
            tree: TreePane::Hidden,
        },
        Event::DetailsSet {
            window: about,
            details: Details::Open,
        },
        divider_moved(raw_window, Divider::Tree, 200),
        Event::ReconnectAsked(about),
        log_folder_asked(Some(raw_window)),
        log_folder_not_opened(Some(raw_window)),
        Event::NoticeDismissed {
            window: about,
            notice: Notice::LogFolderNotOpened,
        },
    ]
}

fn failed_pane(raw: u64) -> Pane {
    Pane {
        failure: Some(ViewFailure::TooManyRows),
        ..pane(raw)
    }
}

/// The model in each state before start-up is ready, and in those that never become ready.
fn not_ready() -> [(&'static str, Model); 5] {
    let (asking, _, _) = asking_accounts();
    let answered = |listed| {
        let mut model = asking.clone();
        pass(
            &mut model,
            &mut ByHand::new(),
            Event::Replied(Replied(Answer::Accounts(listed))),
        );
        model
    };
    let no_account = answered(Ok(Vec::new()));
    let failed = answered(Err(RequestFailure::Store));

    [
        ("not started", Model::default()),
        ("asking for the accounts", asking),
        ("asking for the inbox", asking_inbox().0),
        ("no account", no_account),
        ("failed", failed),
    ]
}

/// Asserts that an event asks for nothing and leaves the model as it was.
fn changes_nothing(model: &mut Model, by_hand: &mut ByHand<Event>, event: Event, case: &str) {
    let before = model.clone();
    let effects = step(model, by_hand, event);
    assert_eq!(effects, Vec::new(), "no effect: {case}");
    assert_eq!(*model, before, "the model is as it was: {case}");
}

#[test]
fn start_up_asks_for_the_accounts_then_the_inbox_then_opens_a_window() {
    let mut model = Model::default();
    let mut by_hand = ByHand::new();

    let starting = by_hand.take(Client.update(Event::Started, &mut model));
    let [Effect::ListAccounts(accounts)] = starting.as_slice() else {
        panic!("one request for the accounts: {starting:?}");
    };
    assert_eq!(Client.view(&model).phase, Phase::Starting, "still starting");

    let listed = by_hand
        .event(accounts.resolve(Ok(vec![account(7), account(9)])))
        .expect("the request is pending");
    let listing = by_hand.take(Client.update(listed, &mut model));
    let [Effect::FindMailbox(inbox)] = listing.as_slice() else {
        panic!("one request for the inbox: {listing:?}");
    };
    assert_eq!(
        inbox.operation(),
        &FindMailbox {
            account: account(7),
            role: MailboxRole::Known(KnownRole::Inbox)
        },
        "the first account's inbox"
    );
    assert_eq!(Client.view(&model).phase, Phase::Starting, "still starting");

    let found = by_hand
        .event(inbox.resolve(Ok(Some(mailbox(3)))))
        .expect("the request is pending");
    let effects = by_hand.take(Client.update(found, &mut model));
    assert_eq!(
        effects,
        vec![
            opened(1, mailboxes_of(account(7))),
            opened(2, messages_of(mailbox(3))),
        ],
        "the mailbox view, then the inbox's messages"
    );
    assert_eq!(
        Client.view(&model),
        shown([(window(1), window_view(1, Some((3, 2))))]),
        "ready, with one window on the inbox"
    );
}

#[test]
fn no_account_ends_the_start_up() {
    let (mut model, mut by_hand, accounts) = asking_accounts();

    let effects = answer(&mut model, &mut by_hand, accounts.resolve(Ok(Vec::new())));

    assert_eq!(effects, Vec::new(), "nothing more is asked");
    assert_eq!(
        Client.view(&model),
        ViewModel {
            phase: Phase::NoAccount,
            ..shown([])
        }
    );
}

#[test]
fn a_failure_listing_the_accounts_is_shown_as_its_code() {
    let (mut model, mut by_hand, accounts) = asking_accounts();

    let effects = answer(
        &mut model,
        &mut by_hand,
        accounts.resolve(Err(RequestFailure::Store)),
    );

    assert_eq!(effects, Vec::new(), "nothing more is asked");
    assert_eq!(
        Client.view(&model),
        ViewModel {
            phase: Phase::Failed(RequestFailure::Store),
            ..shown([])
        }
    );
}

#[test]
fn a_failure_finding_the_inbox_is_shown_as_its_code() {
    let (mut model, mut by_hand, inbox) = asking_inbox();

    let effects = answer(
        &mut model,
        &mut by_hand,
        inbox.resolve(Err(RequestFailure::Store)),
    );

    assert_eq!(effects, Vec::new(), "nothing more is asked");
    assert_eq!(
        Client.view(&model),
        ViewModel {
            phase: Phase::Failed(RequestFailure::Store),
            ..shown([])
        }
    );
}

#[test]
fn an_account_with_no_inbox_opens_a_window_with_no_selection() {
    let (mut model, mut by_hand, inbox) = asking_inbox();

    let effects = answer(&mut model, &mut by_hand, inbox.resolve(Ok(None)));

    assert_eq!(effects, vec![opened(1, mailboxes_of(account(7)))]);
    assert_eq!(
        Client.view(&model),
        shown([(window(1), window_view(1, None))])
    );
}

#[test]
fn a_second_window_takes_the_next_identifiers() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));

    let effects = step(&mut model, &mut by_hand, Event::WindowRequested);

    assert_eq!(
        effects,
        vec![
            opened(3, mailboxes_of(account(7))),
            opened(4, messages_of(mailbox(3))),
        ]
    );
    assert_eq!(
        Client.view(&model),
        shown([
            (window(1), window_view(1, Some((3, 2)))),
            (window(2), window_view(3, Some((3, 4)))),
        ])
    );
}

#[test]
fn the_first_selection_opens_a_message_view() {
    let (mut model, mut by_hand) = ready(None);

    let effects = step(&mut model, &mut by_hand, select(1, 5));

    assert_eq!(effects, vec![opened(2, messages_of(mailbox(5)))]);
    assert_eq!(
        Client.view(&model),
        shown([(window(1), window_view(1, Some((5, 2))))])
    );
}

#[test]
fn another_mailbox_closes_the_old_view_before_opening_the_new() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));

    let effects = step(&mut model, &mut by_hand, select(1, 5));

    assert_eq!(effects, vec![closed(2), opened(3, messages_of(mailbox(5)))]);
    assert_eq!(
        Client.view(&model),
        shown([(window(1), window_view(1, Some((5, 3))))])
    );
}

#[test]
fn a_new_selection_drops_the_old_view_s_failure() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(&mut model, &mut by_hand, view_failed(2));

    let effects = step(&mut model, &mut by_hand, select(1, 5));

    assert_eq!(effects, vec![closed(2), opened(3, messages_of(mailbox(5)))]);
    assert_eq!(
        Client.view(&model),
        shown([(window(1), window_view(1, Some((5, 3))))])
    );
}

#[test]
fn the_same_mailbox_asks_for_nothing() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));

    changes_nothing(&mut model, &mut by_hand, select(1, 3), "the same mailbox");
}

#[test]
fn the_same_mailbox_opens_a_failed_message_view_again() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(&mut model, &mut by_hand, view_failed(2));

    let effects = step(&mut model, &mut by_hand, select(1, 3));

    assert_eq!(effects, vec![closed(2), opened(3, messages_of(mailbox(3)))]);
    assert_eq!(
        Client.view(&model),
        shown([(window(1), window_view(1, Some((3, 3))))])
    );
}

#[test]
fn closing_a_window_closes_both_its_views() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));

    let effects = step(&mut model, &mut by_hand, Event::WindowClosed(window(1)));

    assert_eq!(effects, vec![closed(1), closed(2)]);
    assert_eq!(
        Client.view(&model),
        shown([]),
        "still ready, with no window"
    );
}

#[test]
fn closing_a_window_with_no_selection_closes_its_one_view() {
    let (mut model, mut by_hand) = ready(None);

    let effects = step(&mut model, &mut by_hand, Event::WindowClosed(window(1)));

    assert_eq!(effects, vec![closed(1)]);
    assert_eq!(Client.view(&model), shown([]));
}

#[test]
fn a_failed_mailbox_view_marks_its_pane() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));

    let effects = step(&mut model, &mut by_hand, view_failed(1));

    assert_eq!(effects, Vec::new(), "nothing is retried");
    assert_eq!(
        Client.view(&model),
        shown([(
            window(1),
            WindowView {
                mailboxes: failed_pane(1),
                ..window_view(1, Some((3, 2)))
            }
        )])
    );
}

#[test]
fn a_failed_message_view_marks_its_pane() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));

    let effects = step(&mut model, &mut by_hand, view_failed(2));

    assert_eq!(effects, Vec::new(), "nothing is retried");
    assert_eq!(
        Client.view(&model),
        shown([(
            window(1),
            WindowView {
                selected: Some(Selected {
                    mailbox: mailbox(3),
                    messages: failed_pane(2),
                }),
                ..window_view(1, None)
            }
        )])
    );
}

#[test]
fn a_failed_view_is_still_closed_with_its_window() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(&mut model, &mut by_hand, view_failed(1));
    pass(&mut model, &mut by_hand, view_failed(2));

    let effects = step(&mut model, &mut by_hand, Event::WindowClosed(window(1)));

    assert_eq!(effects, vec![closed(1), closed(2)]);
    assert_eq!(Client.view(&model), shown([]));
}

#[test]
fn two_windows_on_one_mailbox_are_apart() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(&mut model, &mut by_hand, Event::WindowRequested);
    let before = Client.view(&model);
    let other = window_view(3, Some((3, 4)));

    let mut closing = model.clone();
    let closing_effects = step(&mut closing, &mut by_hand, Event::WindowClosed(window(1)));
    assert_eq!(closing_effects, vec![closed(1), closed(2)], "its own views");
    let closing_after = Client.view(&closing);
    assert_eq!(closing_after, shown([(window(2), other.clone())]));
    assert_eq!(
        before.changes(&closing_after),
        [Change::WindowClosed(window(1))]
    );

    let mut failing = model.clone();
    let failing_effects = step(&mut failing, &mut by_hand, view_failed(2));
    assert_eq!(failing_effects, Vec::new(), "nothing is retried");
    let failing_after = Client.view(&failing);
    let failed = Some(Selected {
        mailbox: mailbox(3),
        messages: failed_pane(2),
    });
    assert_eq!(
        failing_after,
        shown([
            (
                window(1),
                WindowView {
                    selected: failed.clone(),
                    ..window_view(1, None)
                }
            ),
            (window(2), other.clone()),
        ])
    );
    assert_eq!(
        before.changes(&failing_after),
        [Change::Window(window(1), WindowChange::Selected(failed))]
    );

    let mut moving = model.clone();
    let moving_effects = step(&mut moving, &mut by_hand, select(1, 5));
    assert_eq!(
        moving_effects,
        vec![closed(2), opened(5, messages_of(mailbox(5)))]
    );
    let moving_after = Client.view(&moving);
    let moved = window_view(1, Some((5, 5)));
    assert_eq!(
        moving_after,
        shown([(window(1), moved.clone()), (window(2), other)])
    );
    assert_eq!(
        before.changes(&moving_after),
        [Change::Window(
            window(1),
            WindowChange::Selected(moved.selected)
        )]
    );
}

#[test]
fn a_window_opened_after_one_closed_takes_new_identifiers() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(&mut model, &mut by_hand, Event::WindowClosed(window(1)));

    let effects = step(&mut model, &mut by_hand, Event::WindowRequested);

    assert_eq!(
        effects,
        vec![
            opened(3, mailboxes_of(account(7))),
            opened(4, messages_of(mailbox(3))),
        ]
    );
    assert_eq!(
        Client.view(&model),
        shown([(window(2), window_view(3, Some((3, 4))))])
    );
}

#[test]
fn events_before_the_start_up_is_ready_change_nothing() {
    for (state, mut model) in not_ready() {
        let others = [
            Event::WindowRequested,
            Event::WindowClosed(window(1)),
            select(1, 3),
            view_failed(1),
        ];
        for event in others.into_iter().chain(frame_events(1)) {
            let case = format!("{event:?} while {state}");
            changes_nothing(&mut model, &mut ByHand::new(), event, &case);
        }
    }
}

#[test]
fn a_second_start_changes_nothing() {
    let [_not_started, others @ ..] = not_ready();
    let (at_ready, _) = ready(Some(mailbox(3)));

    for (state, mut model) in others.into_iter().chain([("ready", at_ready)]) {
        changes_nothing(&mut model, &mut ByHand::new(), Event::Started, state);
    }
}

#[test]
fn an_event_for_a_closed_window_changes_nothing() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(&mut model, &mut by_hand, Event::WindowClosed(window(1)));

    // Window 1 has closed; window 9 was never open.
    for raw in [1, 9] {
        let others = [Event::WindowClosed(window(raw)), select(raw, 5)];
        for event in others.into_iter().chain(frame_events(raw)) {
            let case = format!("{event:?}");
            changes_nothing(&mut model, &mut by_hand, event, &case);
        }
    }
}

#[test]
fn a_failure_for_a_closed_view_changes_nothing() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(&mut model, &mut by_hand, select(1, 5));
    changes_nothing(
        &mut model,
        &mut by_hand,
        view_failed(2),
        "the old message view",
    );
    assert_eq!(
        Client.view(&model),
        shown([(window(1), window_view(1, Some((5, 3))))]),
        "the new pane has no failure"
    );
    changes_nothing(
        &mut model,
        &mut by_hand,
        view_failed(9),
        "a view never opened",
    );

    pass(&mut model, &mut by_hand, Event::WindowClosed(window(1)));
    for raw in [1, 3] {
        changes_nothing(
            &mut model,
            &mut by_hand,
            view_failed(raw),
            "a view of a closed window",
        );
    }
}

/// Two windows on mailbox 3: the first has views 1 and 2, the second views 3 and 4.
fn two_windows() -> (Model, ByHand<Event>) {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(&mut model, &mut by_hand, Event::WindowRequested);
    (model, by_hand)
}

/// Gives the events to a core with two windows, one after another, and asserts that each asks for
/// nothing and leaves the first window with the frame beside it, and all else as it was.
fn frame_becomes<const N: usize>(steps: [(Event, Frame); N]) {
    let (mut model, mut by_hand) = two_windows();
    for (event, frame) in steps {
        let case = format!("{event:?}");
        let effects = step(&mut model, &mut by_hand, event);
        assert_eq!(effects, Vec::new(), "no effect: {case}");
        let first = WindowView {
            frame,
            ..window_view(1, Some((3, 2)))
        };
        assert_eq!(
            Client.view(&model),
            shown([
                (window(1), first),
                (window(2), window_view(3, Some((3, 4)))),
            ]),
            "{case}"
        );
    }
}

#[test]
fn the_reading_pane_goes_where_it_is_placed() {
    let steps = [ReadingPane::Below, ReadingPane::Hidden, ReadingPane::Beside].map(|place| {
        (
            Event::ReadingPanePlaced {
                window: window(1),
                place,
            },
            Frame {
                reading_pane: place,
                ..Frame::default()
            },
        )
    });
    frame_becomes(steps);
}

#[test]
fn the_tree_is_hidden_and_shown() {
    let steps = [TreePane::Hidden, TreePane::Shown].map(|tree| {
        (
            Event::TreeShown {
                window: window(1),
                tree,
            },
            Frame {
                tree,
                ..Frame::default()
            },
        )
    });
    frame_becomes(steps);
}

#[test]
fn the_details_panel_is_set() {
    let steps = [Details::Open, Details::Closed, Details::Automatic].map(|details| {
        (
            Event::DetailsSet {
                window: window(1),
                details,
            },
            Frame {
                details,
                ..Frame::default()
            },
        )
    });
    frame_becomes(steps);
}

#[test]
fn each_divider_moves_its_own_pane() {
    let tree_width = Divider::Tree.clamp(100);
    let list_width = Divider::List.clamp(300);
    let list_height = Some(Divider::ListBelow.clamp(120));
    frame_becomes([
        (
            divider_moved(1, Divider::Tree, 90),
            Frame {
                tree_width,
                ..Frame::default()
            },
        ),
        (
            divider_moved(1, Divider::List, 300),
            Frame {
                tree_width,
                list_width,
                ..Frame::default()
            },
        ),
        (
            divider_moved(1, Divider::ListBelow, 120),
            Frame {
                tree_width,
                list_width,
                list_height,
                ..Frame::default()
            },
        ),
    ]);
    assert_eq!(tree_width.tenths(), 100, "held to the smallest");
    assert_eq!(list_width.tenths(), 300, "within the bounds");
    assert_eq!(list_height.map(Span::tenths), Some(120));
}

#[test]
fn many_moves_of_a_divider_end_on_the_last() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    let before = Client.view(&model);

    for tenths in 201..=300 {
        let effects = step(
            &mut model,
            &mut by_hand,
            divider_moved(1, Divider::List, tenths),
        );
        assert_eq!(effects, Vec::new(), "no effect at {tenths}");
    }

    assert_eq!(
        before.changes(&Client.view(&model)),
        [Change::Window(
            window(1),
            WindowChange::ListWidth(Divider::List.clamp(300))
        )]
    );
}

#[test]
fn a_new_window_starts_from_the_defaults() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    for event in [
        Event::ReadingPanePlaced {
            window: window(1),
            place: ReadingPane::Hidden,
        },
        divider_moved(1, Divider::Tree, 200),
        log_folder_not_opened(Some(1)),
        Event::WindowRequested,
    ] {
        pass(&mut model, &mut by_hand, event);
    }

    let windows = Client.view(&model).windows;
    assert_ne!(windows[&window(1)].frame, Frame::default());
    assert_eq!(windows[&window(2)], window_view(3, Some((3, 4))));
}

#[test]
fn zooming_goes_by_steps_and_stops_at_the_ends() {
    // The text size is the program's, so it changes whether or not a window is open.
    let (at_ready, _) = ready(Some(mailbox(3)));
    for (state, mut model) in not_ready().into_iter().chain([("ready", at_ready)]) {
        let mut by_hand = ByHand::new();
        let before = Client.view(&model);
        for (zoom, times, percent) in [
            (Zoom::In, 1_u8, 110),
            (Zoom::In, 7, 200),
            (Zoom::Reset, 1, 100),
            (Zoom::Out, 1, 90),
            (Zoom::Out, 7, 80),
            (Zoom::Reset, 1, 100),
        ] {
            for _ in 0..times {
                let effects = step(&mut model, &mut by_hand, Event::Zoomed(zoom));
                assert_eq!(effects, Vec::new(), "no effect: {zoom:?} while {state}");
            }
            assert_eq!(
                Client.view(&model),
                ViewModel {
                    text_size: text_size(percent),
                    ..before.clone()
                },
                "{zoom:?} while {state}"
            );
        }
    }
}

#[test]
fn single_keys_are_off_until_set() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    let before = Client.view(&model);
    assert_eq!(before.single_keys, SingleKeys::Off, "off at start");

    for single_keys in [SingleKeys::On, SingleKeys::Off] {
        let effects = step(&mut model, &mut by_hand, Event::SingleKeysSet(single_keys));
        assert_eq!(effects, Vec::new(), "no effect: {single_keys:?}");
        assert_eq!(
            Client.view(&model),
            ViewModel {
                single_keys,
                ..before.clone()
            }
        );
    }
}

#[test]
fn reconnecting_opens_a_failed_message_view_again() {
    let (mut model, mut by_hand) = two_windows();
    pass(
        &mut model,
        &mut by_hand,
        view_failed_with(2, ViewFailure::Store),
    );

    let effects = step(&mut model, &mut by_hand, Event::ReconnectAsked(window(1)));

    assert_eq!(effects, vec![closed(2), opened(5, messages_of(mailbox(3)))]);
    assert_eq!(
        Client.view(&model),
        shown([
            (window(1), window_view(1, Some((3, 5)))),
            (window(2), window_view(3, Some((3, 4)))),
        ])
    );
    changes_nothing(
        &mut model,
        &mut by_hand,
        view_failed_with(2, ViewFailure::Store),
        "a late failure of the old view",
    );
}

#[test]
fn reconnecting_closes_every_old_view_before_it_opens_one() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    for event in [
        view_failed_with(1, ViewFailure::TooManyViews),
        view_failed_with(2, ViewFailure::TooManyHeld),
    ] {
        pass(&mut model, &mut by_hand, event);
    }

    let effects = step(&mut model, &mut by_hand, Event::ReconnectAsked(window(1)));

    assert_eq!(
        effects,
        vec![
            closed(1),
            closed(2),
            opened(3, mailboxes_of(account(7))),
            opened(4, messages_of(mailbox(3))),
        ]
    );
    assert_eq!(
        Client.view(&model),
        shown([(window(1), window_view(3, Some((3, 4))))])
    );
}

#[test]
fn reconnecting_leaves_a_failure_it_cannot_mend() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    pass(
        &mut model,
        &mut by_hand,
        view_failed_with(1, ViewFailure::Store),
    );
    pass(&mut model, &mut by_hand, view_failed(2));

    let effects = step(&mut model, &mut by_hand, Event::ReconnectAsked(window(1)));

    assert_eq!(
        effects,
        vec![closed(1), opened(3, mailboxes_of(account(7)))]
    );
    let selected = Some(Selected {
        mailbox: mailbox(3),
        messages: failed_pane(2),
    });
    assert_eq!(
        Client.view(&model),
        shown([(
            window(1),
            WindowView {
                selected,
                ..window_view(3, None)
            }
        )])
    );
    changes_nothing(
        &mut model,
        &mut by_hand,
        Event::ReconnectAsked(window(1)),
        "only a failure that cannot be mended is left",
    );
}

#[test]
fn reconnecting_with_no_failed_pane_changes_nothing() {
    let asked = Event::ReconnectAsked(window(1));
    for inbox in [Some(mailbox(3)), None] {
        let (mut model, mut by_hand) = ready(inbox);
        changes_nothing(&mut model, &mut by_hand, asked.clone(), "no pane failed");
    }

    let (mut model, mut by_hand) = two_windows();
    pass(
        &mut model,
        &mut by_hand,
        view_failed_with(4, ViewFailure::Store),
    );
    changes_nothing(
        &mut model,
        &mut by_hand,
        asked,
        "the failed pane is another window's",
    );
}

#[test]
fn a_folder_asked_for_is_to_be_opened() {
    let (at_ready, _) = ready(Some(mailbox(3)));
    let from_a_window = (at_ready.clone(), Some(1));
    // With no window the start window asks, in whatever state start-up is.
    let from_none = not_ready()
        .into_iter()
        .map(|(_, model)| model)
        .chain([at_ready])
        .map(|model| (model, None));

    for (mut model, raw_window) in from_none.chain([from_a_window]) {
        let before = model.clone();
        let effects = step(&mut model, &mut ByHand::new(), log_folder_asked(raw_window));
        assert_eq!(
            effects,
            vec![Effect::OpenFolder(OpenFolder {
                window: raw_window.map(window),
                folder: Folder::Log,
            })]
        );
        assert_eq!(model, before, "nothing is shown until it is refused");
    }
}

#[test]
fn a_folder_not_opened_is_a_notice_until_it_is_dismissed() {
    let notified = Frame {
        notices: vec![Notice::LogFolderNotOpened],
        ..Frame::default()
    };
    let dismissed = Event::NoticeDismissed {
        window: window(1),
        notice: Notice::LogFolderNotOpened,
    };
    frame_becomes([
        (log_folder_not_opened(Some(1)), notified.clone()),
        (log_folder_not_opened(Some(1)), notified),
        (dismissed.clone(), Frame::default()),
        (dismissed, Frame::default()),
    ]);
}

#[test]
fn a_folder_not_opened_for_no_window_changes_nothing() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    changes_nothing(
        &mut model,
        &mut by_hand,
        log_folder_not_opened(None),
        "no window asked",
    );
}

#[test]
#[should_panic(expected = "only when asked")]
fn a_reply_s_event_in_a_state_that_did_not_ask_stops_for_the_accounts() {
    let (mut model, mut by_hand) = ready(Some(mailbox(3)));
    let answer = Answer::Accounts(Ok(vec![account(7)]));

    pass(&mut model, &mut by_hand, Event::Replied(Replied(answer)));
}

#[test]
#[should_panic(expected = "only when asked")]
fn a_reply_s_event_in_a_state_that_did_not_ask_stops_for_the_inbox() {
    let mut model = Model::default();
    let mut by_hand = ByHand::new();
    pass(&mut model, &mut by_hand, Event::Started);
    let answer = Answer::Inbox(Ok(Some(mailbox(3))));

    pass(&mut model, &mut by_hand, Event::Replied(Replied(answer)));
}

#[test]
fn the_first_core_s_driver_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Core<Client>>();
}
