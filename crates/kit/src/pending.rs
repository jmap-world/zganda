// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The replies the driver waits for, each under its identifier.

use std::collections::BTreeMap;

use crate::command::{Command, Entry, MakeEvent, MakeStreamEvent, Streamed};
use crate::reply::{Body, EffectId, Reply};
use crate::value::Value;

/// The most replies that may be pending at once.
///
/// Every entry is a request in flight or an open stream. The program has few kinds of operation
/// and few windows, so only an `update` that asks without end comes near this number, and such an
/// `update` reaches the bound within a millisecond.
pub const PENDING_MOST: usize = 1_024;

pub(crate) struct Pending<Ev> {
    /// How many identifiers have been issued; also the last one.
    issued: u64,
    kept: BTreeMap<EffectId, Kept<Ev>>,
}

/// What is kept under an identifier until its last reply.
enum Kept<Ev> {
    Request(MakeEvent<Ev>),
    Stream {
        name: Value,
        then: MakeStreamEvent<Ev>,
    },
}

impl<Ev: 'static> Pending<Ev> {
    pub(crate) const fn new() -> Self {
        Self {
            issued: 0,
            kept: BTreeMap::new(),
        }
    }

    /// Issues identifiers, keeps the functions, removes what is closed and gives the effects in
    /// the order asked.
    pub(crate) fn take<Ef: 'static>(&mut self, command: Command<Ef, Ev>) -> Vec<Ef> {
        command
            .entries
            .into_iter()
            .map(|entry| match entry {
                Entry::Notify(effect) => effect,
                Entry::Request { effect, then } => effect(self.keep(Kept::Request(then))),
                Entry::Stream { name, effect, then } => {
                    assert!(self.open(&name).is_none(), "a stream is opened once");
                    effect(self.keep(Kept::Stream { name, then }))
                }
                Entry::Close { name, effect } => {
                    let id = self.open(&name).expect("a closed stream was open");
                    drop(self.kept.remove(&id));
                    effect(id)
                }
            })
            .collect()
    }

    /// Issues the next identifier and keeps `kept` under it.
    fn keep(&mut self, kept: Kept<Ev>) -> EffectId {
        assert!(
            self.kept.len() < PENDING_MOST,
            "too many replies are pending"
        );
        self.issued = self
            .issued
            .checked_add(1)
            .expect("one run issues fewer than 2^64 identifiers");
        let id = EffectId(self.issued);
        drop(self.kept.insert(id, kept));
        id
    }

    /// The identifier of the open stream whose operation is `name`.
    fn open(&self, name: &Value) -> Option<EffectId> {
        self.kept.iter().find_map(|(id, kept)| match kept {
            Kept::Request(_) => None,
            Kept::Stream {
                name: open,
                then: _,
            } => (open == name).then_some(*id),
        })
    }

    /// The event a reply becomes, or `None` for a reply that is dropped.
    ///
    /// An item or end of a stream that is not open is dropped. The core may have closed the stream
    /// while the reply was on its way. A performer that sends more after its own end is dropped
    /// too, because telling it apart would need a record of every closed stream, which grows for
    /// ever.
    pub(crate) fn event(&mut self, reply: Reply) -> Option<Ev> {
        const WRONG_KIND: &str = "a request is resolved and a stream is given items";
        let Reply { id, body } = reply;
        assert!(
            id.get() <= self.issued,
            "a reply carries an identifier that was issued"
        );
        match body {
            Body::Resolved(output) => match self.kept.remove(&id) {
                Some(Kept::Request(then)) => Some(then(output)),
                Some(Kept::Stream { name: _, then: _ }) => unreachable!("{WRONG_KIND}"),
                None => unreachable!("a request is answered once"),
            },
            Body::Item(output) => match self.kept.get(&id) {
                Some(Kept::Stream { name: _, then }) => Some(then(Streamed::Item(output))),
                Some(Kept::Request(_)) => unreachable!("{WRONG_KIND}"),
                None => None,
            },
            Body::Ended => match self.kept.remove(&id) {
                Some(Kept::Stream { name: _, then }) => Some(then(Streamed::Ended)),
                Some(Kept::Request(_)) => unreachable!("{WRONG_KIND}"),
                None => None,
            },
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.kept.len()
    }

    /// How many of the pending entries are open streams.
    pub(crate) fn streams(&self) -> usize {
        self.kept
            .values()
            .filter(|kept| match kept {
                Kept::Request(_) => false,
                Kept::Stream { name: _, then: _ } => true,
            })
            .count()
    }
}
