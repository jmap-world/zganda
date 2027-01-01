// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What `update` asks for, as data.
//!
//! The only code in a command is the two functions a request holds, because its effect needs an
//! identifier that only the driver can give, and its reply needs an event.

use core::fmt;

use crate::kind;
use crate::operation::Operation;
use crate::plain::Plain;
use crate::reply::{EffectId, Request};
use crate::value::Value;

/// Makes a request's effect once its identifier is known.
pub(crate) type MakeEffect<Ef> = Box<dyn FnOnce(EffectId) -> Ef + Send>;

/// Makes the event a reply's output becomes.
pub(crate) type MakeEvent<Ev> = Box<dyn FnOnce(Value) -> Ev + Send>;

pub(crate) enum Entry<Ef, Ev> {
    Notify(Ef),
    Request {
        effect: MakeEffect<Ef>,
        then: MakeEvent<Ev>,
    },
}

/// A list of effects to perform, each request with the event its reply becomes.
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
                        // A request's effect does not exist until its identifier does.
                        let wrap = map.clone();
                        Entry::Request {
                            effect: Box::new(move |id| wrap(effect(id))),
                            then,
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
        for entry in &self.entries {
            match entry {
                Entry::Notify(_) => notifies = notifies.saturating_add(1),
                Entry::Request { effect: _, then: _ } => requests = requests.saturating_add(1),
            }
        }
        f.debug_struct("Command")
            .field("notifies", &notifies)
            .field("requests", &requests)
            .finish_non_exhaustive()
    }
}
