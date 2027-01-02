// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The objects the window's QML is bound to, each on a program that runs on a store of its own.
//!
//! What the store holds reaches the properties, the windows and their lists, and a value that is not
//! another emits no signal.

use core::num::NonZeroU64;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use cxx::UniquePtr;
use cxx_qt_lib::{ItemDataRole, QModelIndex, QObjectMutPtr, QString, QUrl};
use libtest_mimic::Trial;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::registry::Registry;
use zganda_app::{
    Change, Event, Folder, Pane, Phase, RequestFailure, Selected, StartFailure, ViewFailure,
    WindowChange, WindowId,
};
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_runtime::log;
use zganda_shell::model::roles::Role;
use zganda_shell::objects::root_object::qobject::{
    Phase as PhaseCode, StartFailure as StartFailureCode, ZgandaRoot, root_new,
};
use zganda_shell::objects::start_failure::{self, NotStarted};
use zganda_shell::objects::start_failure_object::qobject::start_failure_new;
use zganda_shell::objects::window_object::qobject::{Failure, ZgandaWindow};
use zganda_shell::open;
use zganda_shell::testing::app::TestApplication;
use zganda_shell::testing::fill::{extend, mailbox_of};
use zganda_shell::testing::opener;
use zganda_shell::testing::session::{
    TestProgram, apply_changes, test_item_models, test_windows_model,
};
use zganda_shell::testing::spy::ChangeSpy;

/// The trials of the objects.
pub fn trials() -> Vec<Trial> {
    vec![
        super::trial(
            "shell::the_phase_becomes_ready_and_a_window_appears",
            the_phase_becomes_ready_and_a_window_appears,
        ),
        super::trial("shell::tester::the_windows_model", the_windows_model),
        super::trial(
            "shell::tester::the_item_models_fed_by_the_store",
            the_item_models_fed_by_the_store,
        ),
        super::trial(
            "shell::signals::a_change_list_applied_twice_emits_each_signal_once",
            a_change_list_applied_twice_emits_each_signal_once,
        ),
        super::trial(
            "shell::signals::an_equal_failure_emits_nothing",
            an_equal_failure_emits_nothing,
        ),
        super::trial(
            "shell::a_message_pane_that_failed_recovers_with_a_new_view",
            a_message_pane_that_failed_recovers_with_a_new_view,
        ),
        super::trial(
            "shell::a_second_window_shows_its_own_lists",
            a_second_window_shows_its_own_lists,
        ),
        super::trial(
            "shell::a_switch_empties_the_list_and_fills_it_from_the_new_view",
            a_switch_empties_the_list_and_fills_it_from_the_new_view,
        ),
        super::trial(
            "shell::an_empty_store_has_no_window",
            an_empty_store_has_no_window,
        ),
        super::trial(
            "shell::a_failed_request_gives_its_code_and_the_log_folder",
            a_failed_request_gives_its_code_and_the_log_folder,
        ),
        super::trial(
            "shell::a_start_that_failed_gives_its_code_and_opens_the_log_folder",
            a_start_that_failed_gives_its_code_and_opens_the_log_folder,
        ),
        super::trial(
            "shell::a_folder_of_any_name_is_opened_by_its_url",
            a_folder_of_any_name_is_opened_by_its_url,
        ),
        super::trial(
            "shell::an_opened_folder_sends_nothing",
            an_opened_folder_sends_nothing,
        ),
        super::trial(
            "shell::a_refused_folder_sends_the_event_and_logs_one_line",
            a_refused_folder_sends_the_event_and_logs_one_line,
        ),
        super::trial(
            "shell::a_path_that_is_no_folder_is_refused",
            a_path_that_is_no_folder_is_refused,
        ),
        super::trial(
            "shell::a_start_with_no_log_folder_opens_none",
            a_start_with_no_log_folder_opens_none,
        ),
        super::trial(
            "shell::a_store_that_does_not_close_is_not_waited_for",
            a_store_that_does_not_close_is_not_waited_for,
        ),
    ]
}

/// How long a trial waits for the program's other threads: far longer than they take.
const PATIENCE: Duration = Duration::from_secs(4);

/// How long a trial sleeps between two looks at the objects.
const PAUSE: Duration = Duration::from_millis(1);

/// Delivers what the program's threads send until `reached` is true.
fn until(application: &TestApplication, what: &str, mut reached: impl FnMut() -> bool) {
    let started = Instant::now();
    loop {
        application.process_posted();
        if reached() {
            return;
        }
        assert!(started.elapsed() < PATIENCE, "waited too long until {what}");
        thread::sleep(PAUSE);
    }
}

/// How many windows `root` has.
fn windows(root: &ZgandaRoot) -> i32 {
    root.window_list().row_count(&QModelIndex::default())
}

/// The window at the row `row`.
fn window(root: &ZgandaRoot, row: usize) -> &ZgandaWindow {
    root.window_list()
        .window_at(row)
        .expect("the trial waited for the window")
}

/// The mailboxes the window's tree shows.
fn mailboxes(shown: &ZgandaWindow) -> Vec<Id<Mailbox>> {
    shown
        .mailbox_tree()
        .rows()
        .iter()
        .map(|row| row.id)
        .collect()
}

/// The messages the window's list has a row for.
fn messages(shown: &ZgandaWindow) -> Vec<Id<Message>> {
    shown.message_list().row_ids()
}

/// How many of the first `total` messages a filled store has in the mailbox `mailbox`.
fn held(mailbox: Id<Mailbox>, all: u32, total: u32) -> usize {
    (1..=total)
        .filter(|&number| mailbox_of(number, all) == mailbox)
        .count()
}

/// The identifier the core gives the first window.
const fn first_window() -> WindowId {
    WindowId::new(NonZeroU64::MIN)
}

/// A root on a store with `all` mailboxes and `total` messages, once its first window shows every
/// mailbox and the messages of the first one.
fn shown_root(
    application: &TestApplication,
    all: u32,
    total: u32,
) -> (TestProgram, UniquePtr<ZgandaRoot>) {
    let program = TestProgram::filled(all, total);
    let root = root_new();
    let inbox = held(mailbox_of(1, 1), all, total);
    until(application, "the first window shows its lists", || {
        root.window_list().window_at(0).is_some_and(|shown| {
            mailboxes(shown).len() == rows_of(all) && messages(shown).len() == inbox
        })
    });
    (program, root)
}

/// A number of mailboxes as a number of rows.
fn rows_of(all: u32) -> usize {
    usize::try_from(all).expect("a trial has few mailboxes")
}

fn the_phase_becomes_ready_and_a_window_appears() {
    let application = TestApplication::start();
    let _program = TestProgram::filled(3, 10);
    let root = root_new();
    until(&application, "a window appears", || windows(&root) == 1_i32);
    assert!(*root.phase() == PhaseCode::Ready, "the phase is ready");
    let first = root.window_list().index(0, 0, &QModelIndex::default());
    let object = root
        .window_list()
        .data(&first, ItemDataRole::UserRole.repr)
        .value::<QObjectMutPtr>()
        .expect("the role holds an object");
    assert!(!object.as_ptr().is_null(), "the window's object is there");
}

fn the_windows_model() {
    let application = TestApplication::start();
    let (program, root) = shown_root(&application, 3, 10);
    test_windows_model(&root);
    program.handle().send(Event::WindowRequested);
    until(&application, "a second window appears", || {
        windows(&root) == 2_i32
    });
    window(&root, 0).close();
    until(&application, "the first window is gone", || {
        windows(&root) == 1_i32
    });
    window(&root, 0).close();
    until(&application, "the second window is gone", || {
        windows(&root) == 0_i32
    });
}

fn the_item_models_fed_by_the_store() {
    let application = TestApplication::start();
    let (program, root) = shown_root(&application, 3, 50);
    let shown = window(&root, 0);
    test_item_models(shown);
    extend(&program.handle().writer(), 5, 400);
    until(&application, "the lists follow the store", || {
        mailboxes(shown).len() == 5 && messages(shown).len() == held(mailbox_of(1, 1), 5, 400)
    });
    for row in [1_i32, 2_i32, 0_i32] {
        let chosen = shown
            .mailbox_tree()
            .mailbox_at(row)
            .expect("the tree has the row");
        shown.select_mailbox(row);
        until(&application, "the list shows the chosen mailbox", || {
            messages(shown).len() == held(chosen, 5, 400)
        });
    }
}

/// The phase `phase`, and the first window's mailbox pane on the view it has with `failure`.
fn phase_and_failure(phase: Phase, failure: Option<ViewFailure>) -> Vec<Change> {
    let pane = Pane {
        // The core numbers the views it opens from one, and a window's mailboxes come first.
        view: Id::from_raw(1).expect("one is an identifier"),
        failure,
    };
    vec![
        Change::Phase(phase),
        Change::Window(first_window(), WindowChange::Mailboxes(pane)),
    ]
}

fn a_change_list_applied_twice_emits_each_signal_once() {
    let application = TestApplication::start();
    let (_program, mut root) = shown_root(&application, 3, 10);
    let mut phase = ChangeSpy::on(&*root, c"2phaseChanged()");
    let mut code = ChangeSpy::on(&*root, c"2failureCodeChanged()");
    let mut name = ChangeSpy::on(&*root, c"2failureNameChanged()");
    let mut failure = ChangeSpy::on(window(&root, 0), c"2mailboxesFailureChanged()");
    for _round in 0_u8..2 {
        apply_changes(
            root.pin_mut(),
            phase_and_failure(
                Phase::Failed(RequestFailure::Store),
                Some(ViewFailure::TooManyRows),
            ),
        );
    }
    assert_eq!(phase.take(), 1, "the phase changed once");
    assert_eq!(code.take(), 1, "the code changed once");
    assert_eq!(name.take(), 1, "the code's name changed once");
    assert_eq!(failure.take(), 1, "the failure changed once");
    assert!(
        *root.phase() == PhaseCode::Failed,
        "the phase is the new one"
    );
    assert!(
        *window(&root, 0).mailboxes_failure() == Failure::TooManyRows,
        "the failure is the new one"
    );
    assert_eq!(
        mailboxes(window(&root, 0)).len(),
        3,
        "a pane whose view is the same keeps its rows"
    );
}

fn an_equal_failure_emits_nothing() {
    let application = TestApplication::start();
    let (_program, mut root) = shown_root(&application, 3, 10);
    let mut phase = ChangeSpy::on(&*root, c"2phaseChanged()");
    let mut failure = ChangeSpy::on(window(&root, 0), c"2mailboxesFailureChanged()");
    apply_changes(root.pin_mut(), phase_and_failure(Phase::Ready, None));
    assert_eq!(phase.take(), 0, "the phase is what it was");
    assert_eq!(failure.take(), 0, "the failure is what it was");
}

fn a_message_pane_that_failed_recovers_with_a_new_view() {
    let application = TestApplication::start();
    let (_program, mut root) = shown_root(&application, 3, 10);
    let mut failure = ChangeSpy::on(window(&root, 0), c"2messagesFailureChanged()");
    let before = messages(window(&root, 0));
    let inbox = window(&root, 0)
        .mailbox_tree()
        .mailbox_at(0)
        .expect("the tree has a first row");
    let failed = Selected {
        mailbox: inbox,
        messages: Pane {
            // The core numbers the views it opens from one: the mailboxes, then the messages.
            view: Id::from_raw(2).expect("two is an identifier"),
            failure: Some(ViewFailure::Store),
        },
    };
    apply_changes(
        root.pin_mut(),
        vec![Change::Window(
            first_window(),
            WindowChange::Selected(Some(failed)),
        )],
    );
    assert!(
        *window(&root, 0).messages_failure() == Failure::Store,
        "the pane says why it failed"
    );
    assert_eq!(
        messages(window(&root, 0)),
        before,
        "a pane whose view is the same keeps its rows"
    );
    let shown = window(&root, 0);
    let chosen = shown
        .mailbox_tree()
        .mailbox_at(1)
        .expect("the tree has a second row");
    shown.select_mailbox(1);
    until(&application, "the list shows the chosen mailbox", || {
        messages(shown).len() == held(chosen, 3, 10)
    });
    assert!(
        *shown.messages_failure() == Failure::NoFailure,
        "a new view has not failed"
    );
    assert!(
        messages(shown).iter().all(|id| !before.contains(id)),
        "the rows are the new view's"
    );
    assert_eq!(failure.take(), 2, "the failure came and went");
}

fn a_second_window_shows_its_own_lists() {
    let application = TestApplication::start();
    let (program, root) = shown_root(&application, 4, 40);
    program.handle().send(Event::WindowRequested);
    until(&application, "the second window shows its lists", || {
        windows(&root) == 2_i32
            && mailboxes(window(&root, 1)).len() == 4
            && messages(window(&root, 1)).len() == held(mailbox_of(1, 1), 4, 40)
    });
    assert_eq!(
        mailboxes(window(&root, 0)),
        mailboxes(window(&root, 1)),
        "both trees show the account's mailboxes"
    );
    let second = window(&root, 1);
    let chosen = second
        .mailbox_tree()
        .mailbox_at(1)
        .expect("the tree has a second row");
    second.select_mailbox(1);
    until(&application, "the second window shows the mailbox", || {
        messages(second).len() == held(chosen, 4, 40)
    });
    assert_eq!(
        messages(window(&root, 0)).len(),
        held(mailbox_of(1, 1), 4, 40),
        "the first window still shows its own"
    );
}

fn a_switch_empties_the_list_and_fills_it_from_the_new_view() {
    let (all, total) = (3, 1200);
    let application = TestApplication::start();
    let (_program, root) = shown_root(&application, all, total);
    let shown = window(&root, 0);
    let old = messages(shown);
    let chosen = shown
        .mailbox_tree()
        .mailbox_at(1)
        .expect("the tree has a second row");
    let expected = held(chosen, all, total);
    // A row far from those the view has sent, so the list asks the store for it.
    let last = i32::try_from(old.len().saturating_sub(1)).expect("the list is short");
    let far = shown.message_list().index(last, 0, &QModelIndex::default());
    assert_eq!(
        shown
            .message_list()
            .data(&far, Role::Loaded.qt())
            .value::<bool>(),
        Some(false),
        "the list has to ask for the row"
    );
    shown.select_mailbox(1);
    until(&application, "the list shows the chosen mailbox", || {
        let now = messages(shown);
        assert!(
            now.is_empty() || now == old || now.len() == expected,
            "the list shows one mailbox or none, and not {} rows",
            now.len()
        );
        now.len() == expected
    });
    // Time for an answer to the old request to arrive, if it still could.
    let switched = Instant::now();
    until(&application, "a late answer had its chance", || {
        switched.elapsed() >= Duration::from_millis(50)
    });
    let now = messages(shown);
    assert_eq!(now.len(), expected, "the list keeps the chosen mailbox");
    assert!(
        now.iter().all(|id| !old.contains(id)),
        "no row is of the mailbox before"
    );
}

fn an_empty_store_has_no_window() {
    let application = TestApplication::start();
    let _program = TestProgram::empty();
    let root = root_new();
    until(&application, "start-up ends", || {
        *root.phase() != PhaseCode::Starting
    });
    assert!(*root.phase() == PhaseCode::NoAccount, "there is no account");
    assert_eq!(windows(&root), 0_i32, "there is no window");
}

/// The root gives the code, its name and the folder of the log files, and opens that folder alone.
fn a_failed_request_gives_its_code_and_the_log_folder() {
    let application = TestApplication::start();
    let _program = TestProgram::with_a_failed_request();
    let root = root_new();
    assert!(
        *root.failure_code() == StartFailureCode::NoFailure && root.failure_name().is_empty(),
        "nothing failed yet"
    );
    until(&application, "start-up fails", || {
        *root.phase() == PhaseCode::Failed
    });
    assert!(
        *root.failure_code() == StartFailureCode::Data,
        "the code is that of data that cannot be read"
    );
    assert_eq!(
        root.failure_name().to_string(),
        "DataUnreadable",
        "the name is the code's"
    );
    let folder = root.log_folder();
    assert!(folder.to_string().ends_with("/log"), "{folder}");
    assert!(opener::take().is_empty(), "nothing is opened unasked");
    root.open_log_folder();
    let mut opened = Vec::new();
    until(&application, "the core has the folder opened", || {
        opened.extend(opener::take());
        !opened.is_empty()
    });
    assert_eq!(
        opened,
        [QUrl::from_local_file(&folder)],
        "the folder is opened once"
    );
}

/// What `open::requested` sends the core for the folder at `path` in `window`, and the lines the
/// log file is given for it.
fn asked_for(window: Option<WindowId>, path: &Path) -> (Vec<Event>, Vec<String>) {
    let data = tempfile::tempdir().expect("a temporary directory");
    let log = log::open(data.path()).expect("a log opens in a new directory");
    let mut sent = Vec::new();
    tracing::subscriber::with_default(Registry::default().with(log.layer()), || {
        open::requested(window, Folder::Log, path, |event| sent.push(event));
    });
    let file = fs::read_to_string(log::directory(data.path()).join("zganda.log"));
    let lines = file
        .unwrap_or_default()
        .lines()
        .map(|line| {
            line.split_once(' ')
                .expect("a line begins with its time")
                .1
                .to_owned()
        })
        .collect();
    (sent, lines)
}

const fn not_opened(window: Option<WindowId>) -> Event {
    Event::FolderNotOpened {
        window,
        folder: Folder::Log,
    }
}

const REFUSAL: &str = "WARN zganda_shell::open effect failed code=OpenRefused folder=Log";

fn an_opened_folder_sends_nothing() {
    let _application = TestApplication::start();
    let folder = tempfile::tempdir().expect("a temporary directory");
    let (sent, lines) = asked_for(Some(first_window()), folder.path());
    assert_eq!(sent, [], "nothing is told the core");
    assert_eq!(lines, Vec::<String>::new(), "nothing is logged");
    assert_eq!(opener::take().len(), 1, "the folder is opened");
}

fn a_refused_folder_sends_the_event_and_logs_one_line() {
    let _application = TestApplication::start();
    opener::refuse();
    let folder = tempfile::tempdir().expect("a temporary directory");
    let (sent, lines) = asked_for(Some(first_window()), folder.path());
    assert_eq!(
        sent,
        [not_opened(Some(first_window()))],
        "the core is told once"
    );
    assert_eq!(lines, [REFUSAL], "one line");
    assert_eq!(opener::take().len(), 1, "the desktop was asked");
}

/// The desktop would open a file of that name, so it is not asked.
fn a_path_that_is_no_folder_is_refused() {
    let _application = TestApplication::start();
    let folder = tempfile::tempdir().expect("a temporary directory");
    let file = folder.path().join("log");
    fs::write(&file, "").expect("a file can be written");
    for path in [file, folder.path().join("absent")] {
        let (sent, lines) = asked_for(None, &path);
        assert_eq!(sent, [not_opened(None)], "{}", path.display());
        assert_eq!(lines, [REFUSAL], "{}", path.display());
        assert!(
            opener::take().is_empty(),
            "{} is not opened",
            path.display()
        );
    }
}

fn a_start_that_failed_gives_its_code_and_opens_the_log_folder() {
    let _application = TestApplication::start();
    let folder = PathBuf::from("/data/zganda/log");
    let table = [
        (StartFailure::Data, StartFailureCode::Data),
        (
            StartFailure::AlreadyRunning,
            StartFailureCode::AlreadyRunning,
        ),
        (StartFailure::TooNew, StartFailureCode::TooNew),
        (StartFailure::NotUsable, StartFailureCode::NotUsable),
        (
            StartFailure::NoDataDirectory,
            StartFailureCode::NoDataDirectory,
        ),
        (StartFailure::Thread, StartFailureCode::Thread),
    ];
    for (failure, code) in table {
        start_failure::put(NotStarted {
            failure,
            log_folder: Some(folder.clone()),
        });
        let shown = start_failure_new();
        assert_eq!(shown.code(), code.repr, "{failure:?} has its code");
        assert_eq!(
            shown.code_name().to_string(),
            failure.name(),
            "the name is the code's"
        );
        assert_eq!(
            shown.log_folder().to_string(),
            "/data/zganda/log",
            "{failure:?} has its folder"
        );
        shown.open_log_folder();
        assert_eq!(
            opener::take(),
            [QUrl::from("file:///data/zganda/log")],
            "the folder of {failure:?} is opened once"
        );
    }
}

/// The characters a URL gives a meaning to, and those of other scripts, still name the same folder.
fn a_folder_of_any_name_is_opened_by_its_url() {
    let _application = TestApplication::start();
    let path = "/data/a b/100%/#1/نامه/log";
    assert!(open::folder(Path::new(path)), "the request is recorded");
    let opened = opener::take();
    let encoded: Vec<_> = opened
        .iter()
        .map(|url| url.to_encoded().as_slice().to_vec())
        .collect();
    assert_eq!(
        encoded,
        [b"file:///data/a%20b/100%25/%231/%D9%86%D8%A7%D9%85%D9%87/log"],
        "the URL is encoded"
    );
    let paths: Vec<_> = opened.iter().filter_map(QUrl::to_local_file).collect();
    assert_eq!(paths, [QString::from(path)], "the URL names the folder");
}

fn a_start_with_no_log_folder_opens_none() {
    let _application = TestApplication::start();
    start_failure::put(NotStarted {
        failure: StartFailure::NoDataDirectory,
        log_folder: None,
    });
    let shown = start_failure_new();
    assert!(shown.log_folder().is_empty(), "there is no folder");
    shown.open_log_folder();
    assert!(opener::take().is_empty(), "no folder is opened");
}

/// A reader that never comes back keeps the runtime from stopping; the caller is told in time.
fn a_store_that_does_not_close_is_not_waited_for() {
    let _application = TestApplication::start();
    let program = TestProgram::filled(1, 1);
    let held_reader = program.handle().stall();
    assert!(
        !program.stop_within(Duration::from_millis(50)),
        "the runtime cannot have stopped"
    );
    drop(held_reader);
    assert!(
        TestProgram::empty().stop_within(PATIENCE),
        "a runtime nothing holds stops in time"
    );
}
