// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An app inside an app: a parent lifts each child's command into its own with `map_event` and
//! `map_effect`.

use super::counter::{self, Beep, Counter, Fetch};
use super::ticker::{self, Ticker, Ticks};
use crate::{App, Command, Compare, Core, Input, Step, Streamed};

/// Which of a parent's two children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

/// A parent of two apps of one kind, each with a model of its own.
struct Parent<A>(A);

/// Two counters.
type Desk = Parent<Counter>;

/// Two desks, so that a counter's command is mapped twice.
type Room = Parent<Desk>;

/// One value for each child.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Both<T> {
    left: T,
    right: T,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Event<E> {
    Child(Side, E),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Effect<F> {
    Child(Side, F),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Change<C> {
    Child(Side, C),
}

impl<V: Compare> Compare for Both<V> {
    type Change = Change<V::Change>;

    fn changes(&self, newer: &Self) -> Vec<Self::Change> {
        let Self { left, right } = self;
        let Self {
            left: new_left,
            right: new_right,
        } = newer;
        let lefts = left.changes(new_left).into_iter();
        let rights = right.changes(new_right).into_iter();
        lefts
            .map(|change| Change::Child(Side::Left, change))
            .chain(rights.map(|change| Change::Child(Side::Right, change)))
            .collect()
    }
}

impl<A: App> App for Parent<A> {
    type Event = Event<A::Event>;
    type Model = Both<A::Model>;
    type ViewModel = Both<A::ViewModel>;
    type Effect = Effect<A::Effect>;

    fn update(
        &self,
        event: Self::Event,
        model: &mut Self::Model,
    ) -> Command<Self::Effect, Self::Event> {
        let Event::Child(side, arrived) = event;
        let child = match side {
            Side::Left => &mut model.left,
            Side::Right => &mut model.right,
        };
        self.0
            .update(arrived, child)
            .map_event(move |answer| Event::Child(side, answer))
            .map_effect(move |effect| Effect::Child(side, effect))
    }

    fn view(&self, model: &Self::Model) -> Self::ViewModel {
        Both {
            left: self.0.view(&model.left),
            right: self.0.view(&model.right),
        }
    }
}

/// The same value for both children.
fn both<T: Clone>(value: T) -> Both<T> {
    Both {
        left: value.clone(),
        right: value,
    }
}

fn desk() -> Core<Desk> {
    let (core, _) = Core::new(Parent(Counter), both(0));
    core
}

#[test]
fn a_child_s_request_is_answered_as_the_child_s_own_event() {
    let mut core = desk();
    let step = core.handle(Input::Event(Event::Child(
        Side::Right,
        counter::Event::Ask(3),
    )));
    let [Effect::Child(Side::Right, counter::Effect::Fetch(request))] = step.effects.as_slice()
    else {
        unreachable!("one fetch is asked for, by the right child");
    };

    let answered = core.handle(Input::Reply(request.resolve(Ok(8))));
    assert_eq!(
        answered,
        Step {
            effects: Vec::new(),
            changes: vec![Change::Child(Side::Right, counter::Change::Total(8))],
        },
        "the right child's total changed"
    );
    assert_eq!(
        *core.model(),
        Both { left: 0, right: 8 },
        "the left child is left alone"
    );
}

#[test]
fn a_mapped_notify_is_wrapped_at_once() {
    let mut core = desk();
    let step = core.handle(Input::Event(Event::Child(Side::Left, counter::Event::Bump)));
    assert_eq!(
        step.effects,
        vec![Effect::Child(Side::Left, counter::Effect::Beep(Beep))],
        "the beep names its child"
    );
}

#[test]
fn mapping_keeps_the_order_asked() {
    let mut core = desk();
    let step = core.handle(Input::Event(Event::Child(
        Side::Left,
        counter::Event::Many(vec![1, 2]),
    )));
    let [
        Effect::Child(Side::Left, counter::Effect::Fetch(first)),
        Effect::Child(Side::Left, counter::Effect::Fetch(second)),
    ] = step.effects.as_slice()
    else {
        unreachable!("two fetches are asked for, by the left child");
    };
    assert_eq!(
        (first.id().get(), first.operation()),
        (1, &Fetch(1)),
        "the first asked"
    );
    assert_eq!(
        (second.id().get(), second.operation()),
        (2, &Fetch(2)),
        "the second asked"
    );
}

#[test]
fn a_command_mapped_twice_is_wrapped_twice() {
    let room: Room = Parent(Parent(Counter));
    let (mut core, _) = Core::new(room, both(both(0)));
    let step = core.handle(Input::Event(Event::Child(
        Side::Right,
        Event::Child(Side::Left, counter::Event::Ask(3)),
    )));
    let [Effect::Child(Side::Right, Effect::Child(Side::Left, counter::Effect::Fetch(request)))] =
        step.effects.as_slice()
    else {
        unreachable!("one fetch is asked for, by the right desk's left counter");
    };

    let answered = core.handle(Input::Reply(request.resolve(Ok(8))));
    assert_eq!(
        answered.changes,
        vec![Change::Child(
            Side::Right,
            Change::Child(Side::Left, counter::Change::Total(8))
        )],
        "one counter's total changed"
    );
    assert_eq!(
        *core.model(),
        Both {
            left: both(0),
            right: Both { left: 8, right: 0 },
        },
        "the reply reached the innermost counter that asked"
    );
}

/// Two tickers.
type Pair = Parent<Ticker>;

fn pair() -> Core<Pair> {
    let (core, _) = Core::new(Parent(Ticker), both(Vec::new()));
    core
}

#[test]
fn two_children_hold_streams_told_apart_by_their_operation() {
    let mut core = pair();
    let opened_left = core.handle(Input::Event(Event::Child(
        Side::Left,
        ticker::Event::Watch(1),
    )));
    let [Effect::Child(Side::Left, ticker::Effect::Ticks(left))] = opened_left.effects.as_slice()
    else {
        unreachable!("the left child opens one stream");
    };
    let opened_right = core.handle(Input::Event(Event::Child(
        Side::Right,
        ticker::Event::Watch(2),
    )));
    let [Effect::Child(Side::Right, ticker::Effect::Ticks(right))] =
        opened_right.effects.as_slice()
    else {
        unreachable!("the right child opens one stream");
    };

    let swapped = core.handle(Input::Event(Event::Child(
        Side::Left,
        ticker::Event::Swap(1, 3),
    )));
    let [
        Effect::Child(Side::Left, ticker::Effect::Closed(closed)),
        Effect::Child(Side::Left, ticker::Effect::Ticks(next)),
    ] = swapped.effects.as_slice()
    else {
        unreachable!("the left child closes a stream, then opens one");
    };
    assert_eq!(closed.id(), left.id(), "the left stream is closed");
    assert_eq!(next.operation(), &Ticks(3), "another is opened");

    assert!(
        core.handle(Input::Reply(left.item(4))).changes.is_empty(),
        "the closed stream's item is dropped"
    );
    drop(core.handle(Input::Reply(right.item(7))));
    assert_eq!(
        *core.model(),
        Both {
            left: Vec::new(),
            right: vec![(2, Streamed::Item(7))],
        },
        "the right child's items still arrive"
    );
}

#[test]
#[should_panic(expected = "a stream is opened once")]
fn two_children_asking_for_an_equal_stream_stop() {
    let mut core = pair();
    for side in [Side::Left, Side::Right] {
        drop(core.handle(Input::Event(Event::Child(side, ticker::Event::Watch(0)))));
    }
}

/// A parent of two tickers that holds the one stream both of them want.
struct Holder;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Held {
    Open,
    Ticked(Streamed<u64>),
    Child(Side, ticker::Event),
}

impl Holder {
    fn hand(
        side: Side,
        event: ticker::Event,
        model: &mut Both<ticker::Received>,
    ) -> Command<ticker::Effect, Held> {
        let child = match side {
            Side::Left => &mut model.left,
            Side::Right => &mut model.right,
        };
        Ticker
            .update(event, child)
            .map_event(move |answer| Held::Child(side, answer))
    }
}

impl App for Holder {
    type Event = Held;
    type Model = Both<ticker::Received>;
    type ViewModel = Both<ticker::Shown>;
    type Effect = ticker::Effect;

    fn update(&self, event: Held, model: &mut Self::Model) -> Command<ticker::Effect, Held> {
        match event {
            Held::Open => Command::stream(Ticks(0), Held::Ticked),
            Held::Ticked(streamed) => {
                let tick = ticker::Event::Ticked(0, streamed);
                let left = Self::hand(Side::Left, tick.clone(), model);
                left.and(Self::hand(Side::Right, tick, model))
            }
            Held::Child(side, arrived) => Self::hand(side, arrived, model),
        }
    }

    fn view(&self, model: &Self::Model) -> Self::ViewModel {
        Both {
            left: Ticker.view(&model.left),
            right: Ticker.view(&model.right),
        }
    }
}

#[test]
fn one_stream_both_children_want_is_held_by_the_parent() {
    let (mut core, _) = Core::new(Holder, both(Vec::new()));
    let step = core.handle(Input::Event(Held::Open));
    let [ticker::Effect::Ticks(stream)] = step.effects.as_slice() else {
        unreachable!("one stream is opened");
    };
    assert_eq!(stream.id().get(), 1, "the one identifier issued");
    assert_eq!(core.pending.len(), 1, "one stream is open");

    drop(core.handle(Input::Reply(stream.item(9))));
    assert_eq!(
        *core.model(),
        both(vec![(0, Streamed::Item(9))]),
        "both children got the item"
    );
}
