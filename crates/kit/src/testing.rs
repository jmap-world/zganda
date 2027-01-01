// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! For a test that calls `update` itself: what the driver does with a command and a reply, done
//! by hand. The identifiers and the kept functions are the driver's own, so the two cannot differ.

use core::fmt;

use crate::command::Command;
use crate::pending::Pending;
use crate::reply::Reply;

/// Stands where the driver's pending replies stand, for a test of `update` alone.
pub struct ByHand<Ev> {
    pending: Pending<Ev>,
}

impl<Ev: 'static> ByHand<Ev> {
    /// Nothing pending, and no identifier issued yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            pending: Pending::new(),
        }
    }

    /// The command's effects, as the driver would give them.
    ///
    /// # Panics
    ///
    /// Where [`Core::handle`](crate::Core::handle) would stop for the same command.
    pub fn take<Ef: 'static>(&mut self, command: Command<Ef, Ev>) -> Vec<Ef> {
        self.pending.take(command)
    }

    /// The event the kept function makes of a reply; `None` where the driver would drop it.
    ///
    /// # Panics
    ///
    /// Where [`Core::handle`](crate::Core::handle) would stop for the same reply.
    pub fn event(&mut self, reply: Reply) -> Option<Ev> {
        self.pending.event(reply)
    }
}

impl<Ev: 'static> Default for ByHand<Ev> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Ev: 'static> fmt::Debug for ByHand<Ev> {
    /// Writes how many replies are pending, and how many of those are open streams': the kept
    /// functions have no printed form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ByHand")
            .field("pending", &self.pending.len())
            .field("streams", &self.pending.streams())
            .finish_non_exhaustive()
    }
}
