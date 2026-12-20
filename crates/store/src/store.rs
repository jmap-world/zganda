// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The store and its writer: opening the database starts the one thread that writes it, and
//! every write goes to that thread through a bounded queue.

use core::num::NonZeroU64;
use std::path::{Path, PathBuf};

use zganda_domain::entity::Account;
use zganda_domain::id::Id;

use crate::apply::commit;
use crate::assign::{AssignList, assign, assign_account};
use crate::batch::Batch;
use crate::bounds::{VIEW_DIFFS_MOST, VIEW_IDS_MOST, VIEW_PLACE_MOST, WRITER_QUEUE};
use crate::db::Db;
use crate::db::statement::Statement;
use crate::error::{DatabaseClass, StoreError};
use crate::file::{DirectoryLock, FILE_NAME};
use crate::kinds::{Synced, synced_kind};
use crate::migrate::MIGRATIONS;
use crate::open::{Opened, open_writer_connection};
use crate::publish::{Slot, Subscription};
use crate::reader::{Place, Reader};
use crate::seq::last_seq;
use crate::sync::atomic::AtomicUsize;
use crate::sync::{Arc, Mutex, mpsc, thread};
use crate::views::kept::Tuning;
use crate::views::{Running, Views};
use crate::writer::{Apply, AssignRequest, Committed, Reply, Request, run};

/// The name of the thread that writes the database, as debuggers and crash reports show it.
const WRITER_THREAD: &str = "zganda-store-writer";

/// Why a poisoned lock stops the program: the lock is held only while the views thread starts.
const VIEWS_POISONED: &str = "starting the views thread does not panic";

/// The bounds the views work within, unless a test gives others.
const TUNING: Tuning = Tuning {
    placed: VIEW_PLACE_MOST,
    diffs: VIEW_DIFFS_MOST,
    ids: VIEW_IDS_MOST,
};

/// SQLite's result code for a lock held by another connection, reported when a checkpoint could
/// not copy the whole log.
const SQLITE_BUSY: i32 = 5;

/// A request and the channel its answer goes back on.
type Envelope = (Request, mpsc::SyncSender<Reply>);

/// What a test changes in a store that [`Store::open_observed`] opens.
#[cfg(feature = "testing")]
#[derive(Default)]
pub struct TestOptions {
    /// Called on the writer thread after every statement the writer runs, with the statement's
    /// name, whether the statement succeeded or not.
    pub observer: Option<Box<dyn FnMut(&'static str) + Send>>,
    /// The writer's page cache in pages, in place of its usual size. A small cache makes SQLite
    /// write uncommitted pages to the log before the commit.
    pub writer_cache_pages: Option<u32>,
    /// Every commit waits until the log is on the disk, whatever its batch holds.
    pub force_every_commit: bool,
    /// Nothing the writer writes waits for the disk, not even a commit that would be forced
    /// or `force_every_commit` asks for: every transaction runs with `synchronous = OFF` and
    /// without `fullfsync`. For tests that check what is stored, not what survives a power
    /// failure.
    pub skip_flush: bool,
    /// Every commit that changes something tells the views to read everything again, as after
    /// commits that name more than a change set may.
    pub publish_resets: bool,
    /// The most rows of its own, changed, that a list places one by one, in place of
    /// [`VIEW_PLACE_MOST`](crate::bounds::VIEW_PLACE_MOST).
    pub place_most: Option<usize>,
    /// The most identifiers the open lists hold together, in place of
    /// [`VIEW_IDS_MOST`](crate::bounds::VIEW_IDS_MOST).
    pub ids_most: Option<usize>,
}

#[cfg(feature = "testing")]
impl core::fmt::Debug for TestOptions {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("TestOptions")
            .field("observed", &self.observer.is_some())
            .field("writer_cache_pages", &self.writer_cache_pages)
            .field("force_every_commit", &self.force_every_commit)
            .field("skip_flush", &self.skip_flush)
            .field("publish_resets", &self.publish_resets)
            .field("place_most", &self.place_most)
            .field("ids_most", &self.ids_most)
            .finish()
    }
}

/// The store: one database, written by its own thread and read through readers.
///
/// Dropping the store without [`Store::close`] closes it all the same, without reporting how
/// that went.
pub struct Store {
    writer: Writer,
    /// The writer thread, until the store is closed.
    thread: Option<thread::JoinHandle<()>>,
    slot: Arc<Slot>,
    /// The database file, which each reader opens.
    path: PathBuf,
    /// The number of readers open.
    readers: Arc<AtomicUsize>,
    /// The bounds the views work within.
    tuning: Tuning,
    /// The views thread, from the first call of [`Store::views`] until the store is closed.
    views: Mutex<Option<Running>>,
    /// Held until the threads have ended, with their connections: a field is dropped after the
    /// store's own `drop` has joined them.
    _lock: DirectoryLock,
}

/// Leaves out the database path, which under a home directory names the user.
impl core::fmt::Debug for Store {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Store")
            .field("writer", &self.writer)
            .field("thread", &self.thread)
            .field("slot", &self.slot)
            .field("readers", &self.readers)
            .field("tuning", &self.tuning)
            .field("views", &self.views)
            .finish_non_exhaustive()
    }
}

impl Store {
    /// Opens the store in `directory`, creating the directory and the database when absent and
    /// migrating a database of an older schema, then starts the writer thread. Returns what
    /// opening did, for the caller to log.
    ///
    /// One store at a time has a directory open: the views are told of commits by their own
    /// store's writer, and would miss another's. The directory is free again once the store is
    /// closed or dropped, or its process has ended.
    ///
    /// # Errors
    ///
    /// [`StoreError::AlreadyOpen`] when another store has the directory open. Otherwise a
    /// [`StoreError`] when the database cannot be opened or is not one this program reads, or
    /// when the thread cannot be started.
    pub fn open(directory: &Path) -> Result<(Self, Opened), StoreError> {
        let lock = DirectoryLock::take(directory)?;
        let (db, opened) = open_writer_connection(directory, MIGRATIONS)?;
        let slot = Slot::new(last_seq(&db)?);
        Self::start(lock, db, directory, slot, TUNING).map(|store| (store, opened))
    }

    /// Opens the store in `directory` as [`Store::open`] does, then applies `options` to the
    /// write connection before the writer thread starts. The observer sees every statement from
    /// the first the store runs after opening.
    ///
    /// # Errors
    ///
    /// As [`Store::open`], and a database error when the cache size cannot be set.
    #[cfg(feature = "testing")]
    pub fn open_observed(
        directory: &Path,
        options: TestOptions,
    ) -> Result<(Self, Opened), StoreError> {
        let lock = DirectoryLock::take(directory)?;
        let (mut db, opened) = open_writer_connection(directory, MIGRATIONS)?;
        db.instrument(
            options.observer,
            options.writer_cache_pages,
            options.force_every_commit,
            options.skip_flush,
        )?;
        let empty = Slot::new(last_seq(&db)?);
        let slot = if options.publish_resets {
            empty.resetting()
        } else {
            empty
        };
        let tuning = Tuning {
            placed: options.place_most.unwrap_or(TUNING.placed),
            ids: options.ids_most.unwrap_or(TUNING.ids),
            ..TUNING
        };
        Self::start(lock, db, directory, slot, tuning).map(|store| (store, opened))
    }

    /// Starts the writer thread on `db`, the opened write connection on `directory`'s database.
    /// What it commits is published into `filled`. The directory's lock comes first, so that it is
    /// dropped after the connection when the start fails.
    fn start(
        lock: DirectoryLock,
        db: Db,
        directory: &Path,
        filled: Slot,
        tuning: Tuning,
    ) -> Result<Self, StoreError> {
        // Lets SQLite refresh the planner's statistics where a migration or the last run left
        // them out of date, before the first write needs them.
        let _: usize = db.execute(Statement::Optimize, &[])?;
        let slot = Arc::new(filled);
        let (requests, received) = mpsc::sync_channel(WRITER_QUEUE);
        let thread = thread::Builder::new()
            .name(WRITER_THREAD.to_owned())
            .spawn({
                let published = Arc::clone(&slot);
                move || run(received, Database { db }, &published)
            })
            .map_err(|error| StoreError::of_io(&error))?;
        Ok(Self {
            writer: Writer { requests },
            thread: Some(thread),
            slot,
            path: directory.join(FILE_NAME),
            readers: Arc::new(AtomicUsize::new(0)),
            tuning,
            views: Mutex::new(None),
            _lock: lock,
        })
    }

    /// A handle that sends writes to the writer thread. Handles are cheap to clone, and one
    /// held after the store is closed answers [`StoreError::Closed`].
    #[must_use]
    pub fn writer(&self) -> Writer {
        self.writer.clone()
    }

    /// A new reader, with its own read-only connection, or none while
    /// [`READERS_MOST`](crate::bounds::READERS_MOST) readers are open. A reader keeps reading
    /// after the store is closed. It only reads, so it does not keep the directory from being
    /// opened again.
    ///
    /// # Errors
    ///
    /// A database error when the connection cannot be opened.
    pub fn reader(&self) -> Result<Option<Reader>, StoreError> {
        let Some(place) = Place::take(&self.readers) else {
            return Ok(None);
        };
        Reader::open(&self.path, place).map(Some)
    }

    /// The handle on the store's views.
    ///
    /// The first call starts the views thread, which takes one of the store's readers and keeps
    /// it until the store is closed.
    ///
    /// # Errors
    ///
    /// [`StoreError::NoReader`] when every reader is taken; a database error when the reader's
    /// connection cannot be opened or the thread cannot be started; [`StoreError::Closed`] when
    /// the thread ended before it was ready. Nothing is started then, and the next call tries
    /// again.
    ///
    /// # Panics
    ///
    /// When an earlier call panicked.
    pub fn views(&self) -> Result<Views, StoreError> {
        let mut views = self.views.lock().expect(VIEWS_POISONED);
        if let Some(running) = &*views {
            return Ok(running.views());
        }
        let reader = self.reader()?.ok_or(StoreError::NoReader)?;
        let subscription = Subscription::new(Arc::clone(&self.slot));
        let running = Running::start(reader, subscription, self.tuning)?;
        let handle = running.views();
        *views = Some(running);
        drop(views);
        Ok(handle)
    }

    /// Ends the views thread, then the writer thread once the requests before this one are done,
    /// after it has let SQLite refresh its statistics and copied the log into the database file.
    ///
    /// Every view ends without its sink being told, whatever the views' queue holds and whether
    /// or not a sink has room: at most the read of one view is waited for.
    ///
    /// # Errors
    ///
    /// A [`StoreError`] when refreshing the statistics or copying the log failed. Every commit
    /// is kept all the same: the log holds it, and the next open reads it.
    pub fn close(mut self) -> Result<(), StoreError> {
        self.end()
    }

    /// Drops the indexes that no key or constraint makes, for a bulk load that builds them
    /// once at its end with [`Store::create_secondary_indexes`]. Until then reads and the
    /// checks at commit that use them scan their tables instead.
    ///
    /// # Errors
    ///
    /// A database error, and nothing is dropped.
    #[cfg(feature = "testing")]
    pub fn drop_secondary_indexes(&self) -> Result<(), StoreError> {
        self.change_schema(crate::schema::DROP_SECONDARY_INDEXES)
    }

    /// Makes the indexes [`Store::drop_secondary_indexes`] dropped, leaving the schema a new
    /// database has.
    ///
    /// # Errors
    ///
    /// A database error, and nothing is made.
    #[cfg(feature = "testing")]
    pub fn create_secondary_indexes(&self) -> Result<(), StoreError> {
        self.change_schema(crate::schema::CREATE_SECONDARY_INDEXES)
    }

    /// Runs `script` in one write transaction on a write connection of its own. The writer
    /// thread holds no transaction between requests, so it waits at most for a commit to end,
    /// and SQLite prepares the writer's cached statements again once the schema has changed.
    #[cfg(feature = "testing")]
    fn change_schema(&self, script: &'static str) -> Result<(), StoreError> {
        let db = Db::open_writer(&self.path)?;
        db.write_transaction(|| db.run_script(script))
    }

    /// Stops the views thread and waits for it, then does the same with the writer thread. It
    /// does nothing once they have ended.
    ///
    /// The views thread goes first, because it may be waiting for a commit that its snapshot saw
    /// and the writer has yet to publish.
    fn end(&mut self) -> Result<(), StoreError> {
        let views = self.views.get_mut().expect(VIEWS_POISONED).take();
        if let Some(running) = views {
            running.stop();
        }
        let Some(writer) = self.thread.take() else {
            return Ok(());
        };
        let closed = self
            .writer
            .ask(Request::Close)
            .and_then(|reply| match reply {
                Reply::Closed(closed) => closed,
                Reply::Committed(_) | Reply::Assigned(_) | Reply::AccountAssigned(_) => {
                    unreachable!("the writer answers a close with a close")
                }
            });
        join(writer);
        closed
    }
}

/// Waits for the writer thread to end.
fn join(writer: thread::JoinHandle<()>) {
    writer
        .join()
        .expect("a panic on the writer thread ends the program, so the thread returns");
}

impl Drop for Store {
    fn drop(&mut self) {
        // Nobody is left to tell how closing went. Every commit is kept whatever it was.
        let _: Option<()> = self.end().ok();
    }
}

/// A handle that sends requests to the writer thread and waits for each answer.
#[derive(Debug, Clone)]
pub struct Writer {
    requests: mpsc::SyncSender<Envelope>,
}

impl Writer {
    /// The identifier of each of `references` in `account`, in their order. A reference seen
    /// before keeps its identifier; one given twice in the list gets one identifier, answered
    /// in both places. Nothing is published, since no entity changed.
    ///
    /// # Errors
    ///
    /// [`StoreError::BatchRefused`] with [`Refusal::NamesUnassigned`](crate::Refusal) when
    /// `account` was never assigned; [`StoreError::Closed`] once the store is closed; a
    /// database error otherwise. On an error nothing is assigned.
    pub fn assign<K: Synced>(
        &self,
        account: Id<Account>,
        references: &AssignList<K>,
    ) -> Result<Vec<Id<K>>, StoreError> {
        let request = AssignRequest::References {
            kind: synced_kind::<K>(),
            account: account.get().get(),
            references: references.octets(),
        };
        match self.ask(Request::Assign(request))? {
            Reply::Assigned(assigned) => Ok(assigned?.into_iter().map(id).collect()),
            Reply::Committed(_) | Reply::AccountAssigned(_) | Reply::Closed(_) => {
                unreachable!("the writer answers an assignment of references with identifiers")
            }
        }
    }

    /// The identifier of a new account made on this machine. Its row is written by the batch
    /// that puts the account; an identifier no batch used is deleted when the store next opens.
    ///
    /// # Errors
    ///
    /// [`StoreError::Closed`] once the store is closed; a database error otherwise.
    pub fn assign_account(&self) -> Result<Id<Account>, StoreError> {
        match self.ask(Request::Assign(AssignRequest::Account))? {
            Reply::AccountAssigned(assigned) => Ok(id(assigned?)),
            Reply::Committed(_) | Reply::Assigned(_) | Reply::Closed(_) => {
                unreachable!("the writer answers an assignment of an account with an account")
            }
        }
    }

    /// Commits `batch` as one transaction, publishes what it changed, and returns its number
    /// and its change set.
    ///
    /// # Errors
    ///
    /// [`StoreError::BatchRefused`] when an operation breaks a rule of the store, and nothing
    /// of the batch is committed; [`StoreError::Closed`] once the store is closed; a database
    /// error otherwise.
    pub fn commit(&self, batch: Batch) -> Result<Committed, StoreError> {
        match self.ask(Request::Commit(batch))? {
            Reply::Committed(committed) => committed.map(|boxed| *boxed),
            Reply::Assigned(_) | Reply::AccountAssigned(_) | Reply::Closed(_) => {
                unreachable!("the writer answers a commit with a commit")
            }
        }
    }

    /// Sends `request` and waits for the answer. The answer's channel has room for it, so the
    /// writer never waits for this caller.
    fn ask(&self, request: Request) -> Result<Reply, StoreError> {
        let (reply_to, reply) = mpsc::sync_channel(1);
        self.requests
            .send((request, reply_to))
            .map_err(|_unsent| StoreError::Closed)?;
        // The writer drops the answer's channel unanswered only when it ends with requests
        // still queued behind a close.
        reply.recv().map_err(|_ended| StoreError::Closed)
    }
}

/// The identifier of `number`, which the writer assigned.
fn id<K>(number: NonZeroU64) -> Id<K> {
    Id::from_raw(number.get()).expect("a number other than zero is an identifier")
}

/// What applies each request on the write connection, on the writer thread.
struct Database {
    db: Db,
}

impl Apply for Database {
    // Kept out of line, so that the function exists in an optimised build: the instruction
    // count of a commit is taken on the writer thread from the entry to this function to its
    // return, as Callgrind counts each thread apart from the caller's.
    #[inline(never)]
    fn apply(&mut self, request: Request) -> Reply {
        match request {
            Request::Commit(batch) => Reply::Committed(commit(&self.db, &batch).map(Box::new)),
            Request::Assign(AssignRequest::References {
                kind,
                account,
                references,
            }) => Reply::Assigned(assign(&self.db, kind, account, &references)),
            Request::Assign(AssignRequest::Account) => {
                Reply::AccountAssigned(assign_account(&self.db))
            }
            Request::Close => Reply::Closed(tidy(&self.db)),
        }
    }
}

/// Lets SQLite refresh its statistics, then copies the whole log into the database file and
/// empties it, so that a closed store is one file that can be copied alone.
fn tidy(db: &Db) -> Result<(), StoreError> {
    let _: usize = db.execute(Statement::Optimize, &[])?;
    let blocked = db.query_row(Statement::CheckpointTruncate, &[], |row| row.integer(0))?;
    if blocked == Some(0) {
        Ok(())
    } else {
        Err(StoreError::Database {
            class: DatabaseClass::Busy,
            code: SQLITE_BUSY,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use zganda_domain::entity::AccountParts;
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::AccountName;

    use super::*;
    use crate::batch::Operation;
    use crate::seq::Seq;

    /// Runs `body` once under `shuttle`: in this build the store's thread and channels are
    /// `shuttle`'s, which work only inside a `shuttle` check.
    fn once(body: impl Fn() + Send + Sync + 'static) {
        shuttle::check_random(body, 1);
    }

    #[test]
    fn debug_output_leaves_out_the_path() {
        once(|| {
            let directory = tempfile::tempdir().unwrap();
            let (store, _opened) = Store::open(directory.path()).unwrap();
            let shown = format!("{store:?}");
            let path = directory.path().to_string_lossy().into_owned();
            assert!(!shown.contains(&path), "the path is not shown");
            store.close().unwrap();
        });
    }

    #[test]
    fn closing_copies_the_log_into_the_file() {
        once(|| {
            let directory = tempfile::tempdir().unwrap();
            let (store, _opened) = Store::open(directory.path()).unwrap();
            let _: Id<Account> = store.writer().assign_account().unwrap();
            store.close().unwrap();
            let log = directory.path().join(format!("{FILE_NAME}-wal"));
            let length = fs::metadata(&log).map_or(0, |metadata| metadata.len());
            assert_eq!(length, 0, "the log is empty or gone");
        });
    }

    #[test]
    fn dropping_copies_the_log_into_the_file() {
        once(|| {
            let directory = tempfile::tempdir().unwrap();
            let (store, _opened) = Store::open(directory.path()).unwrap();
            let _: Id<Account> = store.writer().assign_account().unwrap();
            drop(store);
            let log = directory.path().join(format!("{FILE_NAME}-wal"));
            let length = fs::metadata(&log).map_or(0, |metadata| metadata.len());
            assert_eq!(length, 0, "the log is empty or gone");
        });
    }

    #[test]
    fn every_call_after_close_is_closed() {
        once(|| {
            let directory = tempfile::tempdir().unwrap();
            let (store, _opened) = Store::open(directory.path()).unwrap();
            let writer = store.writer();
            let views = store.views().unwrap();
            let account = writer.assign_account().unwrap();
            store.close().unwrap();
            let references = AssignList::<zganda_domain::entity::Mailbox>::new(Vec::new()).unwrap();
            assert_eq!(
                writer.assign(account, &references),
                Err(StoreError::Closed),
                "assign"
            );
            assert_eq!(
                writer.assign_account(),
                Err(StoreError::Closed),
                "an account"
            );
            assert_eq!(
                writer.commit(Batch::new(Vec::new(), Vec::new()).unwrap()),
                Err(StoreError::Closed),
                "a commit"
            );
            assert_eq!(
                views.settle(Seq::new(0)),
                Err(StoreError::Closed),
                "the views"
            );
        });
    }

    /// Puts `count` new accounts through `store`, one batch each, and returns those committed.
    fn put_accounts(store: &Store, count: usize) -> Vec<Account> {
        let writer = store.writer();
        let mut committed = Vec::new();
        for _ in 0..count {
            let Ok(id) = writer.assign_account() else {
                continue;
            };
            let account = Account::new(AccountParts {
                id,
                name: AccountName::typed("a").unwrap(),
                services: Services::only(Service::MailStore),
            })
            .unwrap();
            let batch = Batch::new(vec![Operation::PutAccount(account.clone())], Vec::new());
            if writer.commit(batch.unwrap()).is_ok() {
                committed.push(account);
            }
        }
        committed
    }

    #[test]
    fn a_second_store_on_a_directory_is_refused_until_the_first_closes() {
        once(|| {
            let directory = tempfile::tempdir().unwrap();
            let first = Store::open(directory.path()).unwrap().0;
            assert_eq!(put_accounts(&first, 1).len(), 1, "before the refusal");
            assert_eq!(
                Store::open(directory.path()).map(drop),
                Err(StoreError::AlreadyOpen),
                "the first has the directory"
            );
            let committed = put_accounts(&first, 5);
            assert_eq!(committed.len(), 5, "the first goes on");
            let mut kept = first.reader().unwrap().unwrap();
            first.close().unwrap();

            // A reader that outlives its store does not hold the directory.
            let (second, opened) = Store::open(directory.path()).unwrap();
            assert_eq!((opened.created, opened.swept), (false, 0), "the same store");
            let added = put_accounts(&second, 1);
            let snapshot = kept.snapshot().unwrap();
            for account in committed.iter().chain(&added) {
                assert_eq!(
                    snapshot.get(account.id()),
                    Ok(Some(account.clone())),
                    "{}",
                    account.id()
                );
            }
            drop(snapshot);
            second.close().unwrap();
        });
    }

    #[test]
    fn a_dropped_store_frees_its_directory() {
        once(|| {
            let directory = tempfile::tempdir().unwrap();
            let first = Store::open(directory.path()).unwrap().0;
            let views = first.views().unwrap();
            let writer = first.writer();
            drop(first);
            let second = Store::open(directory.path()).map(|(store, _opened)| store);
            assert!(second.is_ok(), "the handles left hold nothing: {second:?}");
            drop((views, writer));
        });
    }

    /// Opening deletes the identifiers that no batch used, which a refused opening must not do.
    #[test]
    fn a_refused_opening_sweeps_nothing() {
        once(|| {
            let directory = tempfile::tempdir().unwrap();
            let store = Store::open(directory.path()).unwrap().0;
            let account = store.writer().assign_account().unwrap();
            assert_eq!(
                Store::open(directory.path()).map(drop),
                Err(StoreError::AlreadyOpen),
                "refused"
            );
            let put = Operation::PutAccount(
                Account::new(AccountParts {
                    id: account,
                    name: AccountName::typed("a").unwrap(),
                    services: Services::only(Service::MailStore),
                })
                .unwrap(),
            );
            let batch = Batch::new(vec![put], Vec::new()).unwrap();
            assert!(
                store.writer().commit(batch).is_ok(),
                "the identifier is still assigned"
            );
            store.close().unwrap();
        });
    }

    /// The names of the statements the writer runs to commit an empty batch, in a store opened
    /// with `force_every_commit` as given.
    #[cfg(feature = "testing")]
    fn statements_of_a_commit(force_every_commit: bool) -> Vec<&'static str> {
        let directory = tempfile::tempdir().unwrap();
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let shared = Arc::clone(&seen);
        let (store, _opened) = Store::open_observed(
            directory.path(),
            TestOptions {
                observer: Some(Box::new(move |statement| {
                    shared.lock().unwrap().push(statement);
                })),
                writer_cache_pages: Some(8),
                force_every_commit,
                ..TestOptions::default()
            },
        )
        .unwrap();
        seen.lock().unwrap().clear();
        drop(
            store
                .writer()
                .commit(Batch::new(Vec::new(), Vec::new()).unwrap())
                .unwrap(),
        );
        drop(store);
        seen.lock().unwrap().clone()
    }

    #[cfg(feature = "testing")]
    #[test]
    fn an_observed_writer_names_every_statement_and_can_force_every_commit() {
        once(|| {
            assert_eq!(
                statements_of_a_commit(false),
                [
                    "SynchronousNormal",
                    "BeginImmediate",
                    "NextSeq",
                    "Commit",
                    "Optimize",
                    "CheckpointTruncate",
                ],
                "an empty batch is not forced"
            );
            assert_eq!(
                statements_of_a_commit(true).first(),
                Some(&"SynchronousFull"),
                "every commit forced"
            );
        });
    }

    /// The type, name, table and SQL of every table and index in the database in `directory`,
    /// read once its store is closed.
    #[cfg(feature = "testing")]
    fn stored_schema(directory: &Path) -> Vec<Vec<String>> {
        let db = Db::open_reader(&directory.join(FILE_NAME)).unwrap();
        db.test_rows("SELECT type, name, tbl_name, sql FROM sqlite_schema ORDER BY type, name")
            .unwrap()
    }

    #[cfg(feature = "testing")]
    #[test]
    fn indexes_dropped_and_made_again_leave_the_schema_of_a_new_database() {
        once(|| {
            let fresh = tempfile::tempdir().unwrap();
            Store::open(fresh.path()).unwrap().0.close().unwrap();

            let directory = tempfile::tempdir().unwrap();
            let (store, _opened) = Store::open(directory.path()).unwrap();
            store.drop_secondary_indexes().unwrap();
            let _: Id<Account> = store.writer().assign_account().unwrap();
            let dropped = stored_schema(directory.path());
            store.create_secondary_indexes().unwrap();
            store.close().unwrap();

            assert!(
                dropped.len() < stored_schema(fresh.path()).len(),
                "the indexes were dropped"
            );
            assert_eq!(
                stored_schema(directory.path()),
                stored_schema(fresh.path()),
                "the schema SQLite stores"
            );
        });
    }

    #[test]
    fn a_store_opens_at_its_last_commit() {
        once(|| {
            let directory = tempfile::tempdir().unwrap();
            let (db, _opened) = open_writer_connection(directory.path(), MIGRATIONS).unwrap();
            let _: usize = db.execute(Statement::SynchronousNormal, &[]).unwrap();
            db.run_script("UPDATE store_meta SET seq = 41 WHERE id = 1")
                .unwrap();
            assert_eq!(last_seq(&db), Ok(Seq::new(41)), "the stored number");
        });
    }
}
