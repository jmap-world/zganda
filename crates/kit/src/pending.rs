// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The replies the driver waits for, each under its identifier.

use std::collections::BTreeMap;

use crate::command::{Command, Entry, MakeEvent};
use crate::reply::{EffectId, Reply};

/// The most replies that may be pending at once.
///
/// Every entry is a request in flight. The program has few kinds of operation and few windows,
/// so a number this large is reached only by an `update` that asks without end, which it finds
/// within a millisecond.
pub const PENDING_MOST: usize = 1_024;

pub(crate) struct Pending<Ev> {
    /// How many identifiers have been issued; also the last one.
    issued: u64,
    kept: BTreeMap<EffectId, MakeEvent<Ev>>,
}

impl<Ev: 'static> Pending<Ev> {
    pub(crate) const fn new() -> Self {
        Self {
            issued: 0,
            kept: BTreeMap::new(),
        }
    }

    /// Issues identifiers, keeps the functions and gives the effects in the order asked.
    pub(crate) fn take<Ef: 'static>(&mut self, command: Command<Ef, Ev>) -> Vec<Ef> {
        command
            .entries
            .into_iter()
            .map(|entry| match entry {
                Entry::Notify(effect) => effect,
                Entry::Request { effect, then } => {
                    assert!(
                        self.kept.len() < PENDING_MOST,
                        "too many replies are pending"
                    );
                    self.issued = self
                        .issued
                        .checked_add(1)
                        .expect("one run issues fewer than 2^64 identifiers");
                    let id = EffectId(self.issued);
                    drop(self.kept.insert(id, then));
                    effect(id)
                }
            })
            .collect()
    }

    /// The event a reply becomes, or `None` for a reply that is dropped.
    pub(crate) fn event(&mut self, reply: Reply) -> Option<Ev> {
        let Reply { id, output } = reply;
        assert!(
            id.get() <= self.issued,
            "a reply carries an identifier that was issued"
        );
        let then = self.kept.remove(&id);
        assert!(then.is_some(), "a request is answered once");
        then.map(|make| make(output))
    }

    pub(crate) fn len(&self) -> usize {
        self.kept.len()
    }
}
