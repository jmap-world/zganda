// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The values the tests name, and the walk through start-up.

use std::collections::BTreeMap;
use std::num::NonZeroU64;

use zganda_domain::entity::{Account, Mailbox};
use zganda_domain::id::Id;
use zganda_domain::view::{
    Direction, ListDefinition, ListView, MailboxFilter, MailboxSort, MessageFilter, MessageSort,
    MessageSortKey, ViewDefinition,
};
use zganda_kit::testing::ByHand;
use zganda_kit::{App as _, Reply, Request};

use crate::{
    Client, Effect, Event, FindMailbox, ListAccounts, Model, Pane, Phase, Selected, ViewModel,
    WindowId, WindowView,
};

fn id<K>(raw: u64) -> Id<K> {
    Id::from_raw(raw).expect("a test identifier is not zero")
}

pub(super) fn account(raw: u64) -> Id<Account> {
    id(raw)
}

pub(super) fn mailbox(raw: u64) -> Id<Mailbox> {
    id(raw)
}

pub(super) fn view(raw: u64) -> Id<ViewDefinition> {
    id(raw)
}

pub(super) fn window(raw: u64) -> WindowId {
    WindowId::new(NonZeroU64::new(raw).expect("a test identifier is not zero"))
}

pub(super) fn mailboxes_of(account: Id<Account>) -> ViewDefinition {
    ViewDefinition::List(ListDefinition::Mailboxes(ListView::new(
        MailboxFilter::new(account),
        MailboxSort::ServerOrderThenName,
    )))
}

pub(super) fn messages_of(mailbox: Id<Mailbox>) -> ViewDefinition {
    ViewDefinition::List(ListDefinition::Messages(ListView::new(
        MessageFilter::new(mailbox, None),
        MessageSort::new(MessageSortKey::ReceivedAt, Direction::Descending),
    )))
}

/// A pane that has not failed.
pub(super) fn pane(raw: u64) -> Pane {
    Pane {
        view: view(raw),
        failure: None,
    }
}

/// A window whose mailbox view and, if a mailbox is selected, message view have not failed.
pub(super) fn window_view(mailboxes: u64, selected: Option<(u64, u64)>) -> WindowView {
    WindowView {
        mailboxes: pane(mailboxes),
        selected: selected.map(|(chosen, messages)| Selected {
            mailbox: mailbox(chosen),
            messages: pane(messages),
        }),
    }
}

/// The view model of a finished start-up with these windows.
pub(super) fn shown<const N: usize>(windows: [(WindowId, WindowView); N]) -> ViewModel {
    ViewModel {
        phase: Phase::Ready,
        windows: BTreeMap::from(windows),
    }
}

/// Applies an event and gives the effects as the driver would.
pub(super) fn step(model: &mut Model, by_hand: &mut ByHand<Event>, event: Event) -> Vec<Effect> {
    by_hand.take(Client.update(event, model))
}

/// Applies an event whose effects the test has no use for.
pub(super) fn pass(model: &mut Model, by_hand: &mut ByHand<Event>, event: Event) {
    drop(step(model, by_hand, event));
}

/// Answers a request and applies the event its reply becomes.
pub(super) fn answer(model: &mut Model, by_hand: &mut ByHand<Event>, reply: Reply) -> Vec<Effect> {
    let event = by_hand.event(reply).expect("the request is pending");
    step(model, by_hand, event)
}

/// A core that has started, with its request for the accounts.
pub(super) fn asking_accounts() -> (Model, ByHand<Event>, Request<ListAccounts>) {
    let mut model = Model::default();
    let mut by_hand = ByHand::new();
    let effects = step(&mut model, &mut by_hand, Event::Started);
    let [Effect::ListAccounts(accounts)] = effects.as_slice() else {
        panic!("one request for the accounts: {effects:?}");
    };
    let request = accounts.clone();

    (model, by_hand, request)
}

/// A core that was told of account 7, with its request for that account's inbox.
pub(super) fn asking_inbox() -> (Model, ByHand<Event>, Request<FindMailbox>) {
    let (mut model, mut by_hand, accounts) = asking_accounts();
    let effects = answer(
        &mut model,
        &mut by_hand,
        accounts.resolve(Ok(vec![account(7)])),
    );
    let [Effect::FindMailbox(inbox)] = effects.as_slice() else {
        panic!("one request for the inbox: {effects:?}");
    };
    let request = inbox.clone();

    (model, by_hand, request)
}

/// A core that finished start-up with account 7: one window, whose mailbox view is view 1 and,
/// if there is an inbox, whose message view is view 2.
pub(super) fn ready(inbox: Option<Id<Mailbox>>) -> (Model, ByHand<Event>) {
    let (mut model, mut by_hand, request) = asking_inbox();
    drop(answer(&mut model, &mut by_hand, request.resolve(Ok(inbox))));

    (model, by_hand)
}
