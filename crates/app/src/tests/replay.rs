// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The same inputs give the same models, effects, changes and view models. The inputs of one run,
//! replies included, are given to fresh drivers: a recorded reply is accepted because the same
//! inputs issue the same identifiers.

use zganda_kit::{App as _, Core, Input, Step};

use super::support::{Driven, Turn, account, mailbox, view, window};
use crate::{Change, Client, Effect, Event, Model, ViewFailure, ViewModel, WindowChange};

/// The model, what the step gave, and the view model, after one input.
#[derive(Debug, PartialEq, Eq)]
struct Frame {
    model: Model,
    step: Step<Effect, Change>,
    view: ViewModel,
}

fn frame(core: &Core<Client>, step: Step<Effect, Change>) -> Frame {
    Frame {
        model: core.model().clone(),
        view: Client.view(core.model()),
        step,
    }
}

/// Takes the turns, and gives the input each became with what followed it.
fn run(turns: Vec<Turn>) -> (Vec<Input<Event>>, Vec<Frame>) {
    let (mut driven, _) = Driven::new();
    turns
        .into_iter()
        .map(|turn| {
            let input = driven.input(turn);
            let step = driven.handle(input.clone());
            (input, frame(&driven.core, step))
        })
        .unzip()
}

/// Starts up with an inbox, opens a second window, selects another mailbox in each, fails the
/// first window's message view and closes the second window.
fn record() -> (Vec<Input<Event>>, Vec<Frame>) {
    let select = |raw_window, raw_mailbox| {
        Turn::Send(Event::MailboxSelected {
            window: window(raw_window),
            mailbox: mailbox(raw_mailbox),
        })
    };
    run(vec![
        Turn::Send(Event::Started),
        Turn::Accounts(Ok(vec![account(7)])),
        Turn::Inbox(Ok(Some(mailbox(1)))),
        Turn::Send(Event::WindowRequested),
        select(1, 2),
        select(2, 3),
        // Each window opened two views, then each selection one: view 5 is the first window's.
        Turn::Send(Event::ViewFailed {
            view: view(5),
            failure: ViewFailure::Store,
        }),
        Turn::Send(Event::WindowClosed(window(2))),
    ])
}

fn replay(inputs: &[Input<Event>]) -> Vec<Frame> {
    let (mut core, _) = Core::new(Client, Model::default());
    inputs
        .iter()
        .map(|input| {
            let step = core.handle(input.clone());
            frame(&core, step)
        })
        .collect()
}

#[test]
fn one_recorded_sequence_replayed_twice_gives_the_same() {
    let (inputs, recorded) = record();

    let first = replay(&inputs);
    let second = replay(&inputs);
    assert_eq!(first, second, "one replay and another");
    assert_eq!(first, recorded, "a replay and the recording run");

    let told: Vec<&Change> = recorded
        .iter()
        .flat_map(|reached| &reached.step.changes)
        .collect();
    for raw in [1, 2] {
        assert!(
            told.iter().any(
                |change| matches!(change, Change::WindowOpened(opened, _) if *opened == window(raw))
            ),
            "window {raw} was opened: {told:?}"
        );
    }
    assert!(
        told.contains(&&Change::WindowClosed(window(2))),
        "the second window was closed: {told:?}"
    );
    assert!(
        told.iter().any(|change| matches!(
            change,
            Change::Window(changed, WindowChange::Selected(Some(selected)))
                if *changed == window(1) && selected.messages.failure.is_some()
        )),
        "the first window's message view failed: {told:?}"
    );
}

#[cfg(test)]
mod props {
    use std::sync::atomic::Ordering;

    use proptest::prelude::*;
    use proptest_state_machine::ReferenceStateMachine as _;

    use super::super::models::Table;
    use super::{replay, run};

    proptest! {
        #[test]
        fn any_sequence_replayed_twice_gives_the_same(
            (_, turns, seen) in Table::sequential_strategy(1..30),
        ) {
            // Shrinking first drops the turns that were not counted as taken.
            if let Some(taken) = seen {
                let _: usize = taken.fetch_add(turns.len(), Ordering::SeqCst);
            }
            let (inputs, recorded) = run(turns);

            let first = replay(&inputs);
            prop_assert_eq!(&first, &replay(&inputs), "one replay and another");
            prop_assert_eq!(&first, &recorded, "a replay and the recording run");
        }
    }
}
