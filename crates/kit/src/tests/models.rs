// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The driver's laws, over an app that asks for exactly what its event lists, against a reference
//! that keeps plain lists of what is pending and open.

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;
use proptest::sample::select;
use proptest::strategy::Union;
use proptest_state_machine::{ReferenceStateMachine, StateMachineTest, prop_state_machine};

use crate::{
    App, Command, Compare, Core, Input, Operation, Request, Step, Stream, StreamClosed, Streamed,
    compare, kind,
};

/// Asks for something that gets no reply.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Say(u8);

impl Operation for Say {
    type Kind = kind::Notify;
}

/// Asks for a number, under a tag that its answer's event carries.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Get(u8);

impl Operation for Get {
    type Kind = kind::Request<u32>;
}

/// The stream of the name given.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Watch(u8);

impl Operation for Watch {
    type Kind = kind::Stream<u32>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Effect {
    Say(Say),
    Get(Request<Get>),
    Watch(Stream<Watch>),
    Closed(StreamClosed),
}

impl From<Say> for Effect {
    fn from(operation: Say) -> Self {
        Self::Say(operation)
    }
}

impl From<Request<Get>> for Effect {
    fn from(request: Request<Get>) -> Self {
        Self::Get(request)
    }
}

impl From<Stream<Watch>> for Effect {
    fn from(stream: Stream<Watch>) -> Self {
        Self::Watch(stream)
    }
}

impl From<StreamClosed> for Effect {
    fn from(closed: StreamClosed) -> Self {
        Self::Closed(closed)
    }
}

/// One thing for a command to ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ask {
    Notify(u8),
    Request(u8),
    Open(u8),
    Close(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Event {
    /// Asks for each thing listed, in one command.
    Do(Vec<Ask>),
    Answered(u8, u32),
    Ticked(u8, Streamed<u32>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Shown {
    received: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Change(usize);

impl Compare for Shown {
    type Change = Change;

    fn changes(&self, newer: &Self) -> Vec<Change> {
        let Self { received } = self;
        let Self {
            received: new_received,
        } = newer;
        let mut changes = Vec::new();
        compare::field(received, new_received, Change, &mut changes);
        changes
    }
}

/// Keeps every event but `Do`.
struct Echo;

fn command(ask: Ask) -> Command<Effect, Event> {
    match ask {
        Ask::Notify(number) => Command::notify(Say(number)),
        Ask::Request(tag) => Command::request(Get(tag), move |number| Event::Answered(tag, number)),
        Ask::Open(name) => {
            Command::stream(Watch(name), move |streamed| Event::Ticked(name, streamed))
        }
        Ask::Close(name) => Command::close(Watch(name)),
    }
}

impl App for Echo {
    type Event = Event;
    type Model = Vec<Event>;
    type ViewModel = Shown;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Vec<Event>) -> Command<Effect, Event> {
        match event {
            Event::Do(asks) => Command::all(asks.into_iter().map(command)),
            received @ (Event::Answered(_, _) | Event::Ticked(_, _)) => {
                model.push(received);
                Command::none()
            }
        }
    }

    fn view(&self, model: &Vec<Event>) -> Shown {
        Shown {
            received: model.len(),
        }
    }
}

/// An effect as the reference writes it: with a bare number for its identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Wanted {
    Say(u8),
    Get(u64, u8),
    Watch(u64, u8),
    Closed(u64),
}

#[derive(Debug, Clone)]
enum Turn {
    Do(Vec<Ask>),
    Answer(u64, u32),
    Item(u64, u32),
    End(u64),
    /// An item under the identifier of a stream that was closed or has ended.
    LateItem(u64, u32),
    /// An end under such an identifier.
    LateEnd(u64),
}

/// What the driver should hold and have done.
#[derive(Debug, Clone, Default)]
struct Expected {
    issued: u64,
    /// The identifier and tag of each request not yet answered.
    requests: Vec<(u64, u8)>,
    /// The identifier and name of each open stream.
    open: Vec<(u64, u8)>,
    /// The identifiers of streams closed or ended.
    gone: Vec<u64>,
    /// What `update` should have received.
    received: Vec<Event>,
    /// The effects of the last turn.
    effects: Vec<Wanted>,
}

impl Expected {
    fn issue(&mut self) -> u64 {
        self.issued = self.issued.saturating_add(1);
        self.issued
    }

    fn is_open(&self, name: u8) -> bool {
        self.open.iter().any(|(_, open)| *open == name)
    }

    fn ask(&mut self, ask: Ask) {
        let wanted = match ask {
            Ask::Notify(number) => Wanted::Say(number),
            Ask::Request(tag) => {
                let id = self.issue();
                self.requests.push((id, tag));
                Wanted::Get(id, tag)
            }
            Ask::Open(name) => {
                let id = self.issue();
                self.open.push((id, name));
                Wanted::Watch(id, name)
            }
            Ask::Close(name) => {
                let at = self
                    .open
                    .iter()
                    .position(|(_, open)| *open == name)
                    .expect("only an open stream is closed");
                let (id, _) = self.open.remove(at);
                self.gone.push(id);
                Wanted::Closed(id)
            }
        };
        self.effects.push(wanted);
    }

    /// Whether each of `asks`, in turn, opens only what is not open and closes only what is.
    fn allows(&self, asks: &[Ask]) -> bool {
        let mut after = self.clone();
        asks.iter().all(|&ask| {
            let allowed = match ask {
                Ask::Notify(_) | Ask::Request(_) => true,
                Ask::Open(name) => !after.is_open(name),
                Ask::Close(name) => after.is_open(name),
            };
            if allowed {
                after.ask(ask);
            }
            allowed
        })
    }

    /// The name of the open stream `id`.
    fn name(&self, id: u64) -> u8 {
        self.open
            .iter()
            .find_map(|&(open, name)| (open == id).then_some(name))
            .expect("the stream is open")
    }
}

/// One to four asks that `state` allows.
fn asks(state: &Expected) -> BoxedStrategy<Vec<Ask>> {
    let before = state.clone();
    // For each ask, which of three sorts it is, and its number. The third sort is a stream's
    // name, which is closed when open and opened when not.
    proptest::collection::vec((0..3_u8, 0..3_u8), 1..=4)
        .prop_map(move |picked| {
            let mut after = before.clone();
            picked
                .into_iter()
                .map(|(sort, number)| {
                    let ask = match sort {
                        0 => Ask::Notify(number),
                        1 => Ask::Request(number),
                        _ if after.is_open(number) => Ask::Close(number),
                        _ => Ask::Open(number),
                    };
                    after.ask(ask);
                    ask
                })
                .collect()
        })
        .boxed()
}

struct Lists;

impl ReferenceStateMachine for Lists {
    type State = Expected;
    type Transition = Turn;

    fn init_state() -> BoxedStrategy<Expected> {
        Just(Expected::default()).boxed()
    }

    fn transitions(state: &Expected) -> BoxedStrategy<Turn> {
        let mut turns = vec![(3, asks(state).prop_map(Turn::Do).boxed())];
        let requests: Vec<u64> = state.requests.iter().map(|&(id, _)| id).collect();
        if !requests.is_empty() {
            let answer = (select(requests), any::<u32>());
            turns.push((2, answer.prop_map(|(id, n)| Turn::Answer(id, n)).boxed()));
        }
        let open: Vec<u64> = state.open.iter().map(|&(id, _)| id).collect();
        if !open.is_empty() {
            let item = (select(open.clone()), any::<u32>());
            turns.push((2, item.prop_map(|(id, n)| Turn::Item(id, n)).boxed()));
            turns.push((1, select(open).prop_map(Turn::End).boxed()));
        }
        if !state.gone.is_empty() {
            let item = (select(state.gone.clone()), any::<u32>());
            turns.push((1, item.prop_map(|(id, n)| Turn::LateItem(id, n)).boxed()));
            turns.push((
                1,
                select(state.gone.clone()).prop_map(Turn::LateEnd).boxed(),
            ));
        }
        Union::new_weighted(turns).boxed()
    }

    // Shrinking drops turns, which can leave a later one naming what was never made.
    fn preconditions(state: &Expected, transition: &Turn) -> bool {
        match transition {
            Turn::Do(asks) => state.allows(asks),
            Turn::Answer(id, _) => state.requests.iter().any(|(pending, _)| pending == id),
            Turn::Item(id, _) | Turn::End(id) => state.open.iter().any(|(open, _)| open == id),
            Turn::LateItem(id, _) | Turn::LateEnd(id) => state.gone.contains(id),
        }
    }

    fn apply(mut state: Expected, transition: &Turn) -> Expected {
        state.effects.clear();
        match transition {
            Turn::Do(asks) => {
                for &ask in asks {
                    state.ask(ask);
                }
            }
            Turn::Answer(id, number) => {
                let at = state
                    .requests
                    .iter()
                    .position(|(pending, _)| pending == id)
                    .expect("the request is pending");
                let (_, tag) = state.requests.remove(at);
                state.received.push(Event::Answered(tag, *number));
            }
            Turn::Item(id, number) => {
                let name = state.name(*id);
                state
                    .received
                    .push(Event::Ticked(name, Streamed::Item(*number)));
            }
            Turn::End(id) => {
                let name = state.name(*id);
                state.open.retain(|(open, _)| open != id);
                state.gone.push(*id);
                state.received.push(Event::Ticked(name, Streamed::Ended));
            }
            Turn::LateItem(_, _) | Turn::LateEnd(_) => {}
        }
        state
    }
}

/// The driver, and what its effects have handed to the performer, from which replies are made.
struct Driven {
    core: Core<Echo>,
    requests: BTreeMap<u64, Request<Get>>,
    /// Every stream ever opened, closed and ended ones too.
    streams: BTreeMap<u64, Stream<Watch>>,
    issued: BTreeSet<u64>,
}

impl Driven {
    /// Keeps what a reply needs, and tells the effect as the reference writes it.
    fn perform(&mut self, effect: Effect) -> Wanted {
        match effect {
            Effect::Say(Say(number)) => Wanted::Say(number),
            Effect::Get(request) => {
                let id = request.id().get();
                let tag = request.operation().0;
                assert!(self.issued.insert(id), "an identifier is issued once");
                let _: Option<Request<Get>> = self.requests.insert(id, request);
                Wanted::Get(id, tag)
            }
            Effect::Watch(stream) => {
                let id = stream.id().get();
                let name = stream.operation().0;
                assert!(self.issued.insert(id), "an identifier is issued once");
                let _: Option<Stream<Watch>> = self.streams.insert(id, stream);
                Wanted::Watch(id, name)
            }
            Effect::Closed(closed) => Wanted::Closed(closed.id().get()),
        }
    }

    fn request(&self, id: u64) -> &Request<Get> {
        self.requests.get(&id).expect("the request was asked for")
    }

    fn stream(&self, id: u64) -> &Stream<Watch> {
        self.streams.get(&id).expect("the stream was opened")
    }

    fn handle(&mut self, turn: Turn) -> Step<Effect, Change> {
        let input = match turn {
            Turn::Do(asks) => Input::Event(Event::Do(asks)),
            Turn::Answer(id, number) => Input::Reply(self.request(id).resolve(number)),
            Turn::Item(id, number) | Turn::LateItem(id, number) => {
                Input::Reply(self.stream(id).item(number))
            }
            Turn::End(id) | Turn::LateEnd(id) => Input::Reply(self.stream(id).end()),
        };
        self.core.handle(input)
    }
}

struct DriverUnderTest;

impl StateMachineTest for DriverUnderTest {
    type SystemUnderTest = Driven;
    type Reference = Lists;

    fn init_test(_ref_state: &Expected) -> Driven {
        let (core, _) = Core::new(Echo, Vec::new());
        Driven {
            core,
            requests: BTreeMap::new(),
            streams: BTreeMap::new(),
            issued: BTreeSet::new(),
        }
    }

    fn apply(mut state: Driven, ref_state: &Expected, transition: Turn) -> Driven {
        // Only a reply that reaches `update` changes what is shown: a `Do` is not counted, and a
        // reply to a stream not open is dropped, so that its step is empty.
        let told = match transition {
            Turn::Answer(_, _) | Turn::Item(_, _) | Turn::End(_) => {
                vec![Change(ref_state.received.len())]
            }
            Turn::Do(_) | Turn::LateItem(_, _) | Turn::LateEnd(_) => Vec::new(),
        };
        let step = state.handle(transition);
        assert_eq!(step.changes, told, "the new count, or no change");
        let effects: Vec<Wanted> = step
            .effects
            .into_iter()
            .map(|effect| state.perform(effect))
            .collect();
        assert_eq!(
            effects, ref_state.effects,
            "the effects, in the order asked"
        );
        state
    }

    fn check_invariants(state: &Driven, ref_state: &Expected) {
        assert_eq!(
            state.core.pending.len(),
            ref_state
                .requests
                .len()
                .saturating_add(ref_state.open.len()),
            "one entry for each request pending and stream open"
        );
        assert_eq!(
            *state.core.model(),
            ref_state.received,
            "what update received"
        );
    }
}

prop_state_machine! {
    #[test]
    fn the_driver_agrees_with_plain_lists_after_every_turn(sequential 1..30 => DriverUnderTest);
}
