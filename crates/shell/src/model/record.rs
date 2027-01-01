// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `RecordObject` (declared in `model::record_object`), one message as QML binds to
//! it: whether it exists, and its subject.
//!
//! The properties share one change signal, `changed`. An arrival writes every property first and
//! only then emits it, once, so that a binding reading both never sees half of an update.
//! What a view sends comes from another thread through an [`Inbox`]; the sender's
//! [`Deliverer`](zganda_models::delivery::Deliverer) calls [`wake`] to queue a drain. A drain
//! shows only the newest arrival it takes: the older ones would be replaced before anything could
//! paint them.

use core::fmt;
use core::pin::Pin;

use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _};
use cxx_qt_lib::QString;
use zganda_domain::entity::Message;
use zganda_models::delivery::{DRAIN_SLICE, Drained, Inbox};
use zganda_models::port::RecordArrival;
use zganda_runtime::view::RecordSent;

use super::record_object::qobject;
use crate::model::convert::record_arrival;
use crate::model::queued::queue;
use crate::model::roles::subject;
use crate::model::row::MessageRow;

/// The Rust side of `RecordObject`: the properties, and where their changes come from. The
/// properties' fields are visible to the bridge beside this module, whose generated getters read
/// them.
#[derive(Default)]
pub struct Record {
    /// Whether the message exists: false until the source says it does, and again once it says
    /// the message is gone.
    pub(super) present: bool,
    /// The message's subject, or empty text while it is absent or has none.
    pub(super) subject: QString,
    /// What the view sends: the message as it now is, or that it is gone.
    inbox: Option<Inbox<RecordSent<Message>>>,
}

/// Written by hand so that it never shows the subject, which is private.
impl fmt::Debug for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Record")
            .field("present", &self.present)
            .field("connected", &self.inbox.is_some())
            .finish_non_exhaustive()
    }
}

/// Queues a drain of the record's inbox. The view's deliverer calls it, from the view's
/// thread, when it puts an item in an inbox that had no drain queued.
pub fn wake(thread: &CxxQtThread<qobject::RecordObject>) {
    queue(thread, qobject::RecordObject::drain);
}

impl qobject::RecordObject {
    /// Connects the record to a view: `inbox` brings what the view sends. What arrived before
    /// is shown at once.
    pub fn connect(mut self: Pin<&mut Self>, inbox: Inbox<RecordSent<Message>>) {
        self.as_mut().rust_mut().inbox = Some(inbox);
        self.drain();
    }

    /// Shows the newest of at most [`DRAIN_SLICE`] arrivals, then queues itself again if more
    /// may wait.
    fn drain(mut self: Pin<&mut Self>) {
        let mut newest = None;
        let drained = self.inbox.as_ref().map_or(Drained::Empty, |inbox| {
            inbox.drain(DRAIN_SLICE, |sent| newest = Some(sent))
        });
        if let Some(sent) = newest {
            self.as_mut().show(&record_arrival(sent));
        }
        if matches!(drained, Drained::More) {
            queue(&self.qt_thread(), Self::drain);
        }
    }

    /// Writes both properties from `arrival`, then emits `changed` once if either differs.
    ///
    /// The fields are written directly, as the properties have no setters, and the signal goes
    /// out only after both are written, so a binding that reads both never sees the new presence
    /// beside the old subject.
    fn show(mut self: Pin<&mut Self>, arrival: &RecordArrival<MessageRow>) {
        let (present, subject) = match arrival {
            // A message that could not be read is there, and has no subject to show.
            RecordArrival::Present(MessageRow(row)) => {
                (true, QString::from(row.as_ref().map_or("", subject)))
            }
            RecordArrival::Absent => (false, QString::default()),
        };
        let differs = {
            let mut record = self.as_mut().rust_mut();
            let differs = record.present != present || record.subject != subject;
            record.present = present;
            record.subject = subject;
            differs
        };
        if differs {
            self.changed();
        }
    }
}
