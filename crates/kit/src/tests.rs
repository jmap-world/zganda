// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The driver, over the counter app.

mod counter;
mod models;
mod nested;
mod ticker;

use self::counter::{Beep, Change, Code, Counter, Effect, Event, Fetch, Shown, Spell};
use crate::testing::ByHand;
use crate::{App as _, Command, Core, Input, PENDING_MOST, Reply, Request, Step, Streamed};

fn core() -> Core<Counter> {
    let (core, _) = Core::new(Counter, 0);
    core
}

/// The requests for numbers that one event asks for.
fn fetches(core: &mut Core<Counter>, event: Event) -> Vec<Request<Fetch>> {
    core.handle(Input::Event(event))
        .effects
        .into_iter()
        .map(|effect| match effect {
            Effect::Fetch(request) => request,
            Effect::Beep(Beep) => unreachable!("a beep is not a fetch"),
            Effect::Spell(_) => unreachable!("a name is not a fetch"),
        })
        .collect()
}

/// The one request for a number that one event asks for.
fn fetch(core: &mut Core<Counter>, event: Event) -> Request<Fetch> {
    let mut requests = fetches(core, event);
    assert_eq!(requests.len(), 1, "one request is asked for");
    requests.pop().expect("there is one request")
}

/// The one request for a name that one event asks for.
fn spell(core: &mut Core<Counter>, event: Event) -> Request<Spell> {
    let step = core.handle(Input::Event(event));
    let [Effect::Spell(request)] = step.effects.as_slice() else {
        unreachable!("one name is asked for");
    };
    request.clone()
}

fn nothing() -> Step<Effect, Change> {
    Step {
        effects: Vec::new(),
        changes: Vec::new(),
    }
}

#[test]
fn the_first_view_model_is_given_whole() {
    let (core, shown) = Core::new(Counter, 0);
    assert_eq!(shown, Shown { total: 0 }, "the view of the first model");
    assert_eq!(*core.model(), 0, "the model is the one given");
}

#[test]
fn a_notify_leaves_and_keeps_nothing() {
    let mut core = core();
    let step = core.handle(Input::Event(Event::Bump));
    assert_eq!(step.effects, vec![Effect::Beep(Beep)], "one notify leaves");
    assert_eq!(step.changes, vec![Change::Total(1)], "the total changed");
    assert_eq!(core.pending.len(), 0, "a notify waits for no reply");
}

#[test]
fn a_request_is_answered_once_under_the_first_identifier() {
    let mut core = core();
    let step = core.handle(Input::Event(Event::Ask(3)));
    let [Effect::Fetch(request)] = step.effects.as_slice() else {
        unreachable!("one fetch is asked for");
    };
    assert_eq!(request.id().get(), 1, "the first identifier");
    assert_eq!(request.operation(), &Fetch(3), "the operation asked for");
    assert!(step.changes.is_empty(), "asking changes nothing shown");

    let answered = core.handle(Input::Reply(request.resolve(Ok(8))));
    assert!(answered.effects.is_empty(), "the answer asks for nothing");
    assert_eq!(
        answered.changes,
        vec![Change::Total(8)],
        "the total changed"
    );
    assert_eq!(*core.model(), 8, "the model holds the answer");
    assert_eq!(core.pending.len(), 0, "nothing is pending");
}

#[test]
fn identifiers_count_up_and_are_never_used_twice() {
    let mut core = core();
    let requests = fetches(&mut core, Event::Many(vec![1, 2]));
    let asked: Vec<(u64, u8)> = requests
        .iter()
        .map(|request| (request.id().get(), request.operation().0))
        .collect();
    assert_eq!(
        asked,
        vec![(1, 1), (2, 2)],
        "identifiers in the order asked"
    );

    let second = requests.last().expect("two requests were asked for");
    drop(core.handle(Input::Reply(second.resolve(Ok(2)))));
    assert_eq!(
        fetch(&mut core, Event::Ask(5)).id().get(),
        3,
        "an answered identifier is not used again"
    );
}

#[test]
fn an_event_that_changes_nothing_gives_an_empty_step() {
    let mut core = core();
    assert_eq!(
        core.handle(Input::Event(Event::Got(9, Err(Code::Broken)))),
        nothing(),
        "a failure leaves the total"
    );
    assert_eq!(
        core.handle(Input::Event(Event::Many(Vec::new()))),
        nothing(),
        "nothing is asked for"
    );
}

#[test]
fn a_reply_is_plain_data() {
    let mut core = core();
    let first = fetch(&mut core, Event::Ask(1));
    let second = fetch(&mut core, Event::Ask(1));
    let reply = first.resolve(Err(Code::Broken));
    assert_eq!(reply.clone(), reply, "a reply equals its clone");
    assert_ne!(reply, first.resolve(Ok(1)), "another output");
    assert_ne!(
        reply,
        second.resolve(Err(Code::Broken)),
        "another identifier"
    );
    let printed = format!("{reply:?}");
    assert!(
        printed.contains("Broken"),
        "the output is printed: {printed}"
    );
    let input: Input<Event> = Input::Reply(reply);
    assert_eq!(input.clone(), input, "an input equals its clone");
}

#[test]
#[should_panic(expected = "a request is answered once")]
fn a_request_answered_twice_stops() {
    let mut core = core();
    let request = fetch(&mut core, Event::Ask(3));
    let reply = request.resolve(Ok(8));
    drop(core.handle(Input::Reply(reply.clone())));
    drop(core.handle(Input::Reply(reply)));
}

#[test]
#[should_panic(expected = "an identifier that was issued")]
fn a_reply_under_an_identifier_not_issued_stops() {
    let reply: Reply = fetch(&mut core(), Event::Ask(1)).resolve(Ok(1));
    drop(core().handle(Input::Reply(reply)));
}

#[test]
#[should_panic(expected = "an output of its operation's type")]
fn a_reply_of_another_type_stops() {
    let mut asked_number = core();
    let _: Request<Fetch> = fetch(&mut asked_number, Event::Ask(1));
    let reply = spell(&mut core(), Event::Name(1)).resolve("one".to_owned());
    drop(asked_number.handle(Input::Reply(reply)));
}

#[test]
fn the_bound_itself_is_allowed() {
    let mut core = core();
    let requests = fetches(&mut core, Event::Many(vec![0; PENDING_MOST]));
    assert_eq!(requests.len(), PENDING_MOST, "every request leaves");
    assert_eq!(core.pending.len(), PENDING_MOST, "every request is pending");
}

#[test]
#[should_panic(expected = "too many replies are pending")]
fn more_than_the_bound_pending_stops() {
    let numbers = vec![0; PENDING_MOST.saturating_add(1)];
    drop(core().handle(Input::Event(Event::Many(numbers))));
}

#[test]
fn the_driver_is_send() {
    fn is_send<T: Send>() {}
    is_send::<Core<Counter>>();
}

#[test]
fn a_command_and_the_driver_print_counts() {
    let app_command = Command::<Effect, Event>::all([
        Command::notify(Beep),
        Command::request(Fetch(1), |output| Event::Got(1, output)),
        Command::request(Spell(2), |name| Event::Named(2, name)),
    ]);
    assert_eq!(
        format!("{app_command:?}"),
        "Command { notifies: 1, requests: 2, streams: 0, closes: 0, .. }",
        "a command prints its counts"
    );
    let mut core = core();
    let _: Request<Fetch> = fetch(&mut core, Event::Ask(1));
    assert_eq!(
        format!("{core:?}"),
        "Core { pending: 1, streams: 0, .. }",
        "the driver prints how many replies are pending"
    );
}

#[test]
fn update_is_tested_with_no_driver() {
    let mut model = 0;
    let mut by_hand = ByHand::new();
    let effects = by_hand.take(Counter.update(Event::Ask(3), &mut model));
    let [Effect::Fetch(request)] = effects.as_slice() else {
        unreachable!("one fetch is asked for");
    };
    let event = by_hand
        .event(request.resolve(Ok(8)))
        .expect("a request's answer gives an event");
    let next = by_hand.take(Counter.update(event, &mut model));
    assert!(next.is_empty(), "the answer asks for nothing");
    assert_eq!(model, 8, "the model holds the answer");
}

#[test]
fn a_reply_the_driver_would_drop_gives_no_event_by_hand() {
    let mut by_hand: ByHand<Streamed<u64>> = ByHand::default();
    let opened: Vec<ticker::Effect> = by_hand.take(Command::stream(ticker::Ticks(1), |tick| tick));
    assert_eq!(
        format!("{by_hand:?}"),
        "ByHand { pending: 1, streams: 1, .. }",
        "the helper prints counts"
    );
    let [ticker::Effect::Ticks(stream)] = opened.as_slice() else {
        unreachable!("one stream is opened");
    };
    assert_eq!(
        by_hand.event(stream.end()),
        Some(Streamed::Ended),
        "the end of an open stream"
    );
    assert_eq!(
        by_hand.event(stream.item(1)),
        None,
        "an item after the end is dropped"
    );
}
