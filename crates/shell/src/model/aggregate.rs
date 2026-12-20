// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `AggregateObject` (declared in `model::aggregate_object`), one count as QML binds
//! to it, such as the number of messages in a list.
//!
//! Each change is a reset to a new count, from a source on another thread through an [`Inbox`];
//! the source's [`Deliverer`](zganda_models::delivery::Deliverer) calls [`wake`] to queue a
//! drain. A drain applies every change it takes and shows the count they leave, notifying once
//! through `changed`.

use core::fmt;
use core::pin::Pin;

use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _};
use zganda_domain::diff::{AggregateDiff, apply_aggregate};
use zganda_domain::number::Count;
use zganda_models::delivery::{DRAIN_SLICE, Drained, Inbox};

use super::aggregate_object::qobject;
use crate::model::queued::queue;

/// The Rust side of `AggregateObject`: the count, as the domain holds it and as QML reads it,
/// and where its changes come from.
pub struct Aggregate {
    /// The count every change so far leaves.
    held: Count,
    /// The count as QML reads it: Qt's `qlonglong`. Visible to the bridge beside this module,
    /// whose generated getter reads it.
    pub(super) count: i64,
    /// What the source sends: each change to the count.
    inbox: Option<Inbox<AggregateDiff>>,
}

impl Default for Aggregate {
    fn default() -> Self {
        Self {
            held: Count::new(0),
            count: 0,
            inbox: None,
        }
    }
}

/// Written by hand, as the inbox's items have no place in it.
impl fmt::Debug for Aggregate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Aggregate")
            .field("held", &self.held)
            .field("connected", &self.inbox.is_some())
            .finish_non_exhaustive()
    }
}

/// Queues a drain of the aggregate's inbox. The source's deliverer calls it, from the source's
/// thread, when it puts an item in an inbox that had no drain queued.
pub fn wake(thread: &CxxQtThread<qobject::AggregateObject>) {
    queue(thread, qobject::AggregateObject::drain);
}

impl qobject::AggregateObject {
    /// Connects the aggregate to its source: `inbox` brings what the source sends. What arrived
    /// before is shown at once.
    pub fn connect(mut self: Pin<&mut Self>, inbox: Inbox<AggregateDiff>) {
        self.as_mut().rust_mut().inbox = Some(inbox);
        self.drain();
    }

    /// Applies at most [`DRAIN_SLICE`] changes and shows the count they leave, then queues
    /// itself again if more may wait.
    ///
    /// # Panics
    ///
    /// When the count passes Qt's `qlonglong`: no list holds 2^63 rows, so such a count is a bug
    /// in the source.
    fn drain(mut self: Pin<&mut Self>) {
        let mut held = self.held;
        let drained = self.inbox.as_ref().map_or(Drained::Empty, |inbox| {
            inbox.drain(DRAIN_SLICE, |diff| apply_aggregate(&mut held, diff))
        });
        let count = i64::try_from(held.get()).expect("a count of rows fits in Qt's qlonglong");
        let differs = {
            let mut aggregate = self.as_mut().rust_mut();
            aggregate.held = held;
            let differs = aggregate.count != count;
            aggregate.count = count;
            differs
        };
        if differs {
            self.as_mut().changed();
        }
        if matches!(drained, Drained::More) {
            queue(&self.qt_thread(), Self::drain);
        }
    }
}
