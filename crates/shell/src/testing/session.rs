// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A running program on a store made for a test, for Rust trials and, as `TestSession`, for QML.

use core::pin::Pin;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use core::time::Duration;
use std::collections::BTreeSet;
use std::fs::DirBuilder;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use std::{env, fs, process};

use cxx_qt::CxxQtType as _;
use cxx_qt_lib::{QString, QStringList, QUrl};
use zganda_app::{Change, Event, Notice, StartFailure, ViewFailure};
use zganda_domain::id::Id;
use zganda_domain::view::{EAGER_ROWS_MOST, ViewDefinition};
use zganda_models::list::ASKED_MOST;
use zganda_runtime::testing::{Stalled, Store, Writer, bounds};
use zganda_runtime::view::RowIds;
use zganda_runtime::{Handle, Runtime, log};

use super::fill::{
    KeptStore, add_mailbox, add_messages, add_passing_message, discard_message, fill, fill_placed,
    mailbox_at_row, mailbox_of, mark_changed, mark_seen, mark_whole, million_directory,
    million_store, remove_mailbox, remove_messages, rename_mailbox, set_seen_in_first,
};
use super::opener;
use super::rows;
use super::test_session::qobject;
use super::tester::attach_tester;
use crate::objects::apply::{apply, failure_code};
use crate::objects::frame::{every, notice_code};
use crate::objects::pinned::pinned;
use crate::objects::root_object::qobject::ZgandaRoot;
use crate::objects::session;
use crate::objects::start_failure::{self, NotStarted, code_of};
use crate::objects::window_object::qobject::ZgandaWindow;
use crate::open::log_folder_of;

// The message list hands the runtime each request whole, so what a list asks for at once must fit
// in one read of the store. The shell does not depend on the store, and sees its bound here alone.
const _: () = assert!(
    ASKED_MOST.get() <= bounds::READ_MOST,
    "a list asks for no more rows at once than one read returns"
);

/// A new directory, removed with what it holds when the value is dropped.
#[derive(Debug)]
struct TestDirectory(PathBuf);

impl TestDirectory {
    /// Creates the directory under the system's temporary one, with a name nothing there has.
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        loop {
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = env::temp_dir().join(format!("zganda-shell-{}-{number}", process::id()));
            match DirBuilder::new().create(&path) {
                Ok(()) => return Self(path),
                // A process of the same number left it behind.
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => unreachable!("a test can write to {}: {error}", path.display()),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        // The system clears its temporary directory of what could not be removed.
        fs::remove_dir_all(&self.0).unwrap_or_default();
    }
}

/// A running program on a store of its own. Dropping it stops the program and removes the store.
#[derive(Debug)]
pub struct TestProgram {
    // Dropped before the directory: the store is closed before its files are removed.
    runtime: Runtime,
    /// The program's own directory, removed with it; `None` on the kept store, which stays.
    directory: Option<TestDirectory>,
    /// The hold on the kept store, when the program runs on it.
    _kept: Option<KeptStore>,
}

impl TestProgram {
    /// Starts on a store with no account, and leaves the session for the next root object.
    #[must_use]
    pub fn empty() -> Self {
        Self::on(TestDirectory::new())
    }

    /// Starts on the kept store of a million messages, which is filled first unless an earlier run
    /// left it whole, and leaves the session for the next root object. The store stays when the
    /// value goes.
    ///
    /// # Panics
    ///
    /// When the store cannot be made or the program cannot be started.
    #[must_use]
    pub fn million() -> Self {
        let kept = million_store();
        let path = kept.directory().to_owned();
        Self::start_on(&path, None, Some(kept))
    }

    /// Starts on a store whose inbox cannot be looked up, with a folder of log files, and leaves the
    /// session for the next root object.
    ///
    /// # Panics
    ///
    /// When the store cannot be made or the program cannot be started.
    #[must_use]
    pub fn with_a_failed_request() -> Self {
        let directory = Self::new_store(|writer| fill(writer, 1, 0));
        damage_name_index(directory.path());
        make_log_folder(directory.path());
        Self::on(directory)
    }

    /// Starts on a store [`fill`] filled, and leaves the session for the next root object.
    ///
    /// # Panics
    ///
    /// When the store cannot be made or the program cannot be started.
    #[must_use]
    pub fn filled(mailboxes: u32, messages: u32) -> Self {
        Self::on(Self::new_store(|writer| fill(writer, mailboxes, messages)))
    }

    /// [`filled`](Self::filled), with a folder of log files.
    ///
    /// # Panics
    ///
    /// As [`filled`](Self::filled) does.
    #[must_use]
    pub fn with_a_log_folder(mailboxes: u32, messages: u32) -> Self {
        let directory = Self::new_store(|writer| fill(writer, mailboxes, messages));
        make_log_folder(directory.path());
        Self::on(directory)
    }

    /// [`filled`](Self::filled), with every message in the first mailbox.
    ///
    /// # Panics
    ///
    /// As [`filled`](Self::filled) does.
    #[must_use]
    pub fn with_a_full_inbox(mailboxes: u32, messages: u32) -> Self {
        let first = Id::from_raw(1).expect("one is not zero");
        Self::on(Self::new_store(|writer| {
            fill_placed(writer, mailboxes, messages, |_number| first);
        }))
    }

    /// A new directory holding a store `fill_it` filled.
    fn new_store(fill_it: impl FnOnce(&Writer)) -> TestDirectory {
        let directory = TestDirectory::new();
        let (store, _opened) =
            Store::open(directory.path()).expect("a store opens in a new directory");
        fill_it(&store.writer());
        store.close().expect("a store just filled closes");
        directory
    }

    fn on(directory: TestDirectory) -> Self {
        let path = directory.path().to_owned();
        Self::start_on(&path, Some(directory), None)
    }

    fn start_on(path: &Path, directory: Option<TestDirectory>, kept: Option<KeptStore>) -> Self {
        let (runtime, waiting) =
            session::start(path).expect("the program starts on a test's store");
        session::put(waiting);
        Self {
            runtime,
            directory,
            _kept: kept,
        }
    }

    /// Makes the folder of log files, which a program started on a test's own store has none of.
    ///
    /// # Panics
    ///
    /// When the program runs on the kept store.
    pub fn make_log_folder(&self) {
        let directory = self
            .directory
            .as_ref()
            .expect("the program runs on a store of its own");
        make_log_folder(directory.path());
    }

    /// The program's handle.
    #[must_use]
    pub fn handle(&self) -> Handle {
        self.runtime.handle()
    }

    /// Stops the program as the shipped one stops, and returns whether it did within `bound`.
    #[must_use]
    pub fn stop_within(self, bound: Duration) -> bool {
        let Self {
            runtime,
            directory: _removed_last,
            _kept: _released_last,
        } = self;
        session::stop(runtime, bound)
    }
}

/// Overwrites, in the store in `directory`, the index that gives mailboxes in the order of their
/// names, which nothing reads while the store opens, and which the lookup of the inbox reads.
fn damage_name_index(directory: &Path) {
    /// The store's page size.
    const PAGE: usize = 4096;
    let inbox = rows::mailbox(Id::from_raw(1).expect("one is not zero"), None);
    let name = inbox.name().as_str().as_bytes();
    let path = directory.join("zganda.sqlite3");
    let mut bytes = fs::read(&path).expect("the store's file can be read");
    let mut damaged = 0_u32;
    for page in bytes.chunks_mut(PAGE) {
        let holds = |text: &[u8]| page.windows(text.len()).any(|part| part == text);
        // The mailbox's own row holds its role too, and the index its name alone.
        if holds(name) && !holds(b"inbox") {
            page.fill(0xFF);
            damaged = damaged.saturating_add(1);
        }
    }
    assert!(damaged > 0, "a page holds the inbox's name alone");
    fs::write(&path, bytes).expect("the store's file can be written");
}

/// Makes the folder of log files of the program whose data is in `data`.
fn make_log_folder(data: &Path) {
    fs::create_dir_all(log::directory(data)).expect("a test can write to its directory");
}

/// Applies `changes` to the objects of `root`, as a drain does.
pub fn apply_changes(root: Pin<&mut ZgandaRoot>, changes: Vec<Change>) {
    apply(root, changes);
}

/// Attaches Qt's model tester to the model of windows, for as long as the model lives.
pub fn test_windows_model(root: &ZgandaRoot) {
    // SAFETY: the root owns the model and outlives this call, and no other reference is used.
    attach_tester(unsafe { pinned(root.windows_model()) });
}

/// Attaches Qt's model tester to both lists of `window`, for as long as the window lives.
pub fn test_item_models(window: &ZgandaWindow) {
    // SAFETY: the window owns both models and outlives this call, and no other reference to either
    // is used.
    let (tree, list) = unsafe {
        (
            pinned(window.mailboxes_model()),
            pinned(window.messages_model()),
        )
    };
    attach_tester(tree);
    attach_tester(list);
}

/// The Rust side of `TestSession`.
#[derive(Debug, Default)]
pub struct QmlSession {
    /// The views thread, while a test holds it. Dropped before the program, whose stop waits
    /// for it.
    held: Option<Stalled>,
    /// The changes being played. Dropped before the program, whose store it writes to.
    playing: Option<Playing>,
    /// The program, once started.
    program: Option<TestProgram>,
    /// The data directory of a program that could not start, removed with this.
    not_started: Option<TestDirectory>,
    /// What the store holds.
    stored: Stored,
}

/// The numbers of what a session's store holds. They are left empty for the store of a million
/// messages, which only [`Playing`] changes.
#[derive(Debug, Default)]
struct Stored {
    mailboxes: BTreeSet<u32>,
    /// How many mailboxes the messages are spread among, those since removed included: 1 when they
    /// are all in the first.
    spread: u32,
    /// How many mailboxes the store started with.
    started_with: u32,
    messages: BTreeSet<u32>,
    /// The highest number a message has had.
    numbered: u32,
    /// The directory of the kept store of a million messages, when the program runs on it.
    kept: Option<PathBuf>,
}

/// How many unread messages [`Playing`] turns read and back, every fourth from the fourth.
const FLIPPED: u32 = 10;

/// Further changes committed to the store of a million messages, on a thread of their own, until
/// the value is dropped. Each is put back by the next but one: a message is added and removed, and
/// a keyword set and cleared.
#[derive(Debug)]
struct Playing {
    stop: Arc<AtomicBool>,
    /// `None` once joined.
    thread: Option<JoinHandle<()>>,
    /// The kept store, marked as changed while this runs.
    directory: PathBuf,
}

impl Playing {
    /// Commits `per_second` changes a second through `writer`, into the kept store in `directory`.
    fn start(writer: Writer, directory: PathBuf, per_second: u32) -> Self {
        mark_changed(&directory);
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let thread = thread::spawn(move || play_until(&writer, per_second, &stopped));
        Self {
            stop,
            thread: Some(thread),
            directory,
        }
    }
}

impl Drop for Playing {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let Some(thread) = self.thread.take() else {
            return;
        };
        thread.join().expect("a panic ends the program");
        mark_whole(&self.directory);
    }
}

/// Commits one change in each `1 / per_second` seconds until `stop`, then puts back what is left.
fn play_until(writer: &Writer, per_second: u32, stop: &AtomicBool) {
    /// Tells one program's added messages from another's in the same store.
    static ADDED: AtomicU64 = AtomicU64::new(0);
    let began = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let pause = Duration::from_secs(1)
        .checked_div(per_second)
        .expect("a rate of changes is above zero");
    let mut round = 0_u32;
    let mut next = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let reference = format!(
            "play-{}-{began}-{}",
            process::id(),
            ADDED.fetch_add(1, Ordering::Relaxed)
        );
        let flipped = round
            .checked_rem(FLIPPED)
            .expect("some messages are flipped")
            .saturating_add(1)
            .saturating_mul(4);
        let mut added = None;
        let mut read = false;
        for step in 0..4_u32 {
            next = next.checked_add(pause).expect("a test ends long before");
            thread::sleep(next.saturating_duration_since(Instant::now()));
            if stop.load(Ordering::Relaxed) {
                break;
            }
            match step {
                0 => added = Some(add_passing_message(writer, &reference)),
                1 => {
                    set_seen_in_first(writer, flipped, true);
                    read = true;
                }
                2 => {
                    if let Some(message) = added.take() {
                        discard_message(writer, message);
                    }
                }
                _ => {
                    set_seen_in_first(writer, flipped, false);
                    read = false;
                }
            }
        }
        if let Some(message) = added {
            discard_message(writer, message);
        }
        if read {
            set_seen_in_first(writer, flipped, false);
        }
        round = round.wrapping_add(1);
    }
}

impl Stored {
    /// What a store just filled holds: `mailboxes` mailboxes and `messages` messages, spread among
    /// the first `spread` of them.
    fn new(mailboxes: u32, spread: u32, messages: u32) -> Self {
        Self {
            mailboxes: (1..=mailboxes).collect(),
            spread,
            started_with: mailboxes,
            messages: (1..=messages).collect(),
            numbered: messages,
            kept: None,
        }
    }
}

/// More mailboxes than a list that holds all its rows may have.
fn too_many_mailboxes() -> u32 {
    u32::try_from(EAGER_ROWS_MOST.saturating_add(1)).expect("the bound is far below u32")
}

/// A number from QML as a count; a negative one is none.
fn count(number: i32) -> u32 {
    u32::try_from(number).unwrap_or(0)
}

/// Every failure of a view.
const fn view_failures() -> [ViewFailure; 5] {
    every!(ViewFailure: TooManyRows, TooManyHeld, TooManyViews, Store, Closed)
}

impl qobject::TestSession {
    /// Starts on a store with so many mailboxes and messages.
    pub fn start(self: Pin<&mut Self>, mailboxes: i32, messages: i32) {
        self.start_filled(count(mailboxes), count(messages));
    }

    /// Starts on a store with so many mailboxes and messages, every message in the first mailbox.
    pub fn start_inbox(mut self: Pin<&mut Self>, mailboxes: i32, messages: i32) {
        let (mailbox_count, message_count) = (count(mailboxes), count(messages));
        self.as_mut().stop();
        let mut session = self.rust_mut();
        session.program = Some(TestProgram::with_a_full_inbox(mailbox_count, message_count));
        session.stored = Stored::new(mailbox_count, 1, message_count);
    }

    /// Starts on the kept store of a million messages.
    pub fn start_million(mut self: Pin<&mut Self>) {
        self.as_mut().stop();
        let mut session = self.rust_mut();
        session.program = Some(TestProgram::million());
        session.stored = Stored {
            kept: Some(million_directory()),
            ..Stored::default()
        };
    }

    /// Commits changes to the store of a million messages, `per_second` of them a second, until
    /// [`pause`](Self::pause).
    ///
    /// # Panics
    ///
    /// When the program does not run on that store, or `per_second` is not above zero.
    pub fn play(self: Pin<&mut Self>, per_second: i32) {
        let writer = self.writer();
        let mut session = self.rust_mut();
        drop(session.playing.take());
        let directory = session
            .stored
            .kept
            .clone()
            .expect("the store of a million messages is played on");
        let rate = count(per_second);
        assert!(rate > 0, "a rate of changes is above zero");
        session.playing = Some(Playing::start(writer, directory, rate));
    }

    /// Stops the changes of [`play`](Self::play), once the store holds what it held before them.
    pub fn pause(self: Pin<&mut Self>) {
        drop(self.rust_mut().playing.take());
    }

    /// Starts on a store with more mailboxes than the tree may hold, and a few messages.
    pub fn start_with_too_many_mailboxes(self: Pin<&mut Self>) {
        self.start_filled(too_many_mailboxes(), 10);
    }

    fn start_filled(mut self: Pin<&mut Self>, mailboxes: u32, messages: u32) {
        self.as_mut().stop();
        let mut session = self.rust_mut();
        session.program = Some(TestProgram::filled(mailboxes, messages));
        session.stored = Stored::new(mailboxes, mailboxes, messages);
    }

    /// Starts on a store with so many mailboxes and messages and a folder of log files.
    pub fn start_with_log_folder(mut self: Pin<&mut Self>, mailboxes: i32, messages: i32) {
        let (mailbox_count, message_count) = (count(mailboxes), count(messages));
        self.as_mut().stop();
        let mut session = self.rust_mut();
        session.program = Some(TestProgram::with_a_log_folder(mailbox_count, message_count));
        session.stored = Stored::new(mailbox_count, mailbox_count, message_count);
    }

    /// The name of the code of each failure of a pane.
    #[must_use]
    pub fn view_code_names(&self) -> QStringList {
        view_failures()
            .into_iter()
            .map(|failure| QString::from(failure.name()))
            .collect()
    }

    /// The name of the code of each notice, in the order of QML's numbers for them.
    #[must_use]
    pub fn notice_code_names(&self) -> QStringList {
        let mut notices = every!(Notice: LogFolderNotOpened);
        notices.sort_by_key(|&notice| notice_code(notice).repr);
        notices
            .into_iter()
            .map(|notice| QString::from(notice.name()))
            .collect()
    }

    /// Refuses each folder asked for from now on, or takes it again.
    pub fn refuse_folders(&self, refused: bool) {
        if refused {
            opener::refuse();
        } else {
            opener::accept();
        }
    }

    /// Fails a view of `window` for the reason `failure`.
    ///
    /// # Safety
    ///
    /// `window` points to a window of the program, on the GUI thread.
    ///
    /// # Panics
    ///
    /// When `failure` is no failure of a view, or the pane has no view.
    pub unsafe fn fail_view(&self, window: *mut ZgandaWindow, tree: bool, failure: i32) {
        let named = view_failures()
            .into_iter()
            .find(|&known| failure_code(Some(known)).repr == failure)
            .expect("the number is one of a failed view");
        // SAFETY: the caller's window is alive, and QML hands it over on the thread it lives on.
        let shown = unsafe { window.as_ref() }.expect("QML hands over a window");
        shown.fail_view(tree, named);
    }

    /// Starts on a store with no account.
    pub fn start_empty(mut self: Pin<&mut Self>) {
        self.as_mut().stop();
        self.rust_mut().program = Some(TestProgram::empty());
    }

    /// Starts on a store whose inbox cannot be looked up.
    pub fn start_with_a_failed_request(mut self: Pin<&mut Self>) {
        self.as_mut().stop();
        self.rust_mut().program = Some(TestProgram::with_a_failed_request());
    }

    /// Leaves the failure `code` for the next `ZgandaStartFailure`.
    ///
    /// # Panics
    ///
    /// When `code` is no failure of `ZgandaRoot`'s.
    pub fn start_failed(mut self: Pin<&mut Self>, code: i32) {
        self.as_mut().stop();
        let failure = [
            StartFailure::Data,
            StartFailure::AlreadyRunning,
            StartFailure::TooNew,
            StartFailure::NotUsable,
            StartFailure::NoDataDirectory,
            StartFailure::Thread,
        ]
        .into_iter()
        .find(|&failure| code_of(failure).repr == code)
        .expect("the code is one of a start-up that failed");
        let data = (failure != StartFailure::NoDataDirectory).then(TestDirectory::new);
        if let Some(directory) = &data {
            make_log_folder(directory.path());
        }
        start_failure::put(NotStarted {
            failure,
            log_folder: data
                .as_ref()
                .and_then(|directory| log_folder_of(directory.path())),
        });
        self.rust_mut().not_started = data;
    }

    /// The folders the program was asked to open since the last call.
    #[must_use]
    pub fn take_opened_folders(&self) -> QStringList {
        opener::take()
            .iter()
            .filter_map(QUrl::to_local_file)
            .collect()
    }

    /// Asks for one more window, if the program runs.
    pub fn request_window(&self) {
        if let Some(program) = &self.program {
            program.handle().send(Event::WindowRequested);
        }
    }

    /// Commits the message numbered `message` as read.
    ///
    /// # Panics
    ///
    /// When no program runs, the program runs on the kept store, or the store does not hold the
    /// message.
    pub fn mark_seen(&self, message: i32) {
        let number = count(message);
        assert!(
            self.stored.messages.contains(&number),
            "the store holds message {number}"
        );
        mark_seen(&self.own_writer(), self.stored.spread, [number]);
    }

    /// Commits one more mailbox.
    ///
    /// # Panics
    ///
    /// When no program runs, the program runs on the kept store, or the store refuses the mailbox.
    pub fn add_mailbox(mut self: Pin<&mut Self>) {
        let writer = self.own_writer();
        let mut session = self.as_mut().rust_mut();
        let number = session.stored.started_with.saturating_add(1);
        add_mailbox(&writer, number);
        assert!(
            session.stored.mailboxes.insert(number),
            "one mailbox is added after a start"
        );
    }

    /// Commits `added` more messages.
    pub fn add_messages(mut self: Pin<&mut Self>, added: i32) {
        let writer = self.own_writer();
        let mut session = self.as_mut().rust_mut();
        let first = session.stored.numbered.saturating_add(1);
        let last = session.stored.numbered.saturating_add(count(added));
        add_messages(&writer, session.stored.spread, first..=last);
        session.stored.messages.extend(first..=last);
        session.stored.numbered = last;
    }

    /// Removes the `removed` messages numbered last.
    pub fn remove_messages(mut self: Pin<&mut Self>, removed: i32) {
        let writer = self.own_writer();
        let mut session = self.as_mut().rust_mut();
        let numbers: Vec<u32> = (0..count(removed))
            .map_while(|_| session.stored.messages.pop_last())
            .collect();
        remove_messages(&writer, numbers);
    }

    /// Commits the mailbox numbered `mailbox` under the name `name`.
    ///
    /// # Panics
    ///
    /// When no program runs, the program runs on the kept store, the store does not hold the
    /// mailbox, or `name` is not a mailbox's name.
    pub fn rename_mailbox(&self, mailbox: i32, name: &QString) {
        let number = count(mailbox);
        assert!(
            self.stored.mailboxes.contains(&number),
            "the store holds mailbox {number}"
        );
        rename_mailbox(&self.own_writer(), number, &name.to_string());
    }

    /// Removes the mailbox at the row `row` of a tree with every row expanded, its messages
    /// first: the store refuses to remove a mailbox that a message still names.
    ///
    /// # Panics
    ///
    /// When no program runs, the tree has no such row, or the store refuses the removal.
    pub fn remove_mailbox(mut self: Pin<&mut Self>, row: i32) {
        let writer = self.own_writer();
        let mut session = self.as_mut().rust_mut();
        let mailbox = usize::try_from(row)
            .ok()
            .and_then(|at| mailbox_at_row(at, &session.stored.mailboxes))
            .expect("the tree has the row");
        let spread = session.stored.spread;
        let held: Vec<u32> = session
            .stored
            .messages
            .iter()
            .copied()
            .filter(|&number| mailbox_of(number, spread).get().get() == u64::from(mailbox))
            .collect();
        remove_messages(&writer, held.iter().copied());
        remove_mailbox(&writer, mailbox);
        session
            .stored
            .messages
            .retain(|number| !held.contains(number));
        let _: bool = session.stored.mailboxes.remove(&mailbox);
    }

    /// Holds the store's views thread, so that it answers nothing.
    pub fn hold_views(mut self: Pin<&mut Self>) {
        let held = self.program().handle().stall();
        self.as_mut().rust_mut().held = Some(held);
    }

    /// Lets the views thread go on.
    pub fn release_views(self: Pin<&mut Self>) {
        drop(self.rust_mut().held.take());
    }

    /// Asks for rows of a view nothing has open until the store refuses: its views' queue is then
    /// full, as other lists' requests could make it.
    ///
    /// # Panics
    ///
    /// When the store takes more requests than its queue holds, as it does unless the views are
    /// held.
    pub fn fill_views_queue(&self) {
        let handle = self.program().handle();
        let view =
            Id::<ViewDefinition>::from_raw(u64::MAX).expect("the largest number is not zero");
        let refused = (0..=bounds::VIEWS_QUEUE).any(|_| {
            let none = RowIds::new(Vec::new()).expect("no identifier is within the bound");
            handle.rows(view, none).is_err()
        });
        assert!(refused, "the views' queue has a bound");
    }

    /// Stops the program, if it runs.
    pub fn stop(self: Pin<&mut Self>) {
        let mut session = self.rust_mut();
        drop(session.held.take());
        drop(session.playing.take());
        drop(session.program.take());
        drop(session.not_started.take());
        session.stored = Stored::default();
    }

    /// The program, which the test has started.
    fn program(&self) -> &TestProgram {
        self.program
            .as_ref()
            .expect("the test has started the program")
    }

    /// The store's writer, for a change that is not put back: never that of the kept store.
    fn own_writer(&self) -> Writer {
        assert!(
            self.stored.kept.is_none(),
            "only `play` changes the kept store, which it puts back"
        );
        self.writer()
    }

    /// The store's writer.
    fn writer(&self) -> Writer {
        self.program().handle().writer()
    }
}
