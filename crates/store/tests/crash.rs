// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The store survives its process being killed at any statement: a copy of its files taken
//! after any statement the writer runs opens, through the store's ordinary opening, to the state
//! before the transaction or to the state after it, and to nothing else.
//!
//! The steps are the writer's own, since the store calls the observer after every statement it
//! runs, so a statement added to any operation is a step without anyone listing it.

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "crash/images.rs"]
mod images;
#[cfg(test)]
#[path = "crash/samples.rs"]
mod samples;

/// The same as the tests below over generated scripts: after every statement of every batch a
/// script commits, a copy of the files opens to the state before the batch or after it.
#[cfg(test)]
mod props {
    use std::env;
    use std::path::Path;

    use proptest::test_runner::{Config, TestCaseError, TestRunner, contextualize_config};
    use zganda_domain::cursor::CursorKey;
    use zganda_store::{Store, TestOptions, counts_check};
    use zganda_testkit::generators::batch::{Session, Step, script};
    use zganda_testkit::store_oracle::{State, state};

    use crate::images::{Camera, Files, Image, open_copy};

    /// The cases the fast group runs, and the most steps of a script. A case is as long as its
    /// images are many, about 6 for each commit, and each image opens a copy of the files and
    /// closes it again. That costs 10 ms alone, but up to 100 ms beside the other tests of a full
    /// run, which flush the disk and make every operation on files wait: two cases of three steps
    /// took up to 5 s there, past the fast group's limit. One case of two steps stays near a
    /// second. The slow group runs the scripts whole.
    const FAST_CASES: u32 = 1;

    /// The most steps of a script in the fast group.
    const FAST_STEPS: usize = 2;

    /// The most steps of a script when the environment asks for a count of cases, as the slow
    /// group does.
    const MOST_STEPS: usize = 8;

    /// The most cases any run takes, whatever count the environment asks for: the slow group's
    /// ten thousand would take about ten minutes on the host, a thousand one.
    const MOST_CASES: u32 = 1_000;

    /// The writer's page cache, in pages: small, so that a batch's uncommitted pages reach the
    /// log before its commit.
    const CACHE_PAGES: u32 = 8;

    /// Opens the copy in `image` and reads its state, with the cursors of `keys`.
    fn state_of(image: &Image, keys: &[CursorKey]) -> State {
        let (store, _opened) = open_copy(&image.directory).unwrap_or_else(|error| {
            panic!(
                "image {} after {} does not open: {error}",
                image.number, image.statement
            )
        });
        let faults = counts_check(&store.reader().unwrap().unwrap());
        assert!(
            faults.is_empty(),
            "image {} after {} holds counts that differ from the real ones, as (mailbox, \
             keyword, kept, real): {faults:?}",
            image.number,
            image.statement
        );
        let found = state(&mut store.reader().unwrap().unwrap(), keys);
        store.close().unwrap();
        found
    }

    /// A session whose store calls a camera after every statement, and the camera.
    fn observed_session() -> (Session, Camera) {
        let directory = tempfile::tempdir().unwrap();
        let camera = Camera::new(directory.path());
        let observer = camera.clone();
        let session = Session::opened_with(
            directory,
            Box::new(move |path: &Path| {
                Store::open_observed(
                    path,
                    TestOptions {
                        observer: Some(observer.observer()),
                        writer_cache_pages: Some(CACHE_PAGES),
                        force_every_commit: false,
                        // The images are copies of the files, so flushing plays no part.
                        skip_flush: true,
                        ..TestOptions::default()
                    },
                )
                .unwrap()
                .0
            }),
        );
        (session, camera)
    }

    /// Runs `script` with an image taken after every statement of each commit.
    fn survives(script: &[Step]) -> Result<(), TestCaseError> {
        let (mut session, camera) = observed_session();
        for step in script {
            match step {
                Step::Assign {
                    kind,
                    account,
                    slots,
                } => drop(
                    session
                        .assign(*kind, *account, slots)
                        .map_err(|error| TestCaseError::fail(error.to_string()))?,
                ),
                Step::Reopen => session.reopen(),
                Step::Commit(intents, cursors) => {
                    let batch = session.batch(intents, cursors);
                    let keys = session.keys();
                    let before = session.read();
                    camera.arm(Files::WithLog);
                    let answer = session.store().writer().commit(batch);
                    let film = camera.disarm();
                    let after = session.read();
                    for image in &film.images {
                        let expected = if image.committed { &after } else { &before };
                        proptest::prop_assert!(
                            state_of(image, &keys) == *expected,
                            "image {} after {} is not the state {} the commit, which answered \
                             {:?}",
                            image.number,
                            image.statement,
                            if image.committed { "after" } else { "before" },
                            answer
                        );
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn generated_batches_survive() {
        let mut config = contextualize_config(Config::with_cases(FAST_CASES));
        config.cases = config.cases.min(MOST_CASES);
        // The scripts are cut only when the environment sets no count of cases.
        let steps = if env::var_os("PROPTEST_CASES").is_some() {
            MOST_STEPS
        } else {
            FAST_STEPS
        };
        let mut runner = TestRunner::new(config);
        if let Err(failure) = runner.run(&script(steps), |generated| survives(&generated)) {
            panic!("{failure}");
        }
    }
}

#[cfg(test)]
mod tests {
    use core::fmt::Debug;
    use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
    use std::path::Path;
    use std::process::{Command, ExitStatus, Stdio};
    use std::{env, fs};

    use zganda_domain::cursor::{Cursor, CursorKey};
    use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};
    use zganda_domain::id::Id;
    use zganda_domain::server_ref::ServerRef;
    use zganda_store::bounds::READ_MOST;
    use zganda_store::{
        AssignList, IdList, Seq, Snapshot, Store, StoreError, Stored, Synced, TestOptions, Writer,
        counts_check,
    };

    use zganda_testkit::generators::batch::write_empty_store;

    use crate::images::{Camera, Files, Film, Image, open_copy};
    use crate::samples::{OperationKind, account_of, kind_of, reference, sample};

    /// The writer's page cache in the tests, in pages: small enough that a sample's transaction
    /// does not fit, so that SQLite writes uncommitted pages to the log before the commit.
    const CACHE_PAGES: u32 = 8;

    /// The identifiers read in one page. Smaller than a sample's rows, so that reading the state
    /// crosses pages.
    const PAGE: u16 = 16;

    /// Everything a reader can see of a store, for the cursors of `keys`: the commit number,
    /// every entity of every kind with its server reference, and each cursor.
    #[derive(PartialEq, Eq, Debug)]
    struct State {
        seq: Seq,
        accounts: Vec<Account>,
        mailboxes: Vec<(Mailbox, Option<ServerRef<Mailbox>>)>,
        threads: Vec<(Thread, Option<ServerRef<Thread>>)>,
        messages: Vec<(Message, Option<ServerRef<Message>>)>,
        identities: Vec<(Identity, Option<ServerRef<Identity>>)>,
        cursors: Vec<Option<Cursor>>,
    }

    /// The state `store` holds now.
    fn state(store: &Store, keys: &[CursorKey]) -> State {
        let mut reader = store.reader().unwrap().unwrap();
        let snapshot = reader.snapshot().unwrap();
        State {
            seq: snapshot.seq(),
            accounts: entities::<Account>(&snapshot)
                .into_iter()
                .map(|(_, account)| account)
                .collect(),
            mailboxes: synced::<Mailbox>(&snapshot),
            threads: synced::<Thread>(&snapshot),
            messages: synced::<Message>(&snapshot),
            identities: synced::<Identity>(&snapshot),
            cursors: keys
                .iter()
                .map(|key| snapshot.cursor(key).unwrap())
                .collect(),
        }
    }

    /// Every entity of kind `K`, with its identifier, read page by page.
    fn entities<K: Stored + Debug>(snapshot: &Snapshot<'_>) -> Vec<(Id<K>, K)> {
        let mut ids = Vec::new();
        let mut after = None;
        loop {
            let page = snapshot.ids::<K>(after, PAGE).unwrap();
            let Some(last) = page.last() else {
                break;
            };
            after = Some(*last);
            ids.extend(page);
        }
        ids.chunks(READ_MOST)
            .flat_map(|chunk| {
                snapshot
                    .get_many(&IdList::new(chunk.to_vec()).unwrap())
                    .unwrap()
            })
            .map(|read| read.unwrap().unwrap())
            .zip(ids.iter().copied())
            .map(|(entity, id)| (id, entity))
            .collect()
    }

    /// Every entity of kind `K`, with its server reference.
    fn synced<K: Synced + Debug>(snapshot: &Snapshot<'_>) -> Vec<(K, Option<ServerRef<K>>)> {
        entities::<K>(snapshot)
            .into_iter()
            .map(|(id, entity)| (entity, snapshot.server_ref_of(id).unwrap()))
            .collect()
    }

    /// Opens the copy in `image` as `Store::open` does, and reads its state.
    fn state_of(image: &Image, keys: &[CursorKey]) -> State {
        let (store, _opened) = open_copy(&image.directory).unwrap_or_else(|error| {
            panic!(
                "image {} after {} does not open: {error}",
                image.number, image.statement
            )
        });
        let faults = counts_check(&store.reader().unwrap().unwrap());
        assert!(
            faults.is_empty(),
            "image {} after {} holds counts that differ from the real ones, as (mailbox, \
             keyword, kept, real): {faults:?}",
            image.number,
            image.statement
        );
        let found = state(&store, keys);
        store.close().unwrap();
        found
    }

    /// A new store in the empty `directory`, as [`observed`] opens it, made from a copy of a new
    /// store that was closed, since making a database flushes the disk several times.
    fn observed_copy_of_new(directory: &Path, camera: &Camera) -> Store {
        write_empty_store(directory);
        observed(directory, camera)
    }

    /// A store in `directory` that calls `camera` after each statement, with a small cache.
    fn observed(directory: &Path, camera: &Camera) -> Store {
        Store::open_observed(
            directory,
            TestOptions {
                observer: Some(camera.observer()),
                writer_cache_pages: Some(CACHE_PAGES),
                force_every_commit: false,
                // The images are copies of the files, so flushing plays no part.
                skip_flush: true,
                ..TestOptions::default()
            },
        )
        .unwrap()
        .0
    }

    /// Asserts that some image taken before the commit holds a log longer than at the start:
    /// otherwise every image before the commit is the state before, and nothing was tested.
    fn spilled(film: &Film, what: &str) {
        assert!(
            film.images
                .iter()
                .any(|image| !image.committed && image.log > film.log_at_start),
            "{what}: no image before the commit holds uncommitted pages in the log, of {} \
             octets at the start; the images: {:?}",
            film.log_at_start,
            film.images
        );
    }

    /// Writes one test for each kind of operation, so that each kind has the fast group's time
    /// limit to itself and the kinds run in parallel, and lists the kinds tested.
    macro_rules! each_kind {
        ($($kind:ident => $test:ident),* $(,)?) => {
            $(
                #[test]
                fn $test() {
                    super::survives_a_kill_at_every_statement(OperationKind::$kind);
                }
            )*

            /// The kinds a test above covers.
            const TESTED: &[OperationKind] = &[$(OperationKind::$kind),*];
        };
    }

    mod every_operation_survives_a_kill_at_every_statement {
        use strum::VariantArray as _;

        use crate::samples::OperationKind;

        each_kind! {
            PutAccount => put_account,
            PutMailbox => put_mailbox,
            PutThread => put_thread,
            PutMessage => put_message,
            PutIdentity => put_identity,
            DestroyAccount => destroy_account,
            DestroyMailbox => destroy_mailbox,
            DestroyThread => destroy_thread,
            DestroyMessage => destroy_message,
            DestroyIdentity => destroy_identity,
        }

        #[test]
        fn every_kind_has_a_test() {
            assert_eq!(TESTED, OperationKind::VARIANTS, "the kinds tested");
        }
    }

    /// Commits the sample of `kind` with an image taken after every statement, and opens each.
    fn survives_a_kill_at_every_statement(kind: OperationKind) {
        let directory = tempfile::tempdir().unwrap();
        let camera = Camera::new(directory.path());
        let store = observed_copy_of_new(directory.path(), &camera);
        let writer = store.writer();
        let sample = sample(kind, &writer);
        for batch in sample.setup {
            drop(writer.commit(batch).unwrap());
        }
        for operation in sample.batch.operations() {
            assert_eq!(kind_of(operation), kind, "the sample's operations");
        }
        let before = state(&store, &sample.keys);

        camera.arm(Files::WithLog);
        drop(writer.commit(sample.batch).unwrap());
        let film = camera.disarm();
        let after = state(&store, &sample.keys);

        assert_ne!(before, after, "{kind:?}: the batch changes the state");
        for image in &film.images {
            let expected = if image.committed { &after } else { &before };
            assert!(
                state_of(image, &sample.keys) == *expected,
                "{kind:?}: image {} after {} is not the state {} the commit",
                image.number,
                image.statement,
                if image.committed { "after" } else { "before" }
            );
        }
        spilled(&film, &format!("{kind:?}"));
        store.close().unwrap();
    }

    #[test]
    fn assigning_survives_a_kill_at_every_statement() {
        let directory = tempfile::tempdir().unwrap();
        let camera = Camera::new(directory.path());
        let store = observed_copy_of_new(directory.path(), &camera);
        let writer = store.writer();
        let account = put_account(&writer);
        // Long references, so that a few of them fill a page of the identifier table and its
        // index.
        let names: Vec<String> = (0_u32..12)
            .map(|number| format!("{number:04} {}", "-".repeat(600)))
            .collect();
        let assigned = |read: &Store| -> Vec<Option<Id<Mailbox>>> {
            let mut reader = read.reader().unwrap().unwrap();
            let snapshot = reader.snapshot().unwrap();
            names
                .iter()
                .map(|name| snapshot.id_of(account, &reference(name)).unwrap())
                .collect()
        };
        let before = assigned(&store);

        camera.arm(Files::WithLog);
        let references = names.iter().map(|name| reference(name)).collect();
        let ids = writer
            .assign::<Mailbox>(account, &AssignList::new(references).unwrap())
            .unwrap();
        let film = camera.disarm();
        let after = assigned(&store);

        assert!(
            before.iter().all(Option::is_none),
            "nothing assigned before"
        );
        assert_eq!(
            after,
            ids.into_iter().map(Some).collect::<Vec<_>>(),
            "every reference assigned after"
        );
        for image in &film.images {
            let (copy, _opened) = open_copy(&image.directory).unwrap();
            let expected = if image.committed { &after } else { &before };
            assert_eq!(
                assigned(&copy),
                *expected,
                "image {} after {}",
                image.number,
                image.statement
            );
            copy.close().unwrap();
        }
        spilled(&film, "assigning");
        store.close().unwrap();
    }

    /// Puts a new account and returns its identifier.
    fn put_account(writer: &Writer) -> Id<Account> {
        let account = writer.assign_account().unwrap();
        let batch = zganda_store::Batch::new(
            vec![zganda_store::Operation::PutAccount(account_of(
                account, "a",
            ))],
            Vec::new(),
        )
        .unwrap();
        drop(writer.commit(batch).unwrap());
        account
    }

    /// Set for the process this test starts, to the directory whose store it opens.
    const HELD_DIRECTORY: &str = "ZGANDA_TEST_HELD_DIRECTORY";

    /// What the started process writes once its store is open.
    const HELD: &str = "the store is open";

    /// The process started is this test again, which then opens the store and waits. It ends by
    /// itself when its standard input closes, so it does not outlive a test that fails.
    #[test]
    fn a_store_of_another_process_holds_the_directory_until_it_is_killed() {
        if let Some(held) = env::var_os(HELD_DIRECTORY) {
            let _store = Store::open(Path::new(&held)).unwrap();
            writeln!(io::stdout(), "\n{HELD}").unwrap();
            let _: usize = io::stdin().read(&mut [0]).unwrap();
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let mut holder = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "--nocapture",
                "tests::a_store_of_another_process_holds_the_directory_until_it_is_killed",
            ])
            .env(HELD_DIRECTORY, directory.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let told = BufReader::new(holder.stdout.take().unwrap())
            .lines()
            .any(|line| line.unwrap() == HELD);
        assert!(told, "the other process opens the store");
        assert_eq!(
            Store::open(directory.path()).map(drop),
            Err(StoreError::AlreadyOpen),
            "while the other process runs"
        );
        holder.kill().unwrap();
        let _: ExitStatus = holder.wait().unwrap();
        let (store, opened) = Store::open(directory.path()).unwrap();
        assert!(!opened.created, "the store the other process made");
        store.close().unwrap();
    }

    #[test]
    fn the_log_files_may_go_missing_after_a_close() {
        let directory = tempfile::tempdir().unwrap();
        let (store, _opened) = Store::open(directory.path()).unwrap();
        let writer = store.writer();
        let sample = sample(OperationKind::PutMessage, &writer);
        for batch in sample.setup {
            drop(writer.commit(batch).unwrap());
        }
        drop(writer.commit(sample.batch).unwrap());
        let before = state(&store, &sample.keys);
        store.close().unwrap();

        for name in ["zganda.sqlite3-wal", "zganda.sqlite3-shm"] {
            let path = directory.path().join(name);
            if path.exists() {
                fs::remove_file(path).unwrap();
            }
        }
        let (reopened, opened) = Store::open(directory.path()).unwrap();
        assert!(!opened.created, "the database is not made again");
        assert_eq!(
            state(&reopened, &sample.keys),
            before,
            "every committed entity"
        );
        reopened.close().unwrap();
    }

    #[test]
    fn the_main_file_alone_opens_to_a_commit_or_as_new() {
        let directory = tempfile::tempdir().unwrap();
        let camera = Camera::new(directory.path());
        // The store makes its database here, not from a copy, so that the database file holds
        // no schema until the first checkpoint and some image opens as a new store.
        let store = observed(directory.path(), &camera);
        let writer = store.writer();
        let sample = sample(OperationKind::PutMessage, &writer);
        let mut committed = vec![state(&store, &sample.keys)];
        let mut images = Vec::new();

        // While the store is open the database file holds what the last checkpoint copied into
        // it. The store copies its log in when it closes, so the batch under test runs after a
        // reopen, on a file that holds the setup.
        camera.arm(Files::MainAlone);
        for batch in sample.setup {
            drop(writer.commit(batch).unwrap());
            committed.push(state(&store, &sample.keys));
        }
        images.extend(camera.disarm().images);
        store.close().unwrap();
        let reopened = observed(directory.path(), &camera);
        camera.arm(Files::MainAlone);
        drop(reopened.writer().commit(sample.batch).unwrap());
        images.extend(camera.disarm().images);
        committed.push(state(&reopened, &sample.keys));
        reopened.close().unwrap();

        let mut created = 0_u32;
        for image in &images {
            let (copy, opened) = open_copy(&image.directory).unwrap();
            let found = state(&copy, &sample.keys);
            copy.close().unwrap();
            if opened.created {
                created = created.saturating_add(1);
            } else {
                assert!(
                    committed.contains(&found),
                    "image {} after {} opens to a state no commit left",
                    image.number,
                    image.statement
                );
            }
        }
        assert!(created > 0, "some image opens as a new store: {images:?}");
        assert!(
            usize::try_from(created).unwrap() < images.len(),
            "some image holds a commit, not only a new file: {images:?}"
        );
    }
}
