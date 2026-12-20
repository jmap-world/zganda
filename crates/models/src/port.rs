// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Where a list's requests for rows go, and what comes back. A source of rows, such as a store
//! reader, implements this side; the list state knows nothing else about it.

use core::fmt;

use zganda_domain::diff::ListDiff;
use zganda_domain::id::Id;

/// The identifiers of the rows a list asks for, oldest ask first, never empty: a list makes one
/// only when it has rows to ask for.
pub struct Request<K>(Vec<Id<K>>);

impl<K> Request<K> {
    /// A request for `ids`, which holds at least one identifier.
    pub(crate) const fn new(ids: Vec<Id<K>>) -> Self {
        Self(ids)
    }

    /// The identifiers asked for, oldest ask first.
    #[must_use]
    pub const fn ids(&self) -> &[Id<K>] {
        self.0.as_slice()
    }
}

/// Written by hand, as [`Id`]'s traits are, so that it asks nothing of `K`.
impl<K> fmt::Debug for Request<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Request").field(&self.0).finish()
    }
}

/// Where a list sends its requests for rows.
///
/// The list calls it on the GUI thread, which must never wait, so it must not block.
pub trait RequestSink<K>: Send {
    /// Passes `request` on to the source without waiting.
    ///
    /// # Errors
    ///
    /// Gives `request` back when the source has no room for it now. The list keeps the rows
    /// asked for, so they travel with its next request, but nothing retries on its own: the
    /// caller must schedule another take of the list's request.
    fn offer(&self, request: Request<K>) -> Result<(), Request<K>>;
}

/// What a source sends a list, in one stream and in order: a change to the list, or rows it
/// asked for.
///
/// A source sends a row as it was no earlier than the last diff sent before it. So a row read
/// before a change arrives before that change's diff, which marks it stale and asks for it again.
pub enum Arrival<K, R> {
    /// A change to the list's rows.
    Diff(ListDiff<K>),
    /// Rows, each with the identifier it was asked for under.
    Rows(Vec<(Id<K>, R)>),
}

/// Written by hand so that it asks nothing of `K` and never shows a row's content, which may be
/// private: rows are shown only by their number.
impl<K, R> fmt::Debug for Arrival<K, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Diff(diff) => f.debug_tuple("Diff").field(diff).finish(),
            Self::Rows(rows) => f.debug_struct("Rows").field("count", &rows.len()).finish(),
        }
    }
}

/// What a source sends a record that shows one entity: the entity as it now is, or word that it
/// is gone. The content travels with the change, as a record is eager.
pub enum RecordArrival<R> {
    /// The entity exists, with its content now.
    Present(R),
    /// The entity does not exist, or no longer does.
    Absent,
}

/// Written by hand so that it never shows the entity's content, which may be private.
impl<R> fmt::Debug for RecordArrival<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Present(_) => f.write_str("Present"),
            Self::Absent => f.write_str("Absent"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};

    use zganda_domain::diff::Reset;

    use super::*;

    /// A sink over a bounded channel, as a source on another thread would offer.
    struct Channel(SyncSender<Request<()>>);

    impl RequestSink<()> for Channel {
        fn offer(&self, request: Request<()>) -> Result<(), Request<()>> {
            self.0.try_send(request).map_err(|refused| match refused {
                TrySendError::Full(back) | TrySendError::Disconnected(back) => back,
            })
        }
    }

    fn id(raw: u64) -> Id<()> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    #[test]
    fn a_full_sink_gives_the_request_back() {
        let (sender, receiver): (SyncSender<Request<()>>, Receiver<Request<()>>) = sync_channel(1);
        let sink = Channel(sender);
        assert!(
            sink.offer(Request::new(vec![id(1)])).is_ok(),
            "room for one"
        );
        let back = sink
            .offer(Request::new(vec![id(2), id(3)]))
            .expect_err("the channel is full");
        assert_eq!(
            back.ids(),
            &[id(2), id(3)],
            "the refused request comes back whole"
        );
        assert_eq!(
            format!("{back:?}"),
            "Request([Id(2), Id(3)])",
            "the debug form names the identifiers",
        );
        let taken = receiver.try_recv().expect("the first request waits");
        assert_eq!(taken.ids(), &[id(1)], "the first request arrived");
    }

    #[test]
    fn an_arrival_shows_its_diff_or_how_many_rows_it_holds() {
        let diff: Arrival<(), &'static str> = Arrival::Diff(ListDiff::Reset(
            Reset::new(Vec::new()).expect("an empty list"),
        ));
        let rows: Arrival<(), &'static str> = Arrival::Rows(vec![(id(1), "private")]);
        assert!(
            format!("{diff:?}").starts_with("Diff("),
            "a diff is shown as itself"
        );
        assert_eq!(
            format!("{rows:?}"),
            "Rows { count: 1 }",
            "a row's content is never shown",
        );
    }

    #[test]
    fn a_record_arrival_never_shows_its_content() {
        let present: RecordArrival<&'static str> = RecordArrival::Present("private");
        let absent: RecordArrival<&'static str> = RecordArrival::Absent;
        assert_eq!(
            format!("{present:?}"),
            "Present",
            "the content is not shown"
        );
        assert_eq!(format!("{absent:?}"), "Absent", "absence is shown by name");
    }
}
