// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The owned value that runs an app: one input in, the effects and the changes out.

use core::fmt;

use crate::app::App;
use crate::compare::Compare;
use crate::pending::Pending;
use crate::reply::Reply;

/// What the driver takes.
#[derive(Debug, Clone, PartialEq)]
pub enum Input<Ev> {
    /// Something that happened.
    Event(Ev),
    /// A performer's reply.
    Reply(Reply),
}

/// What one input gave.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct Step<Ef, Ch> {
    /// The effects asked for, in order.
    pub effects: Vec<Ef>,
    /// What changed in the view model.
    pub changes: Vec<Ch>,
}

/// The change type of an app's view model.
pub type ChangeOf<A> = <<A as App>::ViewModel as Compare>::Change;

/// Owns the app, the model, the pending replies and the last view model.
pub struct Core<A: App> {
    app: A,
    model: A::Model,
    shown: A::ViewModel,
    pub(crate) pending: Pending<A::Event>,
}

impl<A: App> Core<A> {
    /// The driver, and the first view model, whole.
    #[must_use]
    pub fn new(app: A, model: A::Model) -> (Self, A::ViewModel) {
        let shown = app.view(&model);
        let first = shown.clone();
        (
            Self {
                app,
                model,
                shown,
                pending: Pending::new(),
            },
            first,
        )
    }

    /// Takes one input: runs `update` with the event it is or becomes, then `view`, and tells
    /// what changed. A reply to a stream that is no longer open gives an empty step.
    ///
    /// # Panics
    ///
    /// Each of these is a bug in the app or in a performer:
    ///
    /// - a reply to a request that is not pending;
    /// - a reply under an identifier this driver has not issued;
    /// - a reply whose output is not of its operation's type;
    /// - a resolution for a stream, or an item or end for a request;
    /// - a command that at any point has more than [`PENDING_MOST`](crate::PENDING_MOST) replies
    ///   pending;
    /// - a command that opens a stream whose operation equals an open stream's;
    /// - a command that closes a stream that is not open;
    /// - 2^64 or more identifiers asked for in one run.
    ///
    /// A panic in the app's `update` or `view` is not caught.
    pub fn handle(&mut self, input: Input<A::Event>) -> Step<A::Effect, ChangeOf<A>> {
        let arrived = match input {
            Input::Event(event) => Some(event),
            Input::Reply(reply) => self.pending.event(reply),
        };
        let Some(event) = arrived else {
            return Step {
                effects: Vec::new(),
                changes: Vec::new(),
            };
        };
        let command = self.app.update(event, &mut self.model);
        let effects = self.pending.take(command);
        let newer = self.app.view(&self.model);
        let changes = self.shown.changes(&newer);
        self.shown = newer;
        Step { effects, changes }
    }

    /// The model, to read.
    #[must_use]
    pub const fn model(&self) -> &A::Model {
        &self.model
    }
}

impl<A: App> fmt::Debug for Core<A> {
    /// Writes how many replies are pending, and how many of those are open streams': the kept
    /// functions have no printed form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Core")
            .field("pending", &self.pending.len())
            .field("streams", &self.pending.streams())
            .finish_non_exhaustive()
    }
}
