// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Times what a live list asks of the store, on the database `just fixture-db` wrote to the
//! directory `ZGANDA_FIXTURE_DB` names: beginning a snapshot, which is how long the views thread
//! holds the lock the writer also takes; placing one row among the others of a list by comparing
//! two rows in SQLite's own order; the question about a few candidates; and listing a whole
//! mailbox.
//!
//! The group `compare` needs no database: it times `compare` and `script` together, the diffs
//! built, on lists of `ZGANDA_COMPARE_LEN` identifiers (a million by default), one case a name.
//! With `ZGANDA_COMPARE_BUILD_ONLY` set to a case's name, a process builds that case's two lists,
//! writes its peak resident size and times nothing, to be set beside the timed process's.
//!
//! The figures of the hold are the median and the slowest sample of every call, which are written
//! to standard output, since a mean says nothing of a pause the writer waits through.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::hint::black_box;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, criterion_group, criterion_main};
use tempfile::TempDir;
use zganda_domain::entity::{Account, Mailbox, Message, MessageParts};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::number::Count;
use zganda_domain::view::{
    AggregateDefinition, Direction, EAGER_ROWS_MOST, KeywordCondition, ListView, MailboxFilter,
    MailboxSort, MessageFilter, MessageSort, MessageSortKey,
};
use zganda_store::bounds::VIEW_DIFFS_MOST;
use zganda_store::reader::Framed;
use zganda_store::views::compare::{Stale, compare};
use zganda_store::views::edit::script;
use zganda_store::views::source::{Frame as _, Source as _};
use zganda_store::{Batch, Operation, Reader, Snapshot, Store, Writer};

/// The store in `directory`.
fn open(directory: &Path) -> Store {
    let (store, _opened) = Store::open(directory).expect("the store opens");
    store
}

/// A reader of `store`.
fn reader(store: &Store) -> Reader {
    store
        .reader()
        .expect("a reader opens")
        .expect("no other reader is open")
}

/// A new temporary directory holding a copy of the closed store in `template`.
fn copy_of(template: &Path) -> TempDir {
    let directory = tempfile::tempdir().expect("a temporary directory can be made");
    for listed in fs::read_dir(template).expect("the template can be listed") {
        let entry = listed.expect("the template can be listed");
        let _: u64 = fs::copy(entry.path(), directory.path().join(entry.file_name()))
            .expect("the template's files can be copied");
    }
    directory
}

/// The variable that names the directory of the database the lists are read from.
const FIXTURE_DB: &str = "ZGANDA_FIXTURE_DB";

/// The commits of one round. Two rounds are made each way: with snapshots begun beside the
/// commits and with none.
const COMMITS: usize = 2_500;

/// Writes one line to standard output. A failed write leaves nothing more to report.
fn say(line: &str) {
    drop(writeln!(io::stdout(), "{line}"));
}

/// The median and the slowest of `samples`, in microseconds.
fn summary(samples: &mut [Duration]) -> String {
    samples.sort_unstable();
    let middle = samples.get(samples.len().div_euclid(2)).copied();
    let last = samples.last().copied();
    match (middle, last) {
        (Some(median), Some(slowest)) => format!(
            "{} samples, median {:.1} us, slowest {:.1} us",
            samples.len(),
            median.as_secs_f64() * 1e6,
            slowest.as_secs_f64() * 1e6
        ),
        _ => "no sample".to_owned(),
    }
}

/// The list of the messages of `mailbox`, with the keyword test `keyword`.
const fn list(
    mailbox: Id<Mailbox>,
    keyword: Option<KeywordCondition>,
    direction: Direction,
) -> ListView<Message> {
    ListView::new(
        MessageFilter::new(mailbox, keyword),
        MessageSort::new(MessageSortKey::ReceivedAt, direction),
    )
}

/// The mailbox of the one account that holds the most messages, with its number.
fn largest_mailbox(frame: &Framed<'_>, account: Id<Account>) -> (Id<Mailbox>, Count) {
    let view = ListView::new(
        MailboxFilter::new(account),
        MailboxSort::ServerOrderThenName,
    );
    let mailboxes = frame
        .mailboxes(&view, EAGER_ROWS_MOST)
        .expect("the mailboxes can be read");
    let mut found: Option<(Id<Mailbox>, Count)> = None;
    for mailbox in mailboxes {
        let counted = frame
            .count(&AggregateDefinition::MessageCount(MessageFilter::new(
                mailbox, None,
            )))
            .expect("the count can be read");
        if found.is_none_or(|(_, most_so_far)| counted.get() > most_so_far.get()) {
            found = Some((mailbox, counted));
        }
    }
    found.expect("the database has a mailbox")
}

/// Times beginning a snapshot on `reader`, `iterations` times: the transaction and the read of
/// the commit's number. Ending it is outside the timed part, as it is outside the lock. Each time
/// goes into `samples`.
fn time_begins(reader: &mut Reader, iterations: u64, samples: &RefCell<Vec<Duration>>) -> Duration {
    let mut spent = Duration::ZERO;
    for _ in 0..iterations {
        let started = Instant::now();
        let snapshot = reader.snapshot().expect("a snapshot begins");
        let took = started.elapsed();
        drop(black_box(snapshot));
        spent = spent.saturating_add(took);
        samples.borrow_mut().push(took);
    }
    spent
}

/// Times beginning a snapshot with the file just opened and with the store warm.
fn begin_quiet(c: &mut Criterion, directory: &Path) {
    let mut group = c.benchmark_group("place");
    let samples = RefCell::new(Vec::new());
    let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function("begin_just_opened", |b| {
        b.iter_custom(|iterations| {
            let mut spent = Duration::ZERO;
            for _ in 0..iterations {
                let store = open(directory);
                let mut fresh = reader(&store);
                spent = spent.saturating_add(time_begins(&mut fresh, 1, &samples));
                drop(fresh);
                store.close().expect("the store closes");
            }
            spent
        });
    });
    say(&format!(
        "begin, the file just opened: {}",
        summary(&mut samples.borrow_mut())
    ));
    let store = open(directory);
    let mut warm = reader(&store);
    let warm_samples = RefCell::new(Vec::new());
    let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function("begin_warm", |b| {
        b.iter_custom(|iterations| time_begins(&mut warm, iterations, &warm_samples));
    });
    say(&format!(
        "begin, warm: {}",
        summary(&mut warm_samples.borrow_mut())
    ));
    group.finish();
    drop(warm);
    store.close().expect("the store closes");
}

/// The first message of the database with its flagged keyword given and taken away.
fn message_versions(snapshot: &Snapshot<'_>) -> (Message, Message) {
    let id = snapshot
        .ids::<Message>(None, 1)
        .expect("the identifiers can be read")
        .first()
        .copied()
        .expect("the database has a message");
    let message = snapshot
        .get(id)
        .expect("the message can be read")
        .expect("the message exists");
    let flagged = Keyword::typed("$flagged").expect("a known keyword");
    let toggled = |keep: bool| {
        let mut keywords = message.keywords().clone();
        if keep {
            let _: bool = keywords.insert(flagged.clone());
        } else {
            let _: bool = keywords.remove(&flagged);
        }
        Message::new(MessageParts {
            id: message.id(),
            account: message.account(),
            thread: message.thread(),
            mailboxes: message.mailboxes().clone(),
            keywords,
            size: message.size(),
            received_at: message.received_at(),
            attachments: message.attachments(),
            preview: message.preview().clone(),
            envelope: message.envelope().clone(),
        })
        .expect("the stored message with one keyword changed is a message")
    };
    (toggled(true), toggled(false))
}

/// Commits the two versions in turn through `writer` until `stop` is set or `most` commits are
/// made, and returns the time each commit took.
fn commit_until(
    writer: &Writer,
    versions: &(Message, Message),
    stop: &AtomicBool,
    most: usize,
) -> Vec<Duration> {
    let mut times = Vec::new();
    let mut turn = false;
    while !stop.load(Ordering::Acquire) && times.len() < most {
        turn = !turn;
        let version = if turn { &versions.0 } else { &versions.1 };
        let batch = Batch::new(
            vec![Operation::PutMessage(Box::new(version.clone()))],
            Vec::new(),
        )
        .expect("one operation is a batch");
        let started = Instant::now();
        let committed = writer.commit(batch);
        times.push(started.elapsed());
        drop(black_box(committed.expect("the batch commits")));
    }
    times
}

/// Times beginning a snapshot while another thread commits one-message batches, as fast as the
/// writer takes them, and the same commits made with no snapshot begun. The commits go to a copy
/// of the database. The log is copied into the file by SQLite when it reaches its own limit,
/// which many such commits pass.
fn begin_with_commits(directory: &Path) {
    let copy = copy_of(directory);
    let store = open(copy.path());
    let mut reading = reader(&store);
    let versions = {
        let snapshot = reading.snapshot().expect("a snapshot begins");
        message_versions(&snapshot)
    };
    let writer = store.writer();
    // The two ways alternate, alone first and last, so that neither has the fresh file or the
    // grown log to itself.
    let mut alone = Vec::new();
    let mut together = Vec::new();
    let mut begins = Vec::new();
    for with_snapshots in [false, true, true, false] {
        if with_snapshots {
            let done = AtomicBool::new(false);
            let (more_begins, more_commits) = thread::scope(|scope| {
                let committing = scope.spawn(|| {
                    let times = commit_until(&writer, &versions, &AtomicBool::new(false), COMMITS);
                    done.store(true, Ordering::Release);
                    times
                });
                // Snapshots are begun without a pause for as long as the commits last.
                let samples = RefCell::new(Vec::new());
                while !done.load(Ordering::Acquire) {
                    let _: Duration = time_begins(&mut reading, 1, &samples);
                }
                let commits = committing.join().expect("the committing thread ends");
                (samples.into_inner(), commits)
            });
            begins.extend(more_begins);
            together.extend(more_commits);
        } else {
            alone.extend(commit_until(
                &writer,
                &versions,
                &AtomicBool::new(false),
                COMMITS,
            ));
        }
    }
    say(&format!(
        "begin, warm, while commits are made: {}",
        summary(&mut begins)
    ));
    say(&format!(
        "commits made with snapshots begun: {}",
        summary(&mut together)
    ));
    say(&format!(
        "the same commits with none begun: {}",
        summary(&mut alone)
    ));
    drop(reading);
    store.close().expect("the store closes");
}

/// What the placing and the listing are timed on.
struct Mailboxes {
    mailbox: Id<Mailbox>,
    /// The identifiers of the mailbox's messages, oldest first.
    ids: Vec<Id<Message>>,
}

/// Times a pair of messages compared, twenty compared in a row, and a few candidates asked.
fn time_placing(c: &mut Criterion, snapshot: &Framed<'_>, held: &Mailboxes) {
    let mut group = c.benchmark_group("place");
    let up = list(held.mailbox, None, Direction::Ascending);
    let middle = held.ids.len().div_euclid(2);
    let at = |index: usize| {
        held.ids
            .get(index)
            .copied()
            .expect("the list is long enough")
    };
    let (a, b) = (at(middle), at(middle.saturating_add(1)));
    let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function("precedes_one", |bench| {
        bench.iter(|| {
            let answer = snapshot
                .precedes(&up, black_box(a), black_box(b))
                .expect("the comparison runs");
            assert_eq!(answer, Some(true), "the pair is in order");
        });
    });
    // Twenty pairs spread over the mailbox, as one search among a million asks.
    let step = held.ids.len().div_euclid(21);
    let pairs: Vec<(Id<Message>, Id<Message>)> = (1_usize..=20)
        .map(|n| {
            let first = n.saturating_mul(step);
            (at(first), at(first.saturating_add(1)))
        })
        .collect();
    let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function("precedes_twenty", |bench| {
        bench.iter(|| {
            for &(first, second) in &pairs {
                let answer = snapshot
                    .precedes(&up, black_box(first), black_box(second))
                    .expect("the comparison runs");
                assert_eq!(answer, Some(true), "the pair is in order");
            }
        });
    });
    for count in [1_usize, 64, 256] {
        let spread = held.ids.len().div_euclid(count.saturating_add(1)).max(1);
        let candidates: Vec<Id<Message>> =
            (1..=count).map(|n| at(n.saturating_mul(spread))).collect();
        let _: &mut BenchmarkGroup<'_, WallTime> =
            group.bench_function(format!("matching_{count}"), |bench| {
                bench.iter(|| {
                    let found = snapshot
                        .matching(&up, black_box(&candidates))
                        .expect("the question runs");
                    assert_eq!(found.len(), count, "every candidate is in the list");
                });
            });
    }
    // The same question with a keyword test: a probe for each candidate, whatever the test passes.
    let spread = held.ids.len().div_euclid(257).max(1);
    let candidates: Vec<Id<Message>> = (1_usize..=256)
        .map(|n| at(n.saturating_mul(spread)))
        .collect();
    for (name, keyword) in [
        (
            "matching_256_having_seen",
            KeywordCondition::Has(Keyword::typed("$seen").expect("a known keyword")),
        ),
        (
            "matching_256_having_draft",
            KeywordCondition::Has(Keyword::typed("$draft").expect("a known keyword")),
        ),
        (
            "matching_256_lacking_seen",
            KeywordCondition::Lacks(Keyword::typed("$seen").expect("a known keyword")),
        ),
    ] {
        let view = list(held.mailbox, Some(keyword), Direction::Ascending);
        let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function(name, |bench| {
            bench.iter(|| {
                let found = snapshot
                    .matching(&view, black_box(&candidates))
                    .expect("the question runs");
                black_box(found.len())
            });
        });
    }
    group.finish();
}

/// Times listing the whole mailbox, both ways, with and without a keyword test.
fn time_listing(c: &mut Criterion, snapshot: &Framed<'_>, held: &Mailboxes) {
    let mut group = c.benchmark_group("place");
    let _: &mut BenchmarkGroup<'_, WallTime> = group.sample_size(10);
    let seen = || Keyword::typed("$seen").expect("a known keyword");
    let most = held.ids.len().saturating_add(1);
    for (name, direction, keyword) in [
        ("list_plain_ascending", Direction::Ascending, None),
        ("list_plain_descending", Direction::Descending, None),
        (
            "list_lacking_seen_ascending",
            Direction::Ascending,
            Some(KeywordCondition::Lacks(seen())),
        ),
        (
            "list_lacking_seen_descending",
            Direction::Descending,
            Some(KeywordCondition::Lacks(seen())),
        ),
    ] {
        let view = list(held.mailbox, keyword, direction);
        let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function(name, |bench| {
            bench.iter(|| {
                let listed = snapshot
                    .messages(black_box(&view), most)
                    .expect("the list is read");
                black_box(listed.len())
            });
        });
    }
    group.finish();
}

/// The variable that sets the length of the lists the comparison is timed on.
const COMPARE_LEN: &str = "ZGANDA_COMPARE_LEN";

/// The variable that names one case whose two lists are only built, after which the peak
/// resident size is written. Nothing is timed.
const COMPARE_BUILD_ONLY: &str = "ZGANDA_COMPARE_BUILD_ONLY";

/// The length of the lists when `COMPARE_LEN` does not set it.
const COMPARE_DEFAULT_LEN: usize = 1_000_000;

/// The cases of the comparison group, in the order they run.
const COMPARE_CASES: [&str; 11] = [
    "equal",
    "one_inserted",
    "doubled",
    "scattered_insertions_1000",
    "reversal",
    "rotation_by_one",
    "block_of_1000_moved",
    "scattered_moves_255",
    "scattered_moves_256",
    "scattered_moves_257",
    "empty_to_full",
];

fn message(number: usize) -> Id<Message> {
    Id::from_raw(u64::try_from(number).expect("a number fits u64"))
        .expect("a list is numbered from one")
}

/// The identifiers numbered `1` to `len`.
fn numbered(len: usize) -> Vec<Id<Message>> {
    (1..=len).map(message).collect()
}

/// The old and the new list of a case.
type Lists = (Vec<Id<Message>>, Vec<Id<Message>>);

/// `len` identifiers with `moves` rows each carried a third of the way to the next, far from one
/// another, so that each is a run of its own whichever rows a comparison keeps.
fn with_scattered_moves(len: usize, moves: usize) -> Lists {
    let old = numbered(len);
    let mut new = old.clone();
    let spacing = len.div_euclid(258);
    let shift = spacing.div_euclid(3);
    for step in 0..moves {
        let at = step
            .saturating_mul(spacing)
            .saturating_add(shift.saturating_mul(2));
        let row = new.remove(at);
        new.insert(at.saturating_sub(shift), row);
    }
    (old, new)
}

/// The two lists of `case` at `len` rows, or `None` for a name that is no case.
fn compare_lists(case: &str, len: usize) -> Option<Lists> {
    let old = numbered(len);
    let middle = len.div_euclid(2);
    let lists = match case {
        "equal" => (old.clone(), old),
        "one_inserted" => {
            let mut new = old.clone();
            new.insert(middle, message(len.saturating_add(1)));
            (old, new)
        }
        "doubled" => {
            let half = numbered(middle);
            let new = half
                .iter()
                .enumerate()
                .flat_map(|(at, id)| [*id, message(len.saturating_add(at).saturating_add(1))])
                .collect();
            (half, new)
        }
        "scattered_insertions_1000" => {
            let mut new = Vec::with_capacity(len.saturating_add(1000));
            let gap = len.div_euclid(1000).max(1);
            for (at, id) in old.iter().enumerate() {
                new.push(*id);
                if at.rem_euclid(gap) == 0 && at.div_euclid(gap) < 1000 {
                    new.push(message(len.saturating_add(at).saturating_add(1)));
                }
            }
            (old, new)
        }
        "reversal" => {
            let new = old.iter().rev().copied().collect();
            (old, new)
        }
        "rotation_by_one" => {
            let mut new = old.clone();
            new.rotate_left(1);
            (old, new)
        }
        "block_of_1000_moved" => {
            let mut new = old.clone();
            let block = 1000.min(len.div_euclid(4));
            if let Some(head) = new.get_mut(..middle.saturating_add(block)) {
                head.rotate_right(block);
            }
            (old, new)
        }
        "scattered_moves_255" => with_scattered_moves(len, 255),
        "scattered_moves_256" => with_scattered_moves(len, 256),
        "scattered_moves_257" => with_scattered_moves(len, 257),
        "empty_to_full" => (Vec::new(), old),
        _ => return None,
    };
    Some(lists)
}

/// The peak resident size of this process in kilobytes, where `/proc` gives it.
fn peak_resident_kb() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

/// Times `compare` and `script` together, the diffs built, on lists of a million identifiers.
fn compare_group(c: &mut Criterion) {
    let len = env::var(COMPARE_LEN)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(COMPARE_DEFAULT_LEN);
    if let Ok(case) = env::var(COMPARE_BUILD_ONLY) {
        let lists = compare_lists(&case, len).expect("the case is one of the group's");
        say(&format!(
            "{case}: {} and {} identifiers built, peak resident size {:?} kB",
            lists.0.len(),
            lists.1.len(),
            peak_resident_kb()
        ));
        drop(black_box(lists));
        return;
    }
    let mut group = c.benchmark_group("compare");
    let _: &mut BenchmarkGroup<'_, WallTime> = group
        .sample_size(10)
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(3));
    for case in COMPARE_CASES {
        let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function(case, |bench| {
            let (old, new) = compare_lists(case, len).expect("the case is one of the group's");
            let nobody = BTreeSet::new();
            let mut last = 0_usize;
            bench.iter(|| {
                let edit = compare(&old, &new, Stale::Named(&nobody));
                last = last.wrapping_add(black_box(match script(edit, &new, VIEW_DIFFS_MOST) {
                    zganda_store::views::edit::Script::Diffs(diffs) => diffs.len(),
                    zganda_store::views::edit::Script::Reset(reset) => reset.ids().len(),
                }));
            });
            let _: usize = black_box(last);
            say(&format!(
                "{case}: peak resident size {:?} kB",
                peak_resident_kb()
            ));
        });
    }
    group.finish();
}

// The database is the caller's and may hold a million messages, which takes a while to write, so
// it is not made here. Without it nothing is timed, with a line that says so.
fn place(c: &mut Criterion) {
    let Some(directory) = env::var_os(FIXTURE_DB).map(PathBuf::from) else {
        say(&format!(
            "nothing is timed: {FIXTURE_DB} names no database (just fixture-db)"
        ));
        return;
    };
    assert!(
        directory.try_exists().unwrap_or(false),
        "{FIXTURE_DB} names no directory; cargo runs a benchmark in its package's directory, so a \
         relative path is read from there"
    );
    begin_quiet(c, &directory);
    begin_with_commits(&directory);
    let store = open(&directory);
    let mut reading = reader(&store);
    let account = {
        let snapshot = reading.snapshot().expect("a snapshot begins");
        snapshot
            .ids::<Account>(None, 1)
            .expect("the accounts can be read")
            .first()
            .copied()
            .expect("the database has an account")
    };
    let snapshot = reading.begin().expect("a snapshot begins");
    let (mailbox, count) = largest_mailbox(&snapshot, account);
    say(&format!(
        "the largest mailbox holds {} messages",
        count.get()
    ));
    let ids = snapshot
        .messages(
            &list(mailbox, None, Direction::Ascending),
            usize::try_from(count.get()).expect("a count fits usize"),
        )
        .expect("the list is read");
    let held = Mailboxes { mailbox, ids };
    time_placing(c, &snapshot, &held);
    time_listing(c, &snapshot, &held);
    drop(snapshot);
    drop(reading);
    store.close().expect("the store closes");
}

criterion_group!(benches, compare_group, place);
criterion_main!(benches);
