// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `update` and `view`.
//!
//! Start-up lists the accounts, finds the inbox of the first and opens a window on it. An event
//! about a window or a view that is gone changes nothing, as the user, the shell and the services
//! can each be a step behind the core. A reply comes only from a request the core made, so one
//! that arrives in a state that did not ask is a bug.

use zganda_domain::entity::{Account, Mailbox};
use zganda_domain::id::Id;
use zganda_domain::mailbox_role::{KnownRole, MailboxRole};
use zganda_domain::view::{
    Direction, ListDefinition, ListView, MailboxFilter, MailboxSort, MessageFilter, MessageSort,
    MessageSortKey, ViewDefinition,
};
use zganda_kit::{App, Command};

use crate::effect::Effect;
use crate::event::{Answer, Event, Replied};
use crate::failure::{Notice, RequestFailure, ViewFailure};
use crate::frame::{Details, Divider, Frame, ReadingPane, SingleKeys, TextSize, TreePane, Zoom};
use crate::model::{Model, Startup};
use crate::operation::{CloseView, FindMailbox, Folder, ListAccounts, OpenFolder, OpenView};
use crate::view_model::{Pane, Phase, Selected, ViewModel, WindowView};
use crate::window::WindowId;

/// The core of the mail client.
#[derive(Debug, Clone, Copy, Default)]
pub struct Client;

impl App for Client {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::Started => start(model),
            Event::WindowRequested => request_window(model),
            Event::WindowClosed(window) => close_window(model, window),
            Event::MailboxSelected { window, mailbox } => select(model, window, mailbox),
            Event::ViewFailed { view, failure } => mark_failed(model, view, failure),
            Event::ReadingPanePlaced { window, place } => place_reading_pane(model, window, place),
            Event::TreeShown { window, tree } => show_tree(model, window, tree),
            Event::DetailsSet { window, details } => set_details(model, window, details),
            Event::DividerMoved {
                window,
                divider,
                tenths,
            } => move_divider(model, window, divider, tenths),
            Event::Zoomed(zoom) => change_text_size(model, zoom),
            Event::SingleKeysSet(single_keys) => set_single_keys(model, single_keys),
            Event::ReconnectAsked(window) => reconnect(model, window),
            Event::FolderAsked { window, folder } => open_folder(model, window, folder),
            Event::FolderNotOpened { window, folder } => folder_not_opened(model, window, folder),
            Event::NoticeDismissed { window, notice } => dismiss(model, window, notice),
            Event::Replied(Replied(Answer::Accounts(answer))) => accounts_listed(model, answer),
            Event::Replied(Replied(Answer::Inbox(answer))) => inbox_found(model, answer),
        }
    }

    fn view(&self, model: &Model) -> ViewModel {
        let phase = match model.startup {
            Startup::NotStarted | Startup::AskingAccounts | Startup::AskingInbox(_) => {
                Phase::Starting
            }
            Startup::Ready {
                account: _,
                inbox: _,
            } => Phase::Ready,
            Startup::NoAccount => Phase::NoAccount,
            Startup::Failed(failure) => Phase::Failed(failure),
        };
        ViewModel {
            phase,
            text_size: model.text_size,
            single_keys: model.single_keys,
            windows: model.windows.clone(),
        }
    }
}

fn start(model: &mut Model) -> Command<Effect, Event> {
    match model.startup {
        Startup::NotStarted => {
            model.startup = Startup::AskingAccounts;
            Command::request(ListAccounts, |answer| {
                Event::Replied(Replied(Answer::Accounts(answer)))
            })
        }
        Startup::AskingAccounts
        | Startup::AskingInbox(_)
        | Startup::Ready {
            account: _,
            inbox: _,
        }
        | Startup::NoAccount
        | Startup::Failed(_) => Command::none(),
    }
}

fn accounts_listed(
    model: &mut Model,
    answer: Result<Vec<Id<Account>>, RequestFailure>,
) -> Command<Effect, Event> {
    match model.startup {
        Startup::AskingAccounts => {}
        Startup::NotStarted
        | Startup::AskingInbox(_)
        | Startup::Ready {
            account: _,
            inbox: _,
        }
        | Startup::NoAccount
        | Startup::Failed(_) => unreachable!("the accounts are answered only when asked"),
    }
    match answer {
        Ok(accounts) => {
            let Some(&account) = accounts.first() else {
                model.startup = Startup::NoAccount;
                return Command::none();
            };
            model.startup = Startup::AskingInbox(account);
            let operation = FindMailbox {
                account,
                role: MailboxRole::Known(KnownRole::Inbox),
            };
            Command::request(operation, |found| {
                Event::Replied(Replied(Answer::Inbox(found)))
            })
        }
        Err(failure) => {
            model.startup = Startup::Failed(failure);
            Command::none()
        }
    }
}

fn inbox_found(
    model: &mut Model,
    answer: Result<Option<Id<Mailbox>>, RequestFailure>,
) -> Command<Effect, Event> {
    let account = match model.startup {
        Startup::AskingInbox(account) => account,
        Startup::NotStarted
        | Startup::AskingAccounts
        | Startup::Ready {
            account: _,
            inbox: _,
        }
        | Startup::NoAccount
        | Startup::Failed(_) => unreachable!("the inbox is answered only when asked"),
    };
    match answer {
        Ok(inbox) => {
            model.startup = Startup::Ready { account, inbox };
            open_window(model, account, inbox)
        }
        Err(failure) => {
            model.startup = Startup::Failed(failure);
            Command::none()
        }
    }
}

fn request_window(model: &mut Model) -> Command<Effect, Event> {
    match model.startup {
        Startup::Ready { account, inbox } => open_window(model, account, inbox),
        Startup::NotStarted
        | Startup::AskingAccounts
        | Startup::AskingInbox(_)
        | Startup::NoAccount
        | Startup::Failed(_) => Command::none(),
    }
}

/// A new window on the account's mailboxes, with the inbox selected if there is one.
fn open_window(
    model: &mut Model,
    account: Id<Account>,
    inbox: Option<Id<Mailbox>>,
) -> Command<Effect, Event> {
    let window = model.new_window();
    let view = model.new_view();
    let shown = WindowView {
        mailboxes: Pane {
            view,
            failure: None,
        },
        selected: None,
        frame: Frame::default(),
    };
    drop(model.windows.insert(window, shown));
    let open = Command::notify(OpenView {
        view,
        definition: mailboxes_of(account),
    });
    open.and(inbox.map_or_else(Command::none, |mailbox| select(model, window, mailbox)))
}

fn close_window(model: &mut Model, window: WindowId) -> Command<Effect, Event> {
    model
        .windows
        .remove(&window)
        .map_or_else(Command::none, |shown| {
            let WindowView {
                mailboxes,
                selected,
                frame: _,
            } = shown;
            let messages = selected.map_or_else(Command::none, |chosen| {
                Command::notify(CloseView {
                    view: chosen.messages.view,
                })
            });
            Command::notify(CloseView {
                view: mailboxes.view,
            })
            .and(messages)
        })
}

fn select(model: &mut Model, window: WindowId, mailbox: Id<Mailbox>) -> Command<Effect, Event> {
    // Checked before an identifier is taken for a new view. The selected mailbox chosen again
    // opens its view again only when the view has failed.
    let nothing_to_do = model.windows.get(&window).is_none_or(|shown| {
        shown
            .selected
            .as_ref()
            .is_some_and(|chosen| chosen.mailbox == mailbox && chosen.messages.failure.is_none())
    });
    if nothing_to_do {
        return Command::none();
    }
    let view = model.new_view();
    let chosen = Selected {
        mailbox,
        messages: Pane {
            view,
            failure: None,
        },
    };
    let shown = model
        .windows
        .get_mut(&window)
        .expect("a window that was there above is still there");
    let old = shown.selected.replace(chosen);
    // The old view is closed first: the store bounds the views that are open at once.
    let close = old.map_or_else(Command::none, |replaced| {
        Command::notify(CloseView {
            view: replaced.messages.view,
        })
    });
    close.and(Command::notify(OpenView {
        view,
        definition: messages_of(mailbox),
    }))
}

/// The list of an account's mailboxes.
const fn mailboxes_of(account: Id<Account>) -> ViewDefinition {
    ViewDefinition::List(ListDefinition::Mailboxes(ListView::new(
        MailboxFilter::new(account),
        MailboxSort::ServerOrderThenName,
    )))
}

/// The list of a mailbox's messages, the newest first.
const fn messages_of(mailbox: Id<Mailbox>) -> ViewDefinition {
    ViewDefinition::List(ListDefinition::Messages(ListView::new(
        MessageFilter::new(mailbox, None),
        MessageSort::new(MessageSortKey::ReceivedAt, Direction::Descending),
    )))
}

/// Records the failure in the pane that shows the view. The view stays open until its window
/// closes, its selection moves, its mailbox is chosen again or its window is asked to reconnect,
/// and nothing is retried unless the user asks.
fn mark_failed(
    model: &mut Model,
    view: Id<ViewDefinition>,
    failure: ViewFailure,
) -> Command<Effect, Event> {
    for shown in model.windows.values_mut() {
        let WindowView {
            mailboxes,
            selected,
            frame: _,
        } = shown;
        let messages = selected.as_mut().map(|chosen| &mut chosen.messages);
        for pane in std::iter::once(mailboxes).chain(messages) {
            if pane.view == view {
                pane.failure = Some(failure);
            }
        }
    }
    Command::none()
}

/// Opens again each view of the window that failed in a way that asking again can mend.
fn reconnect(model: &mut Model, window: WindowId) -> Command<Effect, Event> {
    // Taken out while its panes change, since the model gives the new views their identifiers.
    let Some(mut shown) = model.windows.remove(&window) else {
        return Command::none();
    };
    let Startup::Ready { account, inbox: _ } = model.startup else {
        unreachable!("a window is open only once start-up is ready");
    };
    let (close_mailboxes, open_mailboxes) =
        open_again(model, &mut shown.mailboxes, mailboxes_of(account));
    let (close_messages, open_messages) = shown.selected.as_mut().map_or_else(
        || (Command::none(), Command::none()),
        |Selected { mailbox, messages }| open_again(model, messages, messages_of(*mailbox)),
    );
    drop(model.windows.insert(window, shown));
    // The old views are all closed first: the store bounds the views that are open at once and
    // the rows they hold together.
    Command::all([
        close_mailboxes,
        close_messages,
        open_mailboxes,
        open_messages,
    ])
}

/// Gives the pane a new view if its failure can be mended so. Returns what closes the old view
/// and what opens the new one, which are nothing if the pane is left as it is.
fn open_again(
    model: &mut Model,
    pane: &mut Pane,
    definition: ViewDefinition,
) -> (Command<Effect, Event>, Command<Effect, Event>) {
    if !pane.failure.is_some_and(ViewFailure::mendable) {
        return (Command::none(), Command::none());
    }
    let close = Command::notify(CloseView { view: pane.view });
    *pane = Pane {
        view: model.new_view(),
        failure: None,
    };
    let open = Command::notify(OpenView {
        view: pane.view,
        definition,
    });
    (close, open)
}

fn place_reading_pane(
    model: &mut Model,
    window: WindowId,
    place: ReadingPane,
) -> Command<Effect, Event> {
    if let Some(shown) = model.windows.get_mut(&window) {
        shown.frame.reading_pane = place;
    }
    Command::none()
}

fn show_tree(model: &mut Model, window: WindowId, tree: TreePane) -> Command<Effect, Event> {
    if let Some(shown) = model.windows.get_mut(&window) {
        shown.frame.tree = tree;
    }
    Command::none()
}

fn set_details(model: &mut Model, window: WindowId, details: Details) -> Command<Effect, Event> {
    if let Some(shown) = model.windows.get_mut(&window) {
        shown.frame.details = details;
    }
    Command::none()
}

fn move_divider(
    model: &mut Model,
    window: WindowId,
    divider: Divider,
    tenths: u16,
) -> Command<Effect, Event> {
    if let Some(shown) = model.windows.get_mut(&window) {
        let size = divider.clamp(tenths);
        match divider {
            Divider::Tree => shown.frame.tree_width = size,
            Divider::List => shown.frame.list_width = size,
            Divider::ListBelow => shown.frame.list_height = Some(size),
        }
    }
    Command::none()
}

fn change_text_size(model: &mut Model, zoom: Zoom) -> Command<Effect, Event> {
    model.text_size = match zoom {
        Zoom::In => model.text_size.larger(),
        Zoom::Out => model.text_size.smaller(),
        Zoom::Reset => TextSize::default(),
    };
    Command::none()
}

const fn set_single_keys(model: &mut Model, single_keys: SingleKeys) -> Command<Effect, Event> {
    model.single_keys = single_keys;
    Command::none()
}

/// Asks for the folder to be shown. With no window, the start window or the program's menu asked.
fn open_folder(model: &Model, window: Option<WindowId>, folder: Folder) -> Command<Effect, Event> {
    if window.is_some_and(|asking| !model.windows.contains_key(&asking)) {
        return Command::none();
    }
    Command::notify(OpenFolder { window, folder })
}

/// Adds the notice of it to the window the folder was asked for in. With no window there is no
/// place for a notice.
fn folder_not_opened(
    model: &mut Model,
    window: Option<WindowId>,
    folder: Folder,
) -> Command<Effect, Event> {
    let notice = match folder {
        Folder::Log => Notice::LogFolderNotOpened,
    };
    if let Some(shown) = window.and_then(|asking| model.windows.get_mut(&asking)) {
        shown.frame.notify(notice);
    }
    Command::none()
}

fn dismiss(model: &mut Model, window: WindowId, notice: Notice) -> Command<Effect, Event> {
    if let Some(shown) = model.windows.get_mut(&window) {
        shown.frame.dismiss(notice);
    }
    Command::none()
}
