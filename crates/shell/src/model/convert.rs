// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a view sends, as what a model takes: one function for each kind of view.
//!
//! A model converts as it drains its inbox, so that an outlet whose delivery is full gives back
//! the very item it was offered. A count needs no conversion: a view sends what the count object
//! takes.

use zganda_domain::entity::{Mailbox, Message};
use zganda_models::eager::EagerDiff;
use zganda_models::port::{Arrival, RecordArrival};
use zganda_runtime::view::{EagerSent, ListSent, RecordSent};

use super::row::{MailboxRow, MessageRow};

/// A lazy list's change, or the rows it asked for.
#[must_use]
pub fn list_arrival(sent: ListSent<Message>) -> Arrival<Message, MessageRow> {
    match sent {
        ListSent::Diff(diff) => Arrival::Diff(diff),
        ListSent::Rows(rows) => Arrival::Rows(
            rows.into_iter()
                .map(|(id, row)| (id, MessageRow(row)))
                .collect(),
        ),
    }
}

/// An eager list's change, with its rows.
#[must_use]
pub fn eager_diff(sent: EagerSent<Mailbox>) -> EagerDiff<Mailbox, MailboxRow> {
    let EagerSent { diff, rows } = sent;
    EagerDiff {
        diff,
        rows: rows
            .into_iter()
            .map(|(id, row)| (id, MailboxRow(row)))
            .collect(),
    }
}

/// A record's entity as it now is. How it changed does not matter to a record, which shows only
/// what is there now.
#[must_use]
pub fn record_arrival(sent: RecordSent<Message>) -> RecordArrival<MessageRow> {
    let RecordSent { diff: _, entity } = sent;
    entity.map_or(RecordArrival::Absent, |row| {
        RecordArrival::Present(MessageRow(row))
    })
}
