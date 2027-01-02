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
use crate::failure::{RequestFailure, ViewFailure};
use crate::model::{Model, Startup};
use crate::operation::{CloseView, FindMailbox, ListAccounts, OpenView};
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
    };
    let _: Option<WindowView> = model.windows.insert(window, shown);
    let open = Command::notify(OpenView {
        view,
        definition: ViewDefinition::List(ListDefinition::Mailboxes(ListView::new(
            MailboxFilter::new(account),
            MailboxSort::ServerOrderThenName,
        ))),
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
        definition: ViewDefinition::List(ListDefinition::Messages(ListView::new(
            MessageFilter::new(mailbox, None),
            MessageSort::new(MessageSortKey::ReceivedAt, Direction::Descending),
        ))),
    }))
}

/// Records the failure in the pane that shows the view. The view stays open until its window
/// closes, its selection moves or its mailbox is chosen again, and nothing is retried unless the
/// user asks.
fn mark_failed(
    model: &mut Model,
    view: Id<ViewDefinition>,
    failure: ViewFailure,
) -> Command<Effect, Event> {
    for shown in model.windows.values_mut() {
        let WindowView {
            mailboxes,
            selected,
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
