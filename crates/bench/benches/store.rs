// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Times the store: a commit that waits for the disk and one that does not, on a database of ten
//! thousand messages, and the three reads a list makes, on the database `just fixture-db` wrote
//! to the directory `ZGANDA_FIXTURE_DB` names.
//!
//! Each read is timed twice: `cold` opens the store inside the timed call, as the first read
//! after the program starts does; `warm` reads through a store and a reader opened before.

#![forbid(unsafe_code)]

use std::env;
use std::hint::black_box;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, BenchmarkId, Criterion, criterion_group, criterion_main};
use zganda_domain::entity::{Account, AccountParts, Message, MessageParts};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::server_ref::ServerRef;
use zganda_domain::text::AccountName;
use zganda_store::{Batch, IdList, Operation, Snapshot, Store};

use fixture::{MESSAGES, READ, copy_of, every_message, fill, open, reader, window};

#[path = "store_instructions/fixture.rs"]
pub mod fixture;

/// The variable that names the directory of the database the reads are timed on.
const FIXTURE_DB: &str = "ZGANDA_FIXTURE_DB";

/// The samples of a commit that waits for the disk. A flush takes milliseconds, so criterion's
/// hundred samples would take minutes; ten bound the time and still give an interval.
const FORCED_SAMPLES: usize = 10;

/// The one account in the database `snapshot` reads.
fn account_of(snapshot: &Snapshot<'_>) -> Id<Account> {
    snapshot
        .ids::<Account>(None, 1)
        .expect("the accounts can be read")
        .first()
        .copied()
        .expect("the database has an account")
}

/// The two versions of a stored entity a commit benchmark puts in turn, so that every commit
/// changes a row.
struct Versions<T> {
    this: T,
    that: T,
}

/// The first message of the database `snapshot` reads, with and without the flagged keyword.
fn message_versions(snapshot: &Snapshot<'_>) -> Versions<Message> {
    let id = every_message(snapshot)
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
    Versions {
        this: toggled(true),
        that: toggled(false),
    }
}

/// The account of the database `snapshot` reads, under two names.
fn account_versions(snapshot: &Snapshot<'_>) -> Versions<Account> {
    let id = account_of(snapshot);
    let account = snapshot
        .get(id)
        .expect("the account can be read")
        .expect("the account exists");
    let named = |name: &str| {
        Account::new(AccountParts {
            id,
            name: AccountName::typed(name).expect("a short name is a name"),
            services: account.services(),
        })
        .expect("the stored account renamed is an account")
    };
    Versions {
        this: named("Benchmark one"),
        that: named("Benchmark two"),
    }
}

/// Times committing batches of the one operation `operation` makes, alternating between the two
/// versions, on a copy of `template`. The batch is built outside the timed call.
fn time_commits<T: Clone>(
    c: &mut Criterion,
    name: &str,
    samples: Option<usize>,
    template: &Path,
    make_versions: impl FnOnce(&Snapshot<'_>) -> Versions<T>,
    operation: impl Fn(T) -> Operation,
) {
    let directory = copy_of(template);
    let store = open(directory.path());
    let versions = {
        let mut reader = reader(&store);
        let snapshot = reader.snapshot().expect("a snapshot begins");
        make_versions(&snapshot)
    };
    let writer = store.writer();
    let mut group = c.benchmark_group("commit");
    if let Some(fewer) = samples {
        let _: &mut BenchmarkGroup<'_, WallTime> = group.sample_size(fewer);
    }
    let mut turn = false;
    let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function(name, |b| {
        b.iter_custom(|iterations| {
            let mut spent = Duration::ZERO;
            for _ in 0..iterations {
                turn = !turn;
                let version = if turn {
                    versions.this.clone()
                } else {
                    versions.that.clone()
                };
                let batch = Batch::new(vec![operation(version)], Vec::new())
                    .expect("one operation is a batch");
                let started = Instant::now();
                let committed = writer.commit(black_box(batch));
                spent = spent.saturating_add(started.elapsed());
                drop(black_box(committed.expect("the batch commits")));
            }
            spent
        });
    });
    group.finish();
    store.close().expect("the store closes");
}

// A batch of one message is not forced to the disk; a batch of one account is, as every batch
// that changes an account is.
fn commits(c: &mut Criterion) {
    let template = tempfile::tempdir().expect("a temporary directory can be made");
    fill(template.path(), MESSAGES);
    time_commits(
        c,
        "unforced",
        None,
        template.path(),
        message_versions,
        |message| Operation::PutMessage(Box::new(message)),
    );
    time_commits(
        c,
        "forced",
        Some(FORCED_SAMPLES),
        template.path(),
        account_versions,
        Operation::PutAccount,
    );
}

/// What the reads ask for: the middle message, the [`READ`] messages around it, and its server
/// reference.
struct Reads {
    account: Id<Account>,
    one: Id<Message>,
    many: IdList<Message>,
    reference: ServerRef<Message>,
}

impl Reads {
    /// The reads over the database `snapshot` reads.
    fn of(snapshot: &Snapshot<'_>) -> Self {
        let ids = every_message(snapshot);
        let one = ids
            .get(ids.len().div_euclid(2))
            .copied()
            .expect("the database has a message");
        let reference = snapshot
            .server_ref_of(one)
            .expect("the reference can be read")
            .expect("a loaded message has a server reference");
        Self {
            account: account_of(snapshot),
            one,
            many: window(&ids),
            reference,
        }
    }

    /// Runs `read` through `snapshot`.
    fn run(&self, read: Read, snapshot: &Snapshot<'_>) {
        match read {
            Read::One => {
                let found = snapshot.get(black_box(self.one)).expect("the read runs");
                assert!(found.is_some(), "the message exists");
            }
            Read::Many => {
                let found = snapshot
                    .get_many(black_box(&self.many))
                    .expect("the read runs");
                assert_eq!(found.len(), READ, "an answer for each identifier");
            }
            Read::ByReference => {
                let found = snapshot
                    .id_of(self.account, black_box(&self.reference))
                    .expect("the read runs");
                assert_eq!(found, Some(self.one), "the reference names the message");
            }
        }
    }
}

/// The reads a list makes.
#[derive(Clone, Copy)]
enum Read {
    /// One message by identifier.
    One,
    /// [`READ`] messages by identifier.
    Many,
    /// One identifier by the server's reference.
    ByReference,
}

impl Read {
    const ALL: [Self; 3] = [Self::One, Self::Many, Self::ByReference];

    /// The read's benchmark's name.
    const fn name(self) -> &'static str {
        match self {
            Self::One => "one",
            Self::Many => "512",
            Self::ByReference => "by_reference",
        }
    }
}

/// Times each read with the store opened inside the timed call. Closing it is not timed.
fn time_cold(c: &mut Criterion, directory: &Path, reads: &Reads) {
    let mut group = c.benchmark_group("read");
    for read in Read::ALL {
        let id = BenchmarkId::new(read.name(), "cold");
        let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function(id, |b| {
            b.iter_custom(|iterations| {
                let mut spent = Duration::ZERO;
                for _ in 0..iterations {
                    let started = Instant::now();
                    let store = open(directory);
                    let mut reader = reader(&store);
                    {
                        let snapshot = reader.snapshot().expect("a snapshot begins");
                        reads.run(read, &snapshot);
                    }
                    spent = spent.saturating_add(started.elapsed());
                    drop(reader);
                    store.close().expect("the store closes");
                }
                spent
            });
        });
    }
    group.finish();
}

/// Times each read through a store and a reader opened once. Each read begins a snapshot of its
/// own, as a caller does.
fn time_warm(c: &mut Criterion, store: &Store, reads: &Reads) {
    let mut reader = reader(store);
    let mut group = c.benchmark_group("read");
    for read in Read::ALL {
        let id = BenchmarkId::new(read.name(), "warm");
        let _: &mut BenchmarkGroup<'_, WallTime> = group.bench_function(id, |b| {
            b.iter(|| {
                let snapshot = reader.snapshot().expect("a snapshot begins");
                reads.run(read, &snapshot);
            });
        });
    }
    group.finish();
}

// The database is the caller's and may hold a million messages, which takes a while to write, so
// it is not made here. Without it the reads are left out, with a line that says so.
fn reads(c: &mut Criterion) {
    let Some(directory) = env::var_os(FIXTURE_DB).map(PathBuf::from) else {
        // A failed write to standard output leaves nothing more to report.
        drop(writeln!(
            io::stdout(),
            "the reads are not timed: {FIXTURE_DB} names no database (just fixture-db)"
        ));
        return;
    };
    // The store would make a new, empty database where there is none, and nothing would be read.
    assert!(
        directory.try_exists().unwrap_or(false),
        "{FIXTURE_DB} names no directory; cargo runs a benchmark in its package's directory, so a \
         relative path is read from there"
    );
    let (store, opened) = Store::open(&directory).expect("the store opens");
    assert!(
        !opened.created,
        "{FIXTURE_DB} names a directory with no database in it"
    );
    let reads = {
        let mut reader = reader(&store);
        let snapshot = reader.snapshot().expect("a snapshot begins");
        Reads::of(&snapshot)
    };
    time_warm(c, &store, &reads);
    store.close().expect("the store closes");
    time_cold(c, &directory, &reads);
}

criterion_group!(benches, commits, reads);
criterion_main!(benches);
