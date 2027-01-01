// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A small app that watches tickers, and the driver's tests of streams over it.

use super::counter::{self, Counter};
use crate::{
    App, Command, Compare, Core, Input, Operation, Request, Step, Stream, StreamClosed, Streamed,
    compare, kind,
};

/// Asks for the ticks of the ticker named, until closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ticks(pub(crate) u8);

impl Operation for Ticks {
    type Kind = kind::Stream<u64>;
}

/// Asks for the titles of the ticker named: a stream whose items are of another type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Titles(pub(crate) u8);

impl Operation for Titles {
    type Kind = kind::Stream<String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Effect {
    Ticks(Stream<Ticks>),
    Titles(Stream<Titles>),
    Closed(StreamClosed),
}

impl From<Stream<Ticks>> for Effect {
    fn from(stream: Stream<Ticks>) -> Self {
        Self::Ticks(stream)
    }
}

impl From<Stream<Titles>> for Effect {
    fn from(stream: Stream<Titles>) -> Self {
        Self::Titles(stream)
    }
}

impl From<StreamClosed> for Effect {
    fn from(closed: StreamClosed) -> Self {
        Self::Closed(closed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Event {
    Watch(u8),
    Unwatch(u8),
    /// Opens the stream of a ticker's titles.
    Title(u8),
    /// A title has arrived, or their stream has ended.
    Titled,
    /// Closes the first and opens the second, in one command.
    Swap(u8, u8),
    /// Opens and closes, in one command.
    Flicker(u8),
    /// A tick, or the end, of the ticker named.
    Ticked(u8, Streamed<u64>),
}

/// Every tick and end received, with its ticker.
pub(crate) type Received = Vec<(u8, Streamed<u64>)>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shown {
    pub(crate) received: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Change {
    Received(usize),
}

impl Compare for Shown {
    type Change = Change;

    fn changes(&self, newer: &Self) -> Vec<Change> {
        let Self { received } = self;
        let Self {
            received: new_received,
        } = newer;
        let mut changes = Vec::new();
        compare::field(received, new_received, Change::Received, &mut changes);
        changes
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ticker;

fn open(ticker: u8) -> Command<Effect, Event> {
    Command::stream(Ticks(ticker), move |streamed| {
        Event::Ticked(ticker, streamed)
    })
}

fn close(ticker: u8) -> Command<Effect, Event> {
    Command::close(Ticks(ticker))
}

impl App for Ticker {
    type Event = Event;
    type Model = Received;
    type ViewModel = Shown;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Received) -> Command<Effect, Event> {
        match event {
            Event::Watch(ticker) => open(ticker),
            Event::Unwatch(ticker) => close(ticker),
            Event::Swap(old, new) => close(old).and(open(new)),
            Event::Flicker(ticker) => open(ticker).and(close(ticker)),
            Event::Ticked(ticker, streamed) => {
                model.push((ticker, streamed));
                Command::none()
            }
            Event::Title(ticker) => Command::stream(Titles(ticker), |_| Event::Titled),
            Event::Titled => Command::none(),
        }
    }

    fn view(&self, model: &Received) -> Shown {
        Shown {
            received: model.len(),
        }
    }
}

fn ticker() -> Core<Ticker> {
    let (core, _) = Core::new(Ticker, Vec::new());
    core
}

/// The stream that watching the ticker `number` opens.
fn watch(core: &mut Core<Ticker>, number: u8) -> Stream<Ticks> {
    let step = core.handle(Input::Event(Event::Watch(number)));
    let [Effect::Ticks(stream)] = step.effects.as_slice() else {
        unreachable!("one stream is opened");
    };
    stream.clone()
}

/// A request for a number, from a driver of its own, under the first identifier.
fn request() -> (Core<Counter>, Request<counter::Fetch>) {
    let (mut core, _) = Core::new(Counter, 0);
    let step = core.handle(Input::Event(counter::Event::Ask(1)));
    let [counter::Effect::Fetch(asked)] = step.effects.as_slice() else {
        unreachable!("one fetch is asked for");
    };
    let request = asked.clone();
    (core, request)
}

fn nothing() -> Step<Effect, Change> {
    Step {
        effects: Vec::new(),
        changes: Vec::new(),
    }
}

#[test]
fn items_arrive_in_order_until_the_performer_s_end() {
    let mut core = ticker();
    let stream = watch(&mut core, 1);
    assert_eq!(stream.id().get(), 1, "the first identifier");
    assert_eq!(stream.operation(), &Ticks(1), "the operation asked for");
    for reply in [stream.item(5), stream.item(6), stream.end()] {
        drop(core.handle(Input::Reply(reply)));
    }
    assert_eq!(
        *core.model(),
        vec![
            (1, Streamed::Item(5)),
            (1, Streamed::Item(6)),
            (1, Streamed::Ended)
        ],
        "each item, then the end"
    );
    assert_eq!(core.pending.len(), 0, "nothing is pending");
}

#[test]
fn an_item_after_the_performer_s_end_is_dropped() {
    let mut core = ticker();
    let stream = watch(&mut core, 1);
    drop(core.handle(Input::Reply(stream.end())));
    assert_eq!(
        core.handle(Input::Reply(stream.item(7))),
        nothing(),
        "the stream has ended"
    );
    assert_eq!(*core.model(), vec![(1, Streamed::Ended)], "only the end");
}

#[test]
fn a_close_tells_the_performer_in_the_same_step() {
    let mut core = ticker();
    let stream = watch(&mut core, 1);
    let step = core.handle(Input::Event(Event::Unwatch(1)));
    let [Effect::Closed(closed)] = step.effects.as_slice() else {
        unreachable!("one stream is closed");
    };
    assert_eq!(closed.id(), stream.id(), "the stream that was open");
    assert_eq!(core.pending.len(), 0, "nothing is pending");
}

#[test]
fn nothing_of_a_closed_stream_reaches_update() {
    let mut core = ticker();
    let stream = watch(&mut core, 1);
    drop(core.handle(Input::Event(Event::Unwatch(1))));
    assert_eq!(
        core.handle(Input::Reply(stream.item(8))),
        nothing(),
        "an item on its way"
    );
    assert_eq!(
        core.handle(Input::Reply(stream.end())),
        nothing(),
        "an end on its way"
    );
    assert!(core.model().is_empty(), "nothing was received");
}

#[test]
fn a_stream_opened_again_gets_a_new_identifier() {
    let mut core = ticker();
    let first = watch(&mut core, 1);
    drop(core.handle(Input::Event(Event::Unwatch(1))));
    let second = watch(&mut core, 1);
    assert_eq!(
        (first.id().get(), second.id().get()),
        (1, 2),
        "an identifier is not used again"
    );
    assert_eq!(
        core.handle(Input::Reply(first.item(1))),
        nothing(),
        "the closed stream's item"
    );
    drop(core.handle(Input::Reply(second.item(2))));
    assert_eq!(
        *core.model(),
        vec![(1, Streamed::Item(2))],
        "the open stream's item"
    );
}

#[test]
fn a_close_and_an_open_in_one_command_keep_their_order() {
    let mut core = ticker();
    let old = watch(&mut core, 1);
    let swapped = core.handle(Input::Event(Event::Swap(1, 2)));
    let [Effect::Closed(closed), Effect::Ticks(new)] = swapped.effects.as_slice() else {
        unreachable!("a close, then an open");
    };
    assert_eq!(closed.id(), old.id(), "the old stream is closed");
    assert_eq!(new.operation(), &Ticks(2), "the new stream is opened");

    let mut flickered = ticker();
    let step = flickered.handle(Input::Event(Event::Flicker(3)));
    let [Effect::Ticks(opened), Effect::Closed(shut)] = step.effects.as_slice() else {
        unreachable!("an open, then a close");
    };
    assert_eq!(shut.id(), opened.id(), "the stream just opened");
    assert_eq!(flickered.pending.len(), 0, "nothing is pending");
}

#[test]
fn a_command_and_the_driver_count_streams() {
    let command = open(1).and(close(2));
    assert_eq!(
        format!("{command:?}"),
        "Command { notifies: 0, requests: 0, streams: 1, closes: 1, .. }",
        "a command prints its counts"
    );
    let mut core = ticker();
    let _: Stream<Ticks> = watch(&mut core, 1);
    assert_eq!(
        format!("{core:?}"),
        "Core { pending: 1, streams: 1, .. }",
        "the driver prints how many streams are open"
    );
}

#[test]
#[should_panic(expected = "a stream is opened once")]
fn a_stream_opened_twice_stops() {
    let mut core = ticker();
    let _: Stream<Ticks> = watch(&mut core, 1);
    drop(core.handle(Input::Event(Event::Watch(1))));
}

#[test]
#[should_panic(expected = "a closed stream was open")]
fn a_close_of_a_stream_not_open_stops() {
    drop(ticker().handle(Input::Event(Event::Unwatch(1))));
}

#[test]
#[should_panic(expected = "a closed stream was open")]
fn a_close_after_the_performer_s_end_stops() {
    let mut core = ticker();
    let stream = watch(&mut core, 1);
    drop(core.handle(Input::Reply(stream.end())));
    drop(core.handle(Input::Event(Event::Unwatch(1))));
}

#[test]
#[should_panic(expected = "an identifier that was issued")]
fn an_item_under_an_identifier_not_issued_stops() {
    let stream = watch(&mut ticker(), 1);
    drop(ticker().handle(Input::Reply(stream.item(1))));
}

#[test]
#[should_panic(expected = "an output of its operation's type")]
fn a_stream_s_item_of_another_type_stops() {
    let step = ticker().handle(Input::Event(Event::Title(1)));
    let [Effect::Titles(titles)] = step.effects.as_slice() else {
        unreachable!("one stream is opened");
    };
    let mut core = ticker();
    let _: Stream<Ticks> = watch(&mut core, 1);
    drop(core.handle(Input::Reply(titles.item("one".to_owned()))));
}

#[test]
#[should_panic(expected = "a request is resolved and a stream is given items")]
fn a_stream_s_item_for_a_request_stops() {
    let (mut core, _) = request();
    let stream = watch(&mut ticker(), 1);
    drop(core.handle(Input::Reply(stream.item(1))));
}

#[test]
#[should_panic(expected = "a request is resolved and a stream is given items")]
fn a_stream_s_end_for_a_request_stops() {
    let (mut core, _) = request();
    let stream = watch(&mut ticker(), 1);
    drop(core.handle(Input::Reply(stream.end())));
}

#[test]
#[should_panic(expected = "a request is resolved and a stream is given items")]
fn a_resolution_for_a_stream_stops() {
    let (_, request) = request();
    let mut core = ticker();
    let _: Stream<Ticks> = watch(&mut core, 1);
    drop(core.handle(Input::Reply(request.resolve(Ok(1)))));
}
