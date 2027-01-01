// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What `update` asks for, as data.
//!
//! The only code in a command is the functions a request, a stream and a close hold, because their
//! effects need an identifier that only the driver has, and each reply needs an event.

use core::fmt;

use crate::kind;
use crate::operation::Operation;
use crate::plain::Plain;
use crate::reply::{EffectId, Request, Stream, StreamClosed};
use crate::value::Value;

/// Makes an effect once its identifier is known.
pub(crate) type MakeEffect<Ef> = Box<dyn FnOnce(EffectId) -> Ef + Send>;

/// Makes the event a reply's output becomes.
pub(crate) type MakeEvent<Ev> = Box<dyn FnOnce(Value) -> Ev + Send>;

/// Makes the event each item of a stream, and its end, becomes.
pub(crate) type MakeStreamEvent<Ev> = Box<dyn Fn(Streamed<Value>) -> Ev + Send>;

/// What the function of a stream takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Streamed<O> {
    /// The next item.
    Item(O),
    /// The performer has ended the stream: nothing follows.
    Ended,
}

pub(crate) enum Entry<Ef, Ev> {
    Notify(Ef),
    Request {
        effect: MakeEffect<Ef>,
        then: MakeEvent<Ev>,
    },
    Stream {
        /// The operation, by which the stream is closed.
        name: Value,
        effect: MakeEffect<Ef>,
        then: MakeStreamEvent<Ev>,
    },
    Close {
        /// The operation of the stream to close.
        name: Value,
        effect: MakeEffect<Ef>,
    },
}

/// A list of effects to perform, each request and stream with the events its replies become.
///
/// A command is combined with others, never sequenced: the next step is asked for when the
/// reply's event arrives.
#[must_use]
pub struct Command<Ef, Ev> {
    pub(crate) entries: Vec<Entry<Ef, Ev>>,
}

impl<Ef: 'static, Ev: 'static> Command<Ef, Ev> {
    /// Nothing to do.
    pub const fn none() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Asks for an operation that gets no reply.
    pub fn notify<Op>(operation: Op) -> Self
    where
        Op: Operation<Kind = kind::Notify>,
        Ef: From<Op>,
    {
        Self {
            entries: vec![Entry::Notify(Ef::from(operation))],
        }
    }

    /// Asks for an operation that gets one reply, which `then` turns into an event.
    ///
    /// # Panics
    ///
    /// Not here, but when the reply arrives: if its output is of another type than this
    /// operation's, as only a reply made for another driver's request can be.
    pub fn request<Op, O, F>(operation: Op, then: F) -> Self
    where
        Op: Operation<Kind = kind::Request<O>>,
        O: Plain,
        Ef: From<Request<Op>>,
        F: FnOnce(O) -> Ev + Send + 'static,
    {
        Self {
            entries: vec![Entry::Request {
                effect: Box::new(move |id| Ef::from(Request { id, operation })),
                then: Box::new(move |output| {
                    then(
                        output
                            .take()
                            .expect("a reply holds an output of its operation's type"),
                    )
                }),
            }],
        }
    }

    /// Opens a stream, whose items and end `then` turns into events. The operation names the
    /// stream, so no two open streams may have equal operations.
    ///
    /// `then` is `Fn`: what a stream has seen is state, which belongs in the model.
    ///
    /// # Panics
    ///
    /// Not here, but when an item arrives: if it is of another type than this operation's, as
    /// only an item made for another driver's stream can be.
    pub fn stream<Op, O, F>(operation: Op, then: F) -> Self
    where
        Op: Operation<Kind = kind::Stream<O>>,
        O: Plain,
        Ef: From<Stream<Op>>,
        F: Fn(Streamed<O>) -> Ev + Send + 'static,
    {
        Self {
            entries: vec![Entry::Stream {
                name: Value::new(operation.clone()),
                effect: Box::new(move |id| Ef::from(Stream { id, operation })),
                then: Box::new(move |streamed| {
                    then(match streamed {
                        Streamed::Item(output) => Streamed::Item(
                            output
                                .take()
                                .expect("a reply holds an output of its operation's type"),
                        ),
                        Streamed::Ended => Streamed::Ended,
                    })
                }),
            }],
        }
    }

    /// Closes the open stream whose operation equals this one.
    pub fn close<Op, O>(operation: Op) -> Self
    where
        Op: Operation<Kind = kind::Stream<O>>,
        Ef: From<StreamClosed>,
    {
        Self {
            entries: vec![Entry::Close {
                name: Value::new(operation),
                effect: Box::new(|id| Ef::from(StreamClosed { id })),
            }],
        }
    }

    /// The same effects, with every reply's event passed through `map`: how a parent takes a
    /// child's replies as its own events.
    pub fn map_event<Ev2, F>(self, map: F) -> Command<Ef, Ev2>
    where
        Ev2: 'static,
        F: Fn(Ev) -> Ev2 + Clone + Send + 'static,
    {
        Command {
            entries: self
                .entries
                .into_iter()
                .map(|entry| match entry {
                    Entry::Notify(effect) => Entry::Notify(effect),
                    Entry::Request { effect, then } => {
                        let wrap = map.clone();
                        Entry::Request {
                            effect,
                            then: Box::new(move |output| wrap(then(output))),
                        }
                    }
                    Entry::Stream { name, effect, then } => {
                        let wrap = map.clone();
                        Entry::Stream {
                            name,
                            effect,
                            then: Box::new(move |streamed| wrap(then(streamed))),
                        }
                    }
                    Entry::Close { name, effect } => Entry::Close { name, effect },
                })
                .collect(),
        }
    }

    /// The same replies, with every effect passed through `map`: how a parent asks for a child's
    /// effects as its own.
    pub fn map_effect<Ef2, F>(self, map: F) -> Command<Ef2, Ev>
    where
        Ef2: 'static,
        F: Fn(Ef) -> Ef2 + Clone + Send + 'static,
    {
        Command {
            entries: self
                .entries
                .into_iter()
                .map(|entry| match entry {
                    Entry::Notify(effect) => Entry::Notify(map(effect)),
                    Entry::Request { effect, then } => {
                        // The effect does not exist until its identifier does.
                        let wrap = map.clone();
                        Entry::Request {
                            effect: Box::new(move |id| wrap(effect(id))),
                            then,
                        }
                    }
                    Entry::Stream { name, effect, then } => {
                        let wrap = map.clone();
                        Entry::Stream {
                            name,
                            effect: Box::new(move |id| wrap(effect(id))),
                            then,
                        }
                    }
                    Entry::Close { name, effect } => {
                        let wrap = map.clone();
                        Entry::Close {
                            name,
                            effect: Box::new(move |id| wrap(effect(id))),
                        }
                    }
                })
                .collect(),
        }
    }

    /// Both lists, this one's first.
    pub fn and(mut self, other: Self) -> Self {
        self.entries.extend(other.entries);
        self
    }

    /// Every list, in the order given.
    pub fn all(commands: impl IntoIterator<Item = Self>) -> Self {
        Self {
            entries: commands
                .into_iter()
                .flat_map(|command| command.entries)
                .collect(),
        }
    }
}

impl<Ef, Ev> fmt::Debug for Command<Ef, Ev> {
    /// Writes how many of each kind are held: the functions have no printed form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut notifies = 0_usize;
        let mut requests = 0_usize;
        let mut streams = 0_usize;
        let mut closes = 0_usize;
        for entry in &self.entries {
            match entry {
                Entry::Notify(_) => notifies = notifies.saturating_add(1),
                Entry::Request { effect: _, then: _ } => requests = requests.saturating_add(1),
                Entry::Stream {
                    name: _,
                    effect: _,
                    then: _,
                } => streams = streams.saturating_add(1),
                Entry::Close { name: _, effect: _ } => closes = closes.saturating_add(1),
            }
        }
        f.debug_struct("Command")
            .field("notifies", &notifies)
            .field("requests", &requests)
            .field("streams", &streams)
            .field("closes", &closes)
            .finish_non_exhaustive()
    }
}
