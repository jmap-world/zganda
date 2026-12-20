// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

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
//! The groups `open`, `absorb`, `overflow`, `batch`, `count`, `record` and `mailboxes` time the
//! scenarios of `zganda_testkit::view_scenarios` over copies of two databases `just fixture-db`
//! wrote: `ZGANDA_FIXTURE_DB`, a million messages in one mailbox, and `ZGANDA_FIXTURE_DB_MIXED`,
//! the same messages in the mailboxes the generator chose, which the scenario of a batch arriving
//! in another mailbox needs. The copies are made beside the databases, on the same file system,
//! so that the times are those of the file system the databases are on. A group is skipped, with a
//! line, when its database is not named. Criterion is handed each scenario's time to the last
//! item; every call of a scenario, the warm-up's too, is also appended as a line of JSON to the
//! file `ZGANDA_VIEWS_SAMPLES` names, with the time to the call's return, so that the record has
//! the median and the slowest call of each. With `ZGANDA_VIEWS_ONCE` set to the name of a
//! scenario the process runs that one scenario once, writes its peak resident size to the same
//! file and times nothing else; the database it is given must be tagged already (below), or it
//! refuses. With `ZGANDA_VIEWS_TAG` set the process only gives the rare keyword to every
//! thousandth message of `ZGANDA_FIXTURE_DB` itself, in place and once, which is a process of its
//! own so that its memory is not in the peak of any other.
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
use zganda_domain::entity::{Account, Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::view::{
    Direction, KeywordCondition, ListView, MessageFilter, MessageSort, MessageSortKey,
};
use zganda_store::bounds::VIEW_DIFFS_MOST;
use zganda_store::reader::Framed;
use zganda_store::views::compare::{Stale, compare};
use zganda_store::views::edit::script;
use zganda_store::views::source::{Frame as _, Source as _};
use zganda_store::{Batch, Operation, Reader, Snapshot, Store, Writer};
use zganda_testkit::message_copy::changed;
use zganda_testkit::view_scenarios::{
    Listing, Record, Shape, Spread, Test, Timed, Warmth, Which, absorb_arrival, absorb_destroy,
    absorb_flag as absorb_flag_listing, absorb_flag_filtered, absorb_flag_first_write,
    absorb_with_lists, count_open, counts_absorb, elsewhere_batch, is_tagged, largest_mailbox,
    mailboxes_open, mailboxes_rename, open as open_list, overflow_batch, overflow_batch_alone,
    overflow_behind, overflow_behind_alone, overflow_block, overflow_block_alone, place_batch,
    record_absorb, record_open, rows_while_opening, tag_rare, writer_beside_snapshots,
};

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
///
/// The copy is made beside the template, on its file system: the system's temporary directory
/// may be memory, which would make every flush and read faster than the database's own.
fn copy_of(template: &Path) -> TempDir {
    let directory = tempfile::Builder::new()
        .prefix("views-copy-")
        .tempdir_in(template.parent().unwrap_or(template))
        .expect("a temporary directory can be made beside the template");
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
fn summary(name: &str, samples: &mut [Duration]) -> String {
    samples.sort_unstable();
    let middle = samples.get(samples.len().div_euclid(2)).copied();
    let last = samples.last().copied();
    match (middle, last) {
        (Some(median), Some(slowest)) => {
            // Millions of calls are made, so the median and the slowest are written, not each.
            record_spread(
                name,
                Spread {
                    samples: samples.len(),
                    median,
                    slowest,
                },
            );
            format!(
                "{} samples, median {:.1} us, slowest {:.1} us",
                samples.len(),
                median.as_secs_f64() * 1e6_f64,
                slowest.as_secs_f64() * 1e6_f64
            )
        }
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
        summary("place/begin_just_opened", &mut samples.borrow_mut())
    ));
    let store = open(directory);
    let mut warm = reader(&store);
    let warm_samples = RefCell::new(Vec::new());
    let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function("begin_warm", |b| {
        b.iter_custom(|iterations| time_begins(&mut warm, iterations, &warm_samples));
    });
    say(&format!(
        "begin, warm: {}",
        summary("place/begin_warm", &mut warm_samples.borrow_mut())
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
        changed(&message, |parts| {
            if keep {
                let _: bool = parts.keywords.insert(flagged.clone());
            } else {
                let _: bool = parts.keywords.remove(&flagged);
            }
        })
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
        summary("place/begin_while_committing", &mut begins)
    ));
    say(&format!(
        "commits made with snapshots begun: {}",
        summary("place/commit_with_begins", &mut together)
    ));
    say(&format!(
        "the same commits with none begun: {}",
        summary("place/commit_alone", &mut alone)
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
///
/// A name that ends in `_as_diffs` or `_as_reset` is the case before it, sent with no bound on the
/// diffs, or with none allowed, so that the time to send the same change both ways is seen.
const COMPARE_CASES: [&str; 15] = [
    "equal",
    "one_inserted",
    "doubled",
    "scattered_insertions_1000",
    "scattered_insertions_4096_as_diffs",
    "scattered_insertions_4096_as_reset",
    "reversal",
    "rotation_by_one",
    "block_of_1000_moved",
    "block_of_1000_moved_as_diffs",
    "block_of_1000_moved_as_reset",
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

/// `old` with `count` new identifiers inserted, far from one another.
fn with_scattered_insertions(old: Vec<Id<Message>>, count: usize) -> Lists {
    let len = old.len();
    let mut new = Vec::with_capacity(len.saturating_add(count));
    let gap = len.div_euclid(count).max(1);
    for (at, id) in old.iter().enumerate() {
        new.push(*id);
        if at.rem_euclid(gap) == 0 && at.div_euclid(gap) < count {
            new.push(message(len.saturating_add(at).saturating_add(1)));
        }
    }
    (old, new)
}

/// The case a name in `COMPARE_CASES` builds its lists from, and the most diffs it is sent as.
fn case_bound(case: &str) -> (&str, usize) {
    case.strip_suffix("_as_diffs")
        .map(|base| (base, usize::MAX))
        .or_else(|| case.strip_suffix("_as_reset").map(|base| (base, 0)))
        .unwrap_or((case, VIEW_DIFFS_MOST))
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
        "scattered_insertions_1000" => with_scattered_insertions(old, 1000),
        "scattered_insertions_4096" => with_scattered_insertions(old, 4096),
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

/// The peak resident size as text, `unknown` where the system gives none.
fn peak_text() -> String {
    peak_resident_kb().map_or_else(|| "unknown".to_owned(), |kilobytes| kilobytes.to_string())
}

/// Times `compare` and `script` together, the diffs built, on lists of a million identifiers.
fn compare_group(c: &mut Criterion) {
    if !selected("compare") {
        return;
    }
    let len = env::var(COMPARE_LEN)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(COMPARE_DEFAULT_LEN);
    if let Ok(case) = env::var(COMPARE_BUILD_ONLY) {
        let lists =
            compare_lists(case_bound(&case).0, len).expect("the case is one of the group's");
        say(&format!(
            "{case}: {} and {} identifiers built, peak resident size {} kB",
            lists.0.len(),
            lists.1.len(),
            peak_text()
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
            let (lists, diffs_most) = case_bound(case);
            let (old, new) = compare_lists(lists, len).expect("the case is one of the group's");
            let nobody = BTreeSet::new();
            let mut last = 0_usize;
            let mut samples = Vec::new();
            bench.iter(|| {
                let started = Instant::now();
                let edit = compare(&old, &new, Stale::Named(&nobody));
                last = last.wrapping_add(black_box(match script(edit, &new, diffs_most) {
                    zganda_store::views::edit::Script::Diffs(diffs) => diffs.len(),
                    zganda_store::views::edit::Script::Reset(reset) => reset.ids().len(),
                }));
                samples.push(started.elapsed());
            });
            let _: usize = black_box(last);
            // The time to build the diffs or the reset: the offers to a sink are not in it.
            say(&format!(
                "{case}: {}",
                summary(&format!("compare/{case}"), &mut samples)
            ));
            say(&format!("{case}: peak resident size {} kB", peak_text()));
        });
    }
    group.finish();
}

// The database is the caller's and may hold a million messages, which takes a while to write, so
// it is not made here. Without it nothing is timed, with a line that says so.
fn place(c: &mut Criterion) {
    let begins = selected("place/begin");
    let placing = ["place/precedes", "place/matching", "place/list"]
        .into_iter()
        .any(selected);
    if !begins && !placing {
        return;
    }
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
    if begins {
        begin_quiet(c, &directory);
        begin_with_commits(&directory);
    }
    if !placing {
        return;
    }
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

/// The variable that names the file every call of a scenario is appended to.
const SAMPLES: &str = "ZGANDA_VIEWS_SAMPLES";

/// The variable that names the database of the fixture as generated, in several mailboxes.
const FIXTURE_DB_MIXED: &str = "ZGANDA_FIXTURE_DB_MIXED";

/// The variable that names one scenario to run once, alone, for its peak resident size.
const ONCE: &str = "ZGANDA_VIEWS_ONCE";

/// The variable that makes a run only tag the fixture, in place.
const TAG: &str = "ZGANDA_VIEWS_TAG";

/// Whether the group or benchmark that starts with `prefix` is asked for: no filter is given, or
/// one names it or something inside it. Nothing is asked for in a run that only measures one
/// scenario's peak or only tags the fixture.
fn selected(prefix: &str) -> bool {
    if env::var_os(ONCE).is_some() || env::var_os(TAG).is_some() {
        return false;
    }
    // Criterion takes one filter and reads it as a regular expression, so several groups are
    // asked for as `^(open|absorb)`: the alternatives are split out here.
    let filters: Vec<String> = env::args()
        .skip(1)
        .filter(|argument| !argument.starts_with('-'))
        .flat_map(|argument| {
            argument
                .trim_start_matches('^')
                .replace(['(', ')'], "")
                .split('|')
                .map(str::to_owned)
                .collect::<Vec<String>>()
        })
        .collect();
    filters.is_empty()
        || filters
            .iter()
            .any(|filter| prefix.starts_with(filter.as_str()) || filter.starts_with(prefix))
}

/// Appends `line` and a newline to the file `SAMPLES` names, if it names one.
fn append(line: &str) {
    let Some(file) = env::var_os(SAMPLES) else {
        return;
    };
    let mut out = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .expect("the samples file can be opened");
    out.write_all(format!("{line}\n").as_bytes())
        .expect("the samples file can be written");
}

/// Appends a call of the scenario `name` that took `to_last` to its last item and `to_return` to
/// its return, and with `shown` the items a view was sent and the identifiers a reset carried.
fn record(name: &str, to_last: Duration, to_return: Duration, shown: Option<(usize, usize)>) {
    let (offers, listed) = shown.unwrap_or_default();
    append(&format!(
        "{{\"scenario\":\"{name}\",\"to_last\":{},\"to_return\":{},\"offers\":{offers},\"listed\":{listed}}}",
        to_last.as_secs_f64(),
        to_return.as_secs_f64()
    ));
}

/// Appends the build the times were taken with: its profile, which they depend on, and SQLite's
/// version.
fn record_build() {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    append(&format!(
        "{{\"build\":{{\"profile\":\"{profile}\",\"sqlite\":\"{}\"}}}}",
        zganda_store::sqlite_version()
    ));
}

/// Appends a line for the median and the slowest of a run of many calls, which are too many to
/// write one by one: the commits of `writer_beside_snapshots`, or the snapshots begun.
fn record_spread(name: &str, spread: Spread) {
    append(&format!(
        "{{\"scenario\":\"{name}\",\"median\":{},\"slowest\":{},\"samples\":{}}}",
        spread.median.as_secs_f64(),
        spread.slowest.as_secs_f64(),
        spread.samples
    ));
}

/// Times `run` as the benchmark `name` of `group`, which Criterion is given the time to the last
/// item of; every call is also recorded.
fn scenario(
    group: &mut BenchmarkGroup<'_, WallTime>,
    prefix: &str,
    name: &str,
    mut run: impl FnMut() -> Timed,
) {
    let full = format!("{prefix}/{name}");
    let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function(name, |bench| {
        bench.iter_custom(|iterations| {
            let mut spent = Duration::ZERO;
            for _ in 0..iterations {
                let timed = run();
                record(
                    &full,
                    timed.to_last,
                    timed.to_return,
                    Some((timed.offers, timed.listed)),
                );
                spent = spent.saturating_add(timed.to_last);
            }
            spent
        });
    });
}

/// The way a group of scenarios is timed: few samples, each of which a whole scenario, which
/// opens a store and reads the million rows before it times anything.
fn slow<'a>(c: &'a mut Criterion, name: &str) -> BenchmarkGroup<'a, WallTime> {
    let mut group = c.benchmark_group(name);
    let _: &mut BenchmarkGroup<'_, WallTime> = group
        .sample_size(10)
        .warm_up_time(Duration::from_millis(1))
        .measurement_time(Duration::from_secs(1));
    group
}

/// The directory a variable names, as a directory that exists, or none with a line saying so.
fn database(variable: &str, wanted_by: &str) -> Option<PathBuf> {
    let Some(directory) = env::var_os(variable).map(PathBuf::from) else {
        say(&format!(
            "{wanted_by}: nothing is timed, {variable} names no database (just fixture-db)"
        ));
        return None;
    };
    assert!(
        directory.try_exists().unwrap_or(false),
        "{variable} names no directory; cargo runs a benchmark in its package's directory, so a \
         relative path is read from there"
    );
    Some(directory)
}

/// The lists `open` is timed on, by name.
const OPENED: [(&str, Shape); 6] = [
    ("plain_ascending", Shape::PLAIN),
    (
        "plain_descending",
        Shape {
            test: Test::Plain,
            direction: Direction::Descending,
        },
    ),
    (
        "has_common_ascending",
        Shape {
            test: Test::Has(Which::Common),
            direction: Direction::Ascending,
        },
    ),
    (
        "lacks_common_ascending",
        Shape {
            test: Test::Lacks(Which::Common),
            direction: Direction::Ascending,
        },
    ),
    ("has_rare_ascending", Shape::SPARSE),
    (
        "lacks_rare_ascending",
        Shape {
            test: Test::Lacks(Which::Rare),
            direction: Direction::Ascending,
        },
    ),
];

/// Both lists a change is absorbed by, by name.
const LISTINGS: [(&str, Listing); 2] = [("plain", Listing::Plain), ("sparse", Listing::Sparse)];

/// The sizes of the batches `batch` times, as the changed messages of one commit.
const BATCHES: [usize; 5] = [16, 64, 256, 1_024, 4_096];

fn open_group(c: &mut Criterion, work: &Path) {
    if !selected("open") {
        return;
    }
    let mut group = slow(c, "open");
    for (name, shape) in OPENED {
        for (warmth, label) in [(Warmth::Cold, "cold"), (Warmth::Warm, "warm")] {
            scenario(&mut group, "open", &format!("{name}/{label}"), || {
                open_list(work, shape, warmth)
            });
        }
    }
    scenario(&mut group, "open", "rows_while_opening_64", || {
        rows_while_opening(work, 64)
    });
    group.finish();
}

fn absorb_group(c: &mut Criterion, work: &Path) {
    if !selected("absorb") {
        return;
    }
    let mut group = slow(c, "absorb");
    for (name, listing) in LISTINGS {
        scenario(&mut group, "absorb", &format!("flag/{name}"), || {
            absorb_flag_listing(work, listing)
        });
        scenario(
            &mut group,
            "absorb",
            &format!("flag_filtered/{name}"),
            || absorb_flag_filtered(work, listing),
        );
        scenario(&mut group, "absorb", &format!("arrival/{name}"), || {
            absorb_arrival(work, listing)
        });
        scenario(&mut group, "absorb", &format!("destroy/{name}"), || {
            absorb_destroy(work, listing)
        });
    }
    // Not judged by the limit: the cost of the first write after the store is opened, which the
    // other scenarios leave out of their times.
    scenario(&mut group, "absorb", "flag_first_write", || {
        absorb_flag_first_write(work)
    });
    scenario(&mut group, "absorb", "flag_with_4_lists", || {
        absorb_with_lists(work, 4)
    });
    group.finish();
}

fn overflow_group(c: &mut Criterion, work: &Path, elsewhere: Option<&Path>) {
    if !selected("overflow") {
        return;
    }
    let mut group = slow(c, "overflow");
    scenario(&mut group, "overflow", "batch_4096", || {
        overflow_batch(work, 4_096)
    });
    scenario(&mut group, "overflow", "behind_100000", || {
        overflow_behind(work, 100_000)
    });
    scenario(&mut group, "overflow", "block_1000", || {
        overflow_block(work, 1_000)
    });
    if let Some(mixed) = elsewhere {
        scenario(&mut group, "overflow", "elsewhere_batch_4096", || {
            elsewhere_batch(mixed, 4_096)
        });
    }
    group.finish();
}

/// The batches of 16 to 4,096 changed messages, each with the bound on rows placed one by one
/// below the batch, so that it is run again and compared, and above it, so that its rows are
/// placed.
fn batch_group(c: &mut Criterion, work: &Path) {
    if !selected("batch") {
        return;
    }
    let mut group = slow(c, "batch");
    for (name, listing) in LISTINGS {
        for changed in BATCHES {
            for (label, bound) in [
                ("placed_below", changed.div_euclid(2).max(1)),
                ("placed_above", changed.saturating_mul(2)),
            ] {
                scenario(
                    &mut group,
                    "batch",
                    &format!("{name}/{changed}/{label}"),
                    || place_batch(work, listing, changed, bound),
                );
            }
        }
    }
    group.finish();
}

fn count_group(c: &mut Criterion, work: &Path) {
    if !selected("count") {
        return;
    }
    let mut group = slow(c, "count");
    scenario(&mut group, "count", "open", || count_open(work));
    scenario(&mut group, "count", "absorb_100", || {
        counts_absorb(work, 100)
    });
    group.finish();
}

fn record_group(c: &mut Criterion, work: &Path) {
    if !selected("record") {
        return;
    }
    let mut group = slow(c, "record");
    for (name, record) in [("message", Record::Message), ("mailbox", Record::Mailbox)] {
        scenario(&mut group, "record", &format!("open/{name}"), || {
            record_open(work, record)
        });
        scenario(&mut group, "record", &format!("absorb/{name}"), || {
            record_absorb(work, record)
        });
    }
    group.finish();
}

fn mailboxes_group(c: &mut Criterion, work: &Path) {
    if !selected("mailboxes") {
        return;
    }
    let mut group = slow(c, "mailboxes");
    scenario(&mut group, "mailboxes", "open_10000", || {
        mailboxes_open(work, 10_000)
    });
    scenario(&mut group, "mailboxes", "rename_10000", || {
        mailboxes_rename(work, 10_000)
    });
    group.finish();
}

/// The commits of a thousand small changes with views and with none, three times over.
fn writer_beside(work: &Path) {
    if !selected("writer") {
        return;
    }
    for _ in 0_u8..3_u8 {
        let beside = writer_beside_snapshots(work, 1_000);
        record_spread("writer/with_views", beside.with_views);
        record_spread("writer/alone", beside.alone);
        say(&format!(
            "commits beside a busy views thread: median {:.1} us, slowest {:.1} us; alone: \
             median {:.1} us, slowest {:.1} us",
            beside.with_views.median.as_secs_f64() * 1e6_f64,
            beside.with_views.slowest.as_secs_f64() * 1e6_f64,
            beside.alone.median.as_secs_f64() * 1e6_f64,
            beside.alone.slowest.as_secs_f64() * 1e6_f64
        ));
    }
}

/// Runs the scenario `name` once and writes the process's peak resident size, which never falls,
/// so that it is the peak of that scenario alone and of nothing run before it. The scenarios
/// whose names end in `_alone` make the same writes with no list open, to be set beside the
/// peak of the one with a list.
///
/// # Panics
///
/// When `name` is no scenario of this function.
fn once(name: &str, work: &Path) {
    let timed = match name {
        "overflow_batch" => Some(overflow_batch(work, 4_096)),
        "overflow_batch_alone" => Some(overflow_batch_alone(work, 4_096)),
        "overflow_behind" => Some(overflow_behind(work, 100_000)),
        "overflow_behind_alone" => Some(overflow_behind_alone(work, 100_000)),
        "overflow_block" => Some(overflow_block(work, 1_000)),
        "overflow_block_alone" => Some(overflow_block_alone(work, 1_000)),
        "open_only" => Some(open_list(work, Shape::PLAIN, Warmth::Cold)),
        _ => None,
    }
    .expect("ZGANDA_VIEWS_ONCE names a scenario of this benchmark");

    let peak = peak_resident_kb();
    say(&format!(
        "{name}: to the last item {:.3} s, peak resident size {} kB",
        timed.to_last.as_secs_f64(),
        peak_text()
    ));
    let kilobytes = peak.map_or_else(String::new, |kilobytes| {
        format!(",\"kilobytes\":{kilobytes}")
    });
    append(&format!("{{\"peak\":\"{name}\"{kilobytes}}}"));
}

// The databases are the caller's and may hold a million messages, which takes a while to write,
// so they are not made here. A group whose database is not named is skipped, with a line.
fn scenarios(c: &mut Criterion) {
    let asked = env::var(ONCE).ok();
    let groups = [
        "open",
        "absorb",
        "overflow",
        "batch",
        "count",
        "record",
        "mailboxes",
        "writer",
    ];
    let tagging = env::var_os(TAG).is_some();
    if asked.is_none() && !tagging && !groups.into_iter().any(selected) {
        return;
    }
    let Some(directory) = database(FIXTURE_DB, "the groups of scenarios") else {
        return;
    };
    if tagging {
        tag_rare(&directory);
        say(&format!(
            "the fixture is tagged, peak resident size {} kB",
            peak_text()
        ));
        return;
    }
    record_build();
    let work = copy_of(&directory);
    if let Some(name) = asked {
        assert!(
            is_tagged(work.path()),
            "the database has no message with the rare keyword: run with {TAG} set first, so that \
             the tagging is not in the peak of {name}"
        );
        once(&name, work.path());
        return;
    }
    // Before anything is timed, so that the sparse lists are sparse. Nothing is done to a fixture
    // that was tagged already.
    tag_rare(work.path());
    let mixed = database(FIXTURE_DB_MIXED, "elsewhere_batch").map(|path| copy_of(&path));
    let mixed_path = mixed.as_ref().map(TempDir::path);
    open_group(c, work.path());
    absorb_group(c, work.path());
    overflow_group(c, work.path(), mixed_path);
    batch_group(c, work.path());
    count_group(c, work.path());
    record_group(c, work.path());
    mailboxes_group(c, work.path());
    writer_beside(work.path());
}

criterion_group!(benches, compare_group, place, scenarios);
criterion_main!(benches);
