// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The core against a reference that keeps what a shell should see, written as plainly as the
//! table of what each event does. The reference shares no code with the core: a fault in one of
//! them shows as a difference.

use proptest::prelude::*;
use proptest::sample::select;
use proptest::strategy::Union;
use proptest_state_machine::{ReferenceStateMachine, StateMachineTest, prop_state_machine};
use zganda_domain::entity::{Account, Mailbox};
use zganda_domain::id::Id;
use zganda_domain::mailbox_role::{KnownRole, MailboxRole};
use zganda_kit::App as _;

use super::support::{
    Driven, Turn, account, mailbox, mailboxes_of, messages_of, pane, shown, text_size, view,
    window, window_view,
};
use crate::view_model::apply;
use crate::{
    Client, CloseView, Details, Divider, Effect, Event, FindMailbox, Folder, Frame, ListAccounts,
    Notice, OpenFolder, OpenView, Phase, ReadingPane, RequestFailure, Selected, SingleKeys,
    TreePane, ViewFailure, ViewModel, WindowId, Zoom,
};

/// An effect as the reference writes it: a request is its identifier and its operation.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Wanted {
    Open(OpenView),
    Close(CloseView),
    Accounts(u64, ListAccounts),
    Inbox(u64, FindMailbox),
    Folder(OpenFolder),
}

fn written(effect: &Effect) -> Wanted {
    match effect {
        Effect::OpenView(operation) => Wanted::Open(operation.clone()),
        Effect::CloseView(operation) => Wanted::Close(operation.clone()),
        Effect::ListAccounts(request) => {
            Wanted::Accounts(request.id().get(), request.operation().clone())
        }
        Effect::FindMailbox(request) => {
            Wanted::Inbox(request.id().get(), request.operation().clone())
        }
        Effect::OpenFolder(operation) => Wanted::Folder(operation.clone()),
    }
}

/// The percentages the text size goes through.
const SIZES: [u16; 8] = [80, 90, 100, 110, 125, 150, 175, 200];

/// How far start-up is, and with it the request that is pending, if any.
#[derive(Debug, Clone, Copy)]
enum Stage {
    NotStarted,
    AskingAccounts,
    AskingInbox(Id<Account>),
    Ready(Id<Account>, Option<Id<Mailbox>>),
    /// There is no account, or a request of the start-up failed.
    Over,
}

/// What the core should show and have asked.
#[derive(Debug, Clone)]
pub(super) struct Expected {
    stage: Stage,
    shown: ViewModel,
    /// The identifiers given to requests, to windows and to views, each counted from one.
    requests_made: u64,
    windows_made: u64,
    views_made: u64,
    /// The effects of the last turn.
    effects: Vec<Wanted>,
}

impl Expected {
    fn new() -> Self {
        Self {
            stage: Stage::NotStarted,
            shown: ViewModel {
                phase: Phase::Starting,
                ..shown([])
            },
            requests_made: 0,
            windows_made: 0,
            views_made: 0,
            effects: Vec::new(),
        }
    }

    fn event(&mut self, event: &Event) {
        match *event {
            Event::Started => self.start(),
            Event::WindowRequested => self.request_window(),
            Event::WindowClosed(closed) => self.close(closed),
            Event::MailboxSelected {
                window: chosen_in,
                mailbox: chosen,
            } => self.select(chosen_in, chosen),
            Event::ViewFailed {
                view: failed,
                failure,
            } => {
                for shown in self.shown.windows.values_mut() {
                    if shown.mailboxes.view == failed {
                        shown.mailboxes.failure = Some(failure);
                    }
                    if let Some(selected) = &mut shown.selected
                        && selected.messages.view == failed
                    {
                        selected.messages.failure = Some(failure);
                    }
                }
            }
            Event::ReadingPanePlaced {
                window: about,
                place,
            } => self.frame(about, |frame| frame.reading_pane = place),
            Event::TreeShown {
                window: about,
                tree,
            } => self.frame(about, |frame| frame.tree = tree),
            Event::DetailsSet {
                window: about,
                details,
            } => self.frame(about, |frame| frame.details = details),
            Event::DividerMoved {
                window: about,
                divider,
                tenths,
            } => self.frame(about, |frame| match divider {
                Divider::Tree => frame.tree_width = divider.clamp(tenths.clamp(100, 250)),
                Divider::List => frame.list_width = divider.clamp(tenths.clamp(160, 2_000)),
                Divider::ListBelow => {
                    frame.list_height = Some(divider.clamp(tenths.clamp(80, 2_000)));
                }
            }),
            Event::Zoomed(zoom) => self.zoom(zoom),
            Event::SingleKeysSet(single_keys) => self.shown.single_keys = single_keys,
            Event::ReconnectAsked(about) => self.reconnect(about),
            Event::FolderAsked {
                window: about,
                folder,
            } => {
                if about.is_none_or(|asking| self.shown.windows.contains_key(&asking)) {
                    self.effects.push(Wanted::Folder(OpenFolder {
                        window: about,
                        folder,
                    }));
                }
            }
            Event::FolderNotOpened {
                window: about,
                folder: Folder::Log,
            } => {
                if let Some(asking) = about {
                    self.frame(asking, |frame| {
                        frame.notices = vec![Notice::LogFolderNotOpened];
                    });
                }
            }
            Event::NoticeDismissed {
                window: about,
                notice: Notice::LogFolderNotOpened,
            } => self.frame(about, |frame| frame.notices.clear()),
            Event::Replied(_) => unreachable!("a reply is a turn of its own"),
        }
    }

    /// Changes the frame of a window, if it is there.
    fn frame(&mut self, about: WindowId, change: impl FnOnce(&mut Frame)) {
        if let Some(there) = self.shown.windows.get_mut(&about) {
            change(&mut there.frame);
        }
    }

    fn zoom(&mut self, zoom: Zoom) {
        let now = self.shown.text_size.percent();
        let next = match zoom {
            Zoom::In => SIZES.into_iter().find(|&size| size > now),
            Zoom::Out => SIZES.into_iter().rfind(|&size| size < now),
            Zoom::Reset => Some(100),
        };
        if let Some(percent) = next {
            self.shown.text_size = text_size(percent);
        }
    }

    /// Opens the failed views of a window again, the mailboxes first, once the old ones are closed.
    fn reconnect(&mut self, about: WindowId) {
        let Stage::Ready(account, _) = self.stage else {
            return;
        };
        let Some(there) = self.shown.windows.get_mut(&about) else {
            return;
        };
        let messages = there
            .selected
            .as_mut()
            .map(|selected| (&mut selected.messages, messages_of(selected.mailbox)));
        let mut opens = Vec::new();
        for (failed, definition) in std::iter::once((&mut there.mailboxes, mailboxes_of(account)))
            .chain(messages)
            .filter(|(shown_pane, _)| shown_pane.failure == Some(ViewFailure::Store))
        {
            self.effects
                .push(Wanted::Close(CloseView { view: failed.view }));
            self.views_made = self.views_made.saturating_add(1);
            *failed = pane(self.views_made);
            opens.push(Wanted::Open(OpenView {
                view: failed.view,
                definition,
            }));
        }
        self.effects.extend(opens);
    }

    fn start(&mut self) {
        if matches!(self.stage, Stage::NotStarted) {
            self.requests_made = self.requests_made.saturating_add(1);
            self.effects
                .push(Wanted::Accounts(self.requests_made, ListAccounts));
            self.stage = Stage::AskingAccounts;
        }
    }

    fn accounts(&mut self, answer: &Result<Vec<Id<Account>>, RequestFailure>) {
        match answer {
            Ok(accounts) => {
                if let Some(&first) = accounts.first() {
                    self.requests_made = self.requests_made.saturating_add(1);
                    let operation = FindMailbox {
                        account: first,
                        role: MailboxRole::Known(KnownRole::Inbox),
                    };
                    self.effects
                        .push(Wanted::Inbox(self.requests_made, operation));
                    self.stage = Stage::AskingInbox(first);
                } else {
                    self.stage = Stage::Over;
                    self.shown.phase = Phase::NoAccount;
                }
            }
            Err(failure) => self.fail(*failure),
        }
    }

    fn inbox(&mut self, answer: Result<Option<Id<Mailbox>>, RequestFailure>) {
        let Stage::AskingInbox(account) = self.stage else {
            unreachable!("the inbox is answered only when asked");
        };
        match answer {
            Ok(inbox) => {
                self.stage = Stage::Ready(account, inbox);
                self.shown.phase = Phase::Ready;
                self.request_window();
            }
            Err(failure) => self.fail(failure),
        }
    }

    const fn fail(&mut self, failure: RequestFailure) {
        self.stage = Stage::Over;
        self.shown.phase = Phase::Failed(failure);
    }

    fn request_window(&mut self) {
        let Stage::Ready(account, inbox) = self.stage else {
            return;
        };
        self.windows_made = self.windows_made.saturating_add(1);
        self.views_made = self.views_made.saturating_add(1);
        let opened = window(self.windows_made);
        drop(
            self.shown
                .windows
                .insert(opened, window_view(self.views_made, None)),
        );
        self.effects.push(Wanted::Open(OpenView {
            view: view(self.views_made),
            definition: mailboxes_of(account),
        }));
        if let Some(mailbox_of_inbox) = inbox {
            self.select(opened, mailbox_of_inbox);
        }
    }

    fn close(&mut self, closed: WindowId) {
        if let Some(shown) = self.shown.windows.remove(&closed) {
            let messages = shown.selected.map(|selected| selected.messages.view);
            for gone in std::iter::once(shown.mailboxes.view).chain(messages) {
                self.effects.push(Wanted::Close(CloseView { view: gone }));
            }
        }
    }

    fn select(&mut self, chosen_in: WindowId, chosen: Id<Mailbox>) {
        let Some(shown) = self.shown.windows.get_mut(&chosen_in) else {
            return;
        };
        if let Some(selected) = &shown.selected {
            if selected.mailbox == chosen && selected.messages.failure.is_none() {
                return;
            }
            self.effects.push(Wanted::Close(CloseView {
                view: selected.messages.view,
            }));
        }
        self.views_made = self.views_made.saturating_add(1);
        shown.selected = Some(Selected {
            mailbox: chosen,
            messages: pane(self.views_made),
        });
        self.effects.push(Wanted::Open(OpenView {
            view: view(self.views_made),
            definition: messages_of(chosen),
        }));
    }
}

/// The events of the windows' frames, of the text size and the keys, and of the log's folder.
fn frame_events() -> BoxedStrategy<Event> {
    let windows = || (1..=4_u64).prop_map(window);
    let asking = || proptest::option::of(windows());
    let places = select(vec![
        ReadingPane::Beside,
        ReadingPane::Below,
        ReadingPane::Hidden,
    ]);
    let trees = select(vec![TreePane::Shown, TreePane::Hidden]);
    let panels = select(vec![Details::Automatic, Details::Open, Details::Closed]);
    let dividers = select(vec![Divider::Tree, Divider::List, Divider::ListBelow]);
    // Past the bounds of every divider, at both ends.
    let widths = prop_oneof![0..=300_u16, 1_900..=2_100_u16];

    prop_oneof![
        (windows(), places).prop_map(|(window, place)| Event::ReadingPanePlaced { window, place }),
        (windows(), trees).prop_map(|(window, tree)| Event::TreeShown { window, tree }),
        (windows(), panels).prop_map(|(window, details)| Event::DetailsSet { window, details }),
        (windows(), dividers, widths).prop_map(|(window, divider, tenths)| Event::DividerMoved {
            window,
            divider,
            tenths
        }),
        select(vec![Zoom::In, Zoom::Out, Zoom::Reset]).prop_map(Event::Zoomed),
        select(vec![SingleKeys::Off, SingleKeys::On]).prop_map(Event::SingleKeysSet),
        asking().prop_map(|window| Event::FolderAsked {
            window,
            folder: Folder::Log
        }),
        asking().prop_map(|window| Event::FolderNotOpened {
            window,
            folder: Folder::Log
        }),
        windows().prop_map(|window| Event::NoticeDismissed {
            window,
            notice: Notice::LogFolderNotOpened
        }),
    ]
    .boxed()
}

/// The events a shell, or a performer of views, can send. The identifiers come from small
/// ranges, so that some name a window or a view that is there and some do not.
fn events() -> BoxedStrategy<Turn> {
    let windows = || (1..=4_u64).prop_map(window);
    let mailboxes = (1..=3_u64).prop_map(mailbox);
    let failures = select(vec![ViewFailure::TooManyRows, ViewFailure::Store]);
    let selections = (windows(), mailboxes)
        .prop_map(|(window, mailbox)| Event::MailboxSelected { window, mailbox });
    let failed = ((1..=8_u64).prop_map(view), failures)
        .prop_map(|(view, failure)| Event::ViewFailed { view, failure });

    prop_oneof![
        1 => Just(Event::Started),
        4 => Just(Event::WindowRequested),
        2 => windows().prop_map(Event::WindowClosed),
        5 => selections,
        4 => failed,
        3 => windows().prop_map(Event::ReconnectAsked),
        6 => frame_events(),
    ]
    .prop_map(Turn::Send)
    .boxed()
}

// Most answers let start-up go on: after a failure or with no account, no event does anything.
fn account_answers() -> BoxedStrategy<Turn> {
    let lists = select(vec![
        vec![account(7)],
        vec![account(9)],
        vec![account(7), account(8), account(9)],
        vec![account(9), account(8), account(7)],
    ]);

    prop_oneof![
        18 => lists.prop_map(Ok),
        1 => Just(Ok(Vec::new())),
        1 => Just(Err(RequestFailure::Store)),
    ]
    .prop_map(Turn::Accounts)
    .boxed()
}

fn inbox_answers() -> BoxedStrategy<Turn> {
    prop_oneof![
        14 => (1..=3_u64).prop_map(|raw| Ok(Some(mailbox(raw)))),
        4 => Just(Ok(None)),
        2 => Just(Err(RequestFailure::Store)),
    ]
    .prop_map(Turn::Inbox)
    .boxed()
}

/// The table, as a state machine.
pub(super) struct Table;

impl ReferenceStateMachine for Table {
    type State = Expected;
    type Transition = Turn;

    fn init_state() -> BoxedStrategy<Expected> {
        Just(Expected::new()).boxed()
    }

    fn transitions(state: &Expected) -> BoxedStrategy<Turn> {
        // The turn that takes start-up further is drawn most of the time.
        let next = match state.stage {
            Stage::NotStarted => Just(Turn::Send(Event::Started)).boxed(),
            Stage::AskingAccounts => account_answers(),
            Stage::AskingInbox(_) => inbox_answers(),
            Stage::Ready(_, _) | Stage::Over => return events(),
        };
        Union::new_weighted(vec![(8, next), (2, events())]).boxed()
    }

    // Shrinking drops turns, which can leave an answer to a request that was never made.
    fn preconditions(state: &Expected, transition: &Turn) -> bool {
        match transition {
            Turn::Send(_) => true,
            Turn::Accounts(_) => matches!(state.stage, Stage::AskingAccounts),
            Turn::Inbox(_) => matches!(state.stage, Stage::AskingInbox(_)),
        }
    }

    fn apply(mut state: Expected, transition: &Turn) -> Expected {
        state.effects.clear();
        match transition {
            Turn::Send(event) => state.event(event),
            Turn::Accounts(answer) => state.accounts(answer),
            Turn::Inbox(answer) => state.inbox(*answer),
        }
        state
    }
}

/// The core, and the view model a shell holds by applying each change to the first one.
struct Shell {
    driven: Driven,
    held: ViewModel,
}

struct CoreUnderTest;

impl StateMachineTest for CoreUnderTest {
    type SystemUnderTest = Shell;
    type Reference = Table;

    fn init_test(_ref_state: &Expected) -> Shell {
        let (driven, held) = Driven::new();
        Shell { driven, held }
    }

    fn apply(mut state: Shell, ref_state: &Expected, transition: Turn) -> Shell {
        let before = state.held.clone();
        let input = state.driven.input(transition);
        let step = state.driven.handle(input);
        let effects: Vec<Wanted> = step.effects.iter().map(written).collect();
        assert_eq!(
            effects, ref_state.effects,
            "the effects, in the order asked"
        );
        if before == ref_state.shown {
            assert_eq!(step.changes, [], "nothing differs, so no change");
        }
        for change in step.changes {
            apply(&mut state.held, change);
        }
        state
    }

    fn check_invariants(state: &Shell, ref_state: &Expected) {
        assert_eq!(
            Client.view(state.driven.core.model()),
            ref_state.shown,
            "the view model"
        );
        assert_eq!(state.held, ref_state.shown, "the changes, applied in turn");
    }
}

prop_state_machine! {
    #[test]
    fn the_view_follows_the_table_after_every_turn(sequential 1..30 => CoreUnderTest);
}
