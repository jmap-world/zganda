// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The synthetic source and the object that holds the four views it feeds.
//!
//! A million rows start without a row being read, rows a view reads are answered, the source's
//! thread ends before the source or the object is gone, every sample text builds through the
//! domain's constructors, every date is in the past, the rows and mailboxes are capped, and a new
//! rate of play applies at once.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use cxx_qt_lib::{QModelIndex, QString};
use libtest_mimic::Trial;
use zganda_domain::diff::{AggregateDiff, ListDiff};
use zganda_domain::entity::{Header, Mailbox, Message};
use zganda_domain::id::Id;
use zganda_models::delivery::{DELIVERY_BOUND, Drained, Inbox, delivery};
use zganda_models::eager::{EAGER_MOST, EagerDiff};
use zganda_models::port::{Arrival, RecordArrival};
use zganda_shell::model::roles::Role;
use zganda_shell::synthetic::rows;
use zganda_shell::synthetic::source::{MOST_PER_SECOND, MOST_ROWS, Outlet, Outlets, Source};
use zganda_shell::synthetic::views::qobject::synthetic_views_new;
use zganda_shell::testing::app::TestApplication;

/// The trials of the synthetic source.
pub fn trials() -> Vec<Trial> {
    vec![
        super::trial(
            "synthetic::a_million_rows_start_without_reading_any",
            a_million_rows_start_without_reading_any,
        ),
        super::trial(
            "synthetic::rows_a_view_reads_are_answered",
            rows_a_view_reads_are_answered,
        ),
        super::trial(
            "synthetic::the_thread_is_joined_when_the_views_go",
            the_thread_is_joined_when_the_views_go,
        ),
        super::trial(
            "synthetic::dropping_the_source_waits_for_its_thread",
            dropping_the_source_waits_for_its_thread,
        ),
        super::trial(
            "synthetic::every_sample_text_builds",
            every_sample_text_builds,
        ),
        super::trial(
            "synthetic::the_newest_date_is_in_the_past",
            the_newest_date_is_in_the_past,
        ),
        super::trial(
            "synthetic::rows_and_mailboxes_are_capped",
            rows_and_mailboxes_are_capped,
        ),
        super::trial(
            "synthetic::a_new_rate_applies_at_once",
            a_new_rate_applies_at_once,
        ),
    ]
}

/// How long a trial waits for the source's thread to answer before it fails.
const PATIENCE: Duration = Duration::from_secs(10);

/// Long enough at a thousand diffs a second for the source to fill a channel nobody drains.
const FILL: Duration = Duration::from_millis(400);

/// A million rows and three hundred mailboxes are shown once the posted events are delivered,
/// with the count and the record set, and no row has been asked for: nothing read one.
fn a_million_rows_start_without_reading_any() {
    let application = TestApplication::start();
    let mut views = synthetic_views_new();
    views.pin_mut().start(1_000_000_i32, 300_i32);
    application.process_posted();
    let root = QModelIndex::default();
    assert_eq!(
        views.message_list().row_count(&root),
        1_000_000_i32,
        "the list holds a million rows"
    );
    assert_eq!(
        views.mailbox_tree().row_count(&root),
        300_i32,
        "every mailbox is shown, each new row expanded"
    );
    assert_eq!(
        *views.aggregate_object().count(),
        1_000_000_i64,
        "the count is the list's length"
    );
    assert!(
        *views.record_object().present(),
        "the record shows the first message"
    );
    assert_eq!(
        views.requests_offered(),
        0,
        "no row was read, so none was asked for"
    );
}

/// A row a view reads shows a placeholder and is asked for; the source's thread answers it, and
/// the row then shows the subject the sample rows give its identifier.
fn rows_a_view_reads_are_answered() {
    let application = TestApplication::start();
    let mut views = synthetic_views_new();
    views.pin_mut().start(100_i32, 10_i32);
    application.process_posted();
    let list = views.message_list();
    let index = list.index(0_i32, 0_i32, &QModelIndex::default());
    let loaded = || {
        list.data(&index, Role::Loaded.qt())
            .value::<bool>()
            .expect("`loaded` is a boolean")
    };
    assert!(!loaded(), "row 0 is a placeholder until answered");
    let started = Instant::now();
    while !loaded() {
        assert!(
            started.elapsed() < PATIENCE,
            "row 0 was not answered within {PATIENCE:?}"
        );
        thread::sleep(Duration::from_millis(1));
        application.process_posted();
    }
    assert!(views.requests_offered() >= 1, "row 0 was asked for");
    let first = Id::from_raw(1).expect("identifiers are numbered from one");
    let expected = match rows::message(first).envelope().subject() {
        Header::Present(subject) => subject.as_str().to_owned(),
        Header::Absent | Header::Unreadable => String::new(),
    };
    assert_eq!(
        list.data(&index, Role::Subject.qt())
            .value::<QString>()
            .map(|subject| subject.to_string()),
        Some(expected),
        "row 0 shows the subject of message 1"
    );
}

/// The source's thread, playing fast into channels nobody drains, waits on a full channel; when
/// the views go, the thread has ended and been joined before the drop returns.
fn the_thread_is_joined_when_the_views_go() {
    let application = TestApplication::start();
    let mut views = synthetic_views_new();
    views.pin_mut().start(1_000_i32, 50_i32);
    views.pin_mut().play(1_000_i32);
    let running = views.source_running().expect("the source has started");
    thread::sleep(FILL);
    assert!(
        running.upgrade().is_some(),
        "the thread runs while the views live"
    );
    drop(views);
    assert!(
        running.upgrade().is_none(),
        "the thread ended before the views were gone"
    );
    drop(application);
}

/// How long [`SlowDrop`] takes to drop: far longer than a thread that is not waited for takes to
/// see the stop and end.
const SLOW_DROP: Duration = Duration::from_millis(50);

/// Held by the source's thread, through a wake it calls; dropping it takes [`SLOW_DROP`] and then
/// marks it dropped. So the mark is set when the drop of the source returns only if that drop
/// waited for the thread to end.
struct SlowDrop {
    dropped: Arc<AtomicBool>,
    wakes: AtomicUsize,
}

impl SlowDrop {
    /// Counts a wake; nothing drains in the trial.
    fn wake(&self) {
        let _: usize = self.wakes.fetch_add(1, Ordering::Relaxed);
    }
}

impl Drop for SlowDrop {
    fn drop(&mut self) {
        thread::sleep(SLOW_DROP);
        self.dropped.store(true, Ordering::Release);
    }
}

/// The source playing as fast as it may into channels nobody drains, so that its thread waits on
/// a full channel: dropping the source stops the thread and returns only once it has ended, as
/// the slow drop of what the thread holds shows.
fn dropping_the_source_waits_for_its_thread() {
    let dropped = Arc::new(AtomicBool::new(false));
    let guard = SlowDrop {
        dropped: Arc::clone(&dropped),
        wakes: AtomicUsize::new(0),
    };
    let (list_out, list_in) = delivery(DELIVERY_BOUND);
    let (tree_out, tree_in) = delivery(DELIVERY_BOUND);
    let (record_out, record_in) = delivery(DELIVERY_BOUND);
    let (count_out, count_in) = delivery(DELIVERY_BOUND);
    let outlets = Outlets {
        list: Outlet::new(list_out, Box::new(move || guard.wake())),
        tree: Outlet::new(tree_out, Box::new(|| {})),
        record: Outlet::new(record_out, Box::new(|| {})),
        count: Outlet::new(count_out, Box::new(|| {})),
    };
    let (source, requests) = Source::start(1_000, 50, outlets);
    source.play(MOST_PER_SECOND);
    thread::sleep(FILL);
    assert!(
        source.running().upgrade().is_some(),
        "the thread runs while the source lives"
    );
    drop(source);
    assert!(
        dropped.load(Ordering::Acquire),
        "dropping the source returned before its thread ended"
    );
    drop((requests, list_in, tree_in, record_in, count_in));
}

/// The sender's display name of `message`, or empty text.
fn sender(message: &Message) -> String {
    match message.envelope().from() {
        Header::Present(from) => from
            .iter()
            .next()
            .and_then(|first| first.name())
            .map_or_else(String::new, |name| name.as_str().to_owned()),
        Header::Absent | Header::Unreadable => String::new(),
    }
}

/// The subject of `message`, or empty text.
fn subject(message: &Message) -> String {
    match message.envelope().subject() {
        Header::Present(text) => text.as_str().to_owned(),
        Header::Absent | Header::Unreadable => String::new(),
    }
}

/// How many mailboxes `id` sits under in the sample forest.
fn depth(id: Id<Mailbox>) -> usize {
    let mut levels = 0_usize;
    let mut at = id;
    while let Some(parent) = rows::parent(at) {
        assert!(parent < at, "a parent comes before its child");
        levels = levels.checked_add(1).expect("a short chain");
        at = parent;
    }
    levels
}

/// Every sample sender, subject and mailbox name builds through the domain's constructors and is
/// reached by some identifier; one subject is HTML with an image; the dates of a million rows
/// span most of two years; and the forest is at most five deep.
fn every_sample_text_builds() {
    let ids: Vec<Id<Message>> = (1..=1_000_u64)
        .map(|raw| Id::from_raw(raw).expect("identifiers are numbered from one"))
        .collect();
    let messages: Vec<Message> = ids.iter().map(|&id| rows::message(id)).collect();
    let senders: BTreeSet<String> = messages.iter().map(sender).collect();
    let subjects: BTreeSet<String> = messages.iter().map(subject).collect();
    let all_senders: BTreeSet<String> = rows::SENDERS.iter().map(|&s| s.to_owned()).collect();
    let all_subjects: BTreeSet<String> = rows::SUBJECTS.iter().map(|&s| s.to_owned()).collect();
    assert_eq!(senders, all_senders, "every sender is used");
    assert_eq!(subjects, all_subjects, "every subject is used");
    assert!(
        subjects
            .iter()
            .any(|text| text.contains("<img src=\"http://example.com/x.png\">")),
        "one subject is HTML with an image"
    );
    let mailbox_ids: Vec<Id<Mailbox>> = (1..=300_u64)
        .map(|raw| Id::from_raw(raw).expect("identifiers are numbered from one"))
        .collect();
    let names: BTreeSet<String> = mailbox_ids
        .iter()
        .map(|&id| {
            rows::mailbox(id, rows::parent(id))
                .name()
                .as_str()
                .to_owned()
        })
        .collect();
    let all_names: BTreeSet<String> = rows::MAILBOX_NAMES.iter().map(|&s| s.to_owned()).collect();
    assert_eq!(names, all_names, "every mailbox name is used");
    let deepest = mailbox_ids.iter().map(|&id| depth(id)).max();
    assert_eq!(deepest, Some(4), "the forest is five deep");
    let newest = rows::message(Id::from_raw(1).expect("one is not zero")).received_at();
    let oldest =
        rows::message(Id::from_raw(1_000_000).expect("a million is not zero")).received_at();
    let span = newest
        .timestamp()
        .as_second()
        .checked_sub(oldest.timestamp().as_second())
        .expect("a span of seconds fits");
    assert!(
        span > 600_i64 * 86_400_i64,
        "a million rows span most of two years, not {span} seconds"
    );
}

/// The first second of 2026-12-01 in UTC: every sample date falls before it.
const FIRST_FUTURE_SECOND: i64 = 1_796_083_200;

/// The newest sample date is before the first of December 2026, so that no row shows a date in
/// the future of the time the samples were written.
fn the_newest_date_is_in_the_past() {
    let newest = rows::message(Id::from_raw(1).expect("one is not zero")).received_at();
    assert!(
        newest.timestamp().as_second() < FIRST_FUTURE_SECOND,
        "the newest date is {}, not before 2026-12-01",
        newest.timestamp()
    );
}

/// The inboxes of [`quiet_outlets`].
struct Inboxes {
    list: Inbox<Arrival<Message, Message>>,
    tree: Inbox<EagerDiff<Mailbox, Mailbox>>,
    record: Inbox<RecordArrival<Message>>,
    count: Inbox<AggregateDiff>,
}

/// Four deliveries whose wakes do nothing, and their inboxes, for a source driven without Qt.
fn quiet_outlets() -> (Outlets, Inboxes) {
    let (list_out, list_in) = delivery(DELIVERY_BOUND);
    let (tree_out, tree_in) = delivery(DELIVERY_BOUND);
    let (record_out, record_in) = delivery(DELIVERY_BOUND);
    let (count_out, count_in) = delivery(DELIVERY_BOUND);
    let outlets = Outlets {
        list: Outlet::new(list_out, Box::new(|| {})),
        tree: Outlet::new(tree_out, Box::new(|| {})),
        record: Outlet::new(record_out, Box::new(|| {})),
        count: Outlet::new(count_out, Box::new(|| {})),
    };
    let inboxes = Inboxes {
        list: list_in,
        tree: tree_in,
        record: record_in,
        count: count_in,
    };
    (outlets, inboxes)
}

/// A source asked for more rows and mailboxes than it may hold starts with [`MOST_ROWS`] rows
/// and [`EAGER_MOST`] mailboxes.
fn rows_and_mailboxes_are_capped() {
    let (outlets, inboxes) = quiet_outlets();
    let (source, requests) = Source::start(u32::MAX, usize::MAX, outlets);
    let mut counted = None;
    let count_drained = inboxes
        .count
        .drain(DELIVERY_BOUND, |AggregateDiff::Reset(count)| {
            counted = Some(count.get());
        });
    assert_eq!(count_drained, Drained::Empty, "one count was waiting");
    assert_eq!(counted, Some(u64::from(MOST_ROWS)), "the rows are capped");
    let mut mailboxes = None;
    let tree_drained = inboxes.tree.drain(DELIVERY_BOUND, |eager| {
        if let ListDiff::Reset(reset) = &eager.diff {
            mailboxes = Some(reset.ids().len());
        }
    });
    assert_eq!(tree_drained, Drained::Empty, "one tree was waiting");
    assert_eq!(mailboxes, Some(EAGER_MOST), "the mailboxes are capped");
    let mut shown = false;
    let record_drained = inboxes.record.drain(DELIVERY_BOUND, |arrival| {
        shown = matches!(arrival, RecordArrival::Present(_));
    });
    assert_eq!(record_drained, Drained::Empty, "one record was waiting");
    assert!(shown, "the record shows the first message");
    drop((source, requests, inboxes));
}

/// How many diffs `inbox` holds now, all taken out of it.
fn diffs_in(inbox: &Inbox<Arrival<Message, Message>>) -> usize {
    let mut diffs = 0_usize;
    let mut count = |arrival| {
        if matches!(arrival, Arrival::Diff(_)) {
            diffs = diffs.saturating_add(1);
        }
    };
    while inbox.drain(DELIVERY_BOUND, &mut count) == Drained::More {}
    diffs
}

/// A source playing one change a second, told to play as fast as it may, plays the next change
/// at once rather than at the end of the second the old rate left to wait.
fn a_new_rate_applies_at_once() {
    let (outlets, inboxes) = quiet_outlets();
    let (source, requests) = Source::start(100, 1, outlets);
    source.play(1);
    thread::sleep(Duration::from_millis(100));
    let _: usize = diffs_in(&inboxes.list);
    source.play(MOST_PER_SECOND);
    thread::sleep(Duration::from_millis(200));
    let played = diffs_in(&inboxes.list);
    assert!(
        played >= 2,
        "the new rate played {played} changes in 200 ms, not at once"
    );
    drop((source, requests, inboxes));
}
