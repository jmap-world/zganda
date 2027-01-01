// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A small app for the driver's tests: one total, and an event for each thing a command can ask.

use crate::{App, Command, Compare, Operation, Request, compare, kind};

/// Asks for a sound, which gives no reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Beep;

impl Operation for Beep {
    type Kind = kind::Notify;
}

/// Asks for a number, which may fail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fetch(pub(crate) u8);

impl Operation for Fetch {
    type Kind = kind::Request<Result<u32, Code>>;
}

/// Asks for a name, an output of another type than a number's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Spell(pub(crate) u8);

impl Operation for Spell {
    type Kind = kind::Request<String>;
}

/// Why a number was not fetched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Code {
    Broken,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Effect {
    Beep(Beep),
    Fetch(Request<Fetch>),
    Spell(Request<Spell>),
}

impl From<Beep> for Effect {
    fn from(operation: Beep) -> Self {
        Self::Beep(operation)
    }
}

impl From<Request<Fetch>> for Effect {
    fn from(request: Request<Fetch>) -> Self {
        Self::Fetch(request)
    }
}

impl From<Request<Spell>> for Effect {
    fn from(request: Request<Spell>) -> Self {
        Self::Spell(request)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Event {
    /// Adds one to the total and beeps.
    Bump,
    /// Fetches a number.
    Ask(u8),
    /// Asks for a name.
    Name(u8),
    /// Fetches several numbers in one command.
    Many(Vec<u8>),
    /// The number asked for has arrived.
    Got(u8, Result<u32, Code>),
    /// The name asked for has arrived.
    Named(u8, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shown {
    pub(crate) total: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Change {
    Total(u32),
}

impl Compare for Shown {
    type Change = Change;

    fn changes(&self, newer: &Self) -> Vec<Change> {
        let Self { total } = self;
        let Self { total: new_total } = newer;
        let mut changes = Vec::new();
        compare::field(total, new_total, Change::Total, &mut changes);
        changes
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Counter;

/// The command that fetches the number `number`.
fn ask(number: u8) -> Command<Effect, Event> {
    Command::request(Fetch(number), move |output| Event::Got(number, output))
}

impl App for Counter {
    type Event = Event;
    type Model = u32;
    type ViewModel = Shown;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut u32) -> Command<Effect, Event> {
        match event {
            Event::Bump => {
                *model = model.saturating_add(1);
                Command::notify(Beep)
            }
            Event::Ask(number) => ask(number),
            Event::Name(number) => {
                Command::request(Spell(number), move |name| Event::Named(number, name))
            }
            Event::Many(numbers) => Command::all(numbers.into_iter().map(ask)),
            Event::Got(_, Ok(total)) => {
                *model = total;
                Command::none()
            }
            Event::Got(_, Err(Code::Broken)) | Event::Named(_, _) => Command::none(),
        }
    }

    fn view(&self, model: &u32) -> Shown {
        Shown { total: *model }
    }
}
