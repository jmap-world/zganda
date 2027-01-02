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
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use cxx::UniquePtr;
use cxx_qt_lib::{
    ItemDataRole, QFont, QList, QModelIndex, QObjectMutPtr, QString, QStringList, QUrl,
};
use libtest_mimic::Trial;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::registry::Registry;
use zganda_app::{
    Change, Details, Divider, Event, Folder, Frame, Notice, Pane, Phase, ReadingPane,
    RequestFailure, Selected, SingleKeys, Span, StartFailure, TextSize, TreePane, ViewFailure,
    WindowChange, WindowId, WindowView,
};
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_runtime::log;
use zganda_shell::font;
use zganda_shell::model::roles::Role;
use zganda_shell::objects::root_object::qobject::{
    Phase as PhaseCode, StartFailure as StartFailureCode, ZgandaRoot, root_new,
};
use zganda_shell::objects::start_failure::{self, NotStarted};
use zganda_shell::objects::start_failure_object::qobject::start_failure_new;
use zganda_shell::objects::window_object::qobject::{
    Details as DetailsCode, Divider as DividerCode, Failure, Notice as NoticeCode,
    ReadingPane as ReadingPaneCode, ZgandaWindow,
};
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
            "shell::signals::a_start_that_failed_says_when_its_log_folder_is_refused",
            a_start_that_failed_says_when_its_log_folder_is_refused,
        ),
        super::trial(
            "shell::signals::a_failed_request_says_when_its_log_folder_is_refused",
            a_failed_request_says_when_its_log_folder_is_refused,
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
            "shell::a_folder_asked_for_by_no_window_is_not_reported",
            a_folder_asked_for_by_no_window_is_not_reported,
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
        super::trial(
            "shell::signals::a_frame_change_is_written_and_signalled_once",
            a_frame_change_is_written_and_signalled_once,
        ),
        super::trial(
            "shell::signals::a_change_of_the_program_is_signalled_once",
            a_change_of_the_program_is_signalled_once,
        ),
        super::trial(
            "shell::signals::a_failed_pane_gives_its_name_and_whether_to_ask_again",
            a_failed_pane_gives_its_name_and_whether_to_ask_again,
        ),
        super::trial(
            "shell::each_method_of_a_window_changes_its_frame",
            each_method_of_a_window_changes_its_frame,
        ),
        super::trial(
            "shell::a_window_asks_again_for_its_failed_views",
            a_window_asks_again_for_its_failed_views,
        ),
        super::trial(
            "shell::each_method_of_the_root_changes_the_program",
            each_method_of_the_root_changes_the_program,
        ),
        super::trial(
            "shell::a_hundred_divider_moves_in_one_turn_end_on_the_last",
            a_hundred_divider_moves_in_one_turn_end_on_the_last,
        ),
        super::trial(
            "shell::a_width_beyond_an_int_is_held",
            a_width_beyond_an_int_is_held,
        ),
        super::trial(
            "shell::a_refused_folder_becomes_a_notice_of_its_window",
            a_refused_folder_becomes_a_notice_of_its_window,
        ),
        super::trial(
            "shell::the_font_follows_the_text_size",
            the_font_follows_the_text_size,
        ),
        super::trial(
            "shell::a_font_of_any_family_name_is_scaled",
            a_font_of_any_family_name_is_scaled,
        ),
        super::trial(
            "shell::a_window_opens_with_the_frame_it_has",
            a_window_opens_with_the_frame_it_has,
        ),
        super::trial(
            "shell::a_font_sized_in_pixels_is_scaled_in_pixels",
            a_font_sized_in_pixels_is_scaled_in_pixels,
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
    let opened = tracing::subscriber::with_default(Registry::default().with(log.layer()), || {
        open::requested(window, Folder::Log, path, |event| sent.push(event))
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
        .collect::<Vec<_>>();
    assert_eq!(
        opened,
        lines.is_empty(),
        "the answer says whether it was refused"
    );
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

/// The core has no place for a refusal that belongs to no window, so it is not told of one.
fn a_folder_asked_for_by_no_window_is_not_reported() {
    let _application = TestApplication::start();
    opener::refuse();
    let folder = tempfile::tempdir().expect("a temporary directory");
    let (sent, lines) = asked_for(None, folder.path());
    assert_eq!(sent, [], "nothing is told the core");
    assert_eq!(lines, [REFUSAL], "one line");
}

/// The desktop would open a file of that name, so it is not asked.
fn a_path_that_is_no_folder_is_refused() {
    let _application = TestApplication::start();
    let folder = tempfile::tempdir().expect("a temporary directory");
    let file = folder.path().join("log");
    fs::write(&file, "").expect("a file can be written");
    for path in [file, folder.path().join("absent")] {
        let (sent, lines) = asked_for(Some(first_window()), &path);
        assert_eq!(
            sent,
            [not_opened(Some(first_window()))],
            "{}",
            path.display()
        );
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
    let data = tempfile::tempdir().expect("a temporary directory");
    let folder = data.path().to_path_buf();
    let url = QUrl::from_local_file(&QString::from(folder.to_str().expect("a plain path")));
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
        let mut shown = start_failure_new();
        assert_eq!(shown.code(), code.repr, "{failure:?} has its code");
        assert_eq!(
            shown.code_name().to_string(),
            failure.name(),
            "the name is the code's"
        );
        assert_eq!(
            Some(shown.log_folder().to_string().as_str()),
            folder.to_str(),
            "{failure:?} has its folder"
        );
        shown.pin_mut().open_log_folder();
        assert_eq!(
            opener::take(),
            core::slice::from_ref(&url),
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
    let mut shown = start_failure_new();
    assert!(shown.log_folder().is_empty(), "there is no folder");
    shown.pin_mut().open_log_folder();
    assert!(opener::take().is_empty(), "no folder is opened");
    assert!(!*shown.log_folder_refused(), "nothing was refused");
}

/// With no core to tell, the object says itself that the folder was not opened, until a later
/// opening succeeds or the user has seen it.
fn a_start_that_failed_says_when_its_log_folder_is_refused() {
    let _application = TestApplication::start();
    let data = tempfile::tempdir().expect("a temporary directory");
    let folder = data.path().join("log");
    start_failure::put(NotStarted {
        failure: StartFailure::NotUsable,
        log_folder: Some(folder.clone()),
    });
    let mut shown = start_failure_new();
    let mut changed = ChangeSpy::on(&*shown, c"2logFolderRefusedChanged()");
    assert!(!*shown.log_folder_refused(), "nothing was asked");

    shown.pin_mut().open_log_folder();
    assert!(*shown.log_folder_refused(), "there is no such folder");
    assert!(opener::take().is_empty(), "the desktop is not asked");
    assert_eq!(changed.take(), 1, "one change");

    fs::create_dir_all(&folder).expect("a folder can be made");
    shown.pin_mut().open_log_folder();
    assert!(!*shown.log_folder_refused(), "it opens now");
    assert_eq!(changed.take(), 1, "one change");

    opener::refuse();
    shown.pin_mut().open_log_folder();
    shown.pin_mut().open_log_folder();
    assert!(*shown.log_folder_refused(), "the desktop refuses it");
    assert_eq!(changed.take(), 1, "a second refusal is no news");

    shown.pin_mut().dismiss_log_folder_refusal();
    assert!(!*shown.log_folder_refused(), "the user has seen it");
    assert_eq!(changed.take(), 1, "one change");
}

/// The same for a program whose request of start-up failed, which has a core: a folder asked for
/// by no window has no place in what the core holds.
fn a_failed_request_says_when_its_log_folder_is_refused() {
    let application = TestApplication::start();
    let _program = TestProgram::with_a_failed_request();
    let mut root = root_new();
    until(&application, "the request fails", || {
        !root.failure_name().is_empty()
    });
    let mut changed = ChangeSpy::on(&*root, c"2logFolderRefusedChanged()");
    assert!(!*root.log_folder_refused(), "nothing was asked");

    opener::refuse();
    root.open_log_folder();
    until(&application, "the root says so", || {
        *root.log_folder_refused()
    });
    assert_eq!(changed.take(), 1, "one change");

    root.pin_mut().dismiss_log_folder_refusal();
    assert!(!*root.log_folder_refused(), "the user has seen it");

    root.open_log_folder();
    until(&application, "the root says so again", || {
        *root.log_folder_refused()
    });
    opener::accept();
    root.open_log_folder();
    until(&application, "a folder that opens clears it", || {
        !*root.log_folder_refused()
    });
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

/// A change of the first window.
const fn of_first(change: WindowChange) -> Change {
    Change::Window(first_window(), change)
}

/// The notices the window shows, as QML reads them.
fn notices(shown: &ZgandaWindow) -> Vec<i32> {
    shown
        .notices()
        .value::<QList<i32>>()
        .expect("the notices are a list of numbers")
        .iter()
        .copied()
        .collect()
}

fn a_frame_change_is_written_and_signalled_once() {
    let application = TestApplication::start();
    let (_program, mut root) = shown_root(&application, 3, 10);
    let shown = window(&root, 0);
    assert!(
        *shown.reading_pane() == ReadingPaneCode::Beside && *shown.tree_shown(),
        "a new window's panes"
    );
    assert!(
        *shown.details() == DetailsCode::Automatic,
        "the details are left to the window"
    );
    assert_eq!(
        (
            *shown.tree_width(),
            *shown.list_width(),
            *shown.list_height()
        ),
        (150_i32, 220_i32, 0_i32),
        "a new window's sizes"
    );
    assert!(notices(shown).is_empty(), "a new window has no notice");
    let mut spies = [
        c"2readingPaneChanged()",
        c"2treeShownChanged()",
        c"2detailsChanged()",
        c"2treeWidthChanged()",
        c"2listWidthChanged()",
        c"2listHeightChanged()",
        c"2noticesChanged()",
    ]
    .map(|signal| (signal, ChangeSpy::on(shown, signal)));
    let changes = || {
        vec![
            of_first(WindowChange::ReadingPane(ReadingPane::Below)),
            of_first(WindowChange::Tree(TreePane::Hidden)),
            of_first(WindowChange::Details(Details::Closed)),
            of_first(WindowChange::TreeWidth(Divider::Tree.clamp(200))),
            of_first(WindowChange::ListWidth(Divider::List.clamp(300))),
            of_first(WindowChange::ListHeight(Some(Divider::ListBelow.clamp(90)))),
            of_first(WindowChange::Notices(vec![Notice::LogFolderNotOpened])),
        ]
    };
    apply_changes(root.pin_mut(), changes());
    apply_changes(root.pin_mut(), changes());
    for (signal, spy) in &mut spies {
        assert_eq!(spy.take(), 1, "{signal:?} was emitted once");
    }
    let after = window(&root, 0);
    assert!(
        *after.reading_pane() == ReadingPaneCode::Below && !*after.tree_shown(),
        "the new panes"
    );
    assert!(*after.details() == DetailsCode::Closed, "the new details");
    assert_eq!(
        (
            *after.tree_width(),
            *after.list_width(),
            *after.list_height()
        ),
        (200_i32, 300_i32, 90_i32),
        "the new sizes"
    );
    assert_eq!(
        notices(after),
        [NoticeCode::LogFolderNotOpened.repr],
        "the new notice"
    );
    apply_changes(
        root.pin_mut(),
        vec![of_first(WindowChange::ListHeight(None::<Span>))],
    );
    assert_eq!(*window(&root, 0).list_height(), 0_i32, "half is zero");
}

fn a_change_of_the_program_is_signalled_once() {
    let application = TestApplication::start();
    let (_program, mut root) = shown_root(&application, 3, 10);
    assert_eq!(*root.text_size(), 100_i32, "the system's size");
    assert!(!*root.single_keys(), "single keys are off");
    let mut size = ChangeSpy::on(&*root, c"2textSizeChanged()");
    let mut keys = ChangeSpy::on(&*root, c"2singleKeysChanged()");
    apply_changes(
        root.pin_mut(),
        vec![
            Change::TextSize(TextSize::default()),
            Change::SingleKeys(SingleKeys::Off),
        ],
    );
    assert_eq!((size.take(), keys.take()), (0, 0), "equal values");
    for _round in 0_u8..2 {
        apply_changes(
            root.pin_mut(),
            vec![
                Change::TextSize(TextSize::default().larger()),
                Change::SingleKeys(SingleKeys::On),
            ],
        );
    }
    assert_eq!((size.take(), keys.take()), (1, 1), "each changed once");
    assert_eq!(*root.text_size(), 110_i32, "one step larger");
    assert!(*root.single_keys(), "single keys are on");
}

fn a_failed_pane_gives_its_name_and_whether_to_ask_again() {
    let application = TestApplication::start();
    let (_program, mut root) = shown_root(&application, 3, 10);
    let shown = window(&root, 0);
    assert!(
        shown.mailboxes_code().is_empty() && shown.messages_code().is_empty(),
        "no pane has a code"
    );
    assert!(!shown.can_reconnect(), "nothing failed");
    let mut name = ChangeSpy::on(shown, c"2mailboxesCodeChanged()");
    let mut again = ChangeSpy::on(shown, c"2canReconnectChanged()");
    for (failure, mendable) in [
        (ViewFailure::Store, true),
        (ViewFailure::TooManyViews, true),
        (ViewFailure::TooManyHeld, true),
        (ViewFailure::TooManyRows, false),
        (ViewFailure::Closed, false),
    ] {
        for _round in 0_u8..2 {
            apply_changes(
                root.pin_mut(),
                phase_and_failure(Phase::Ready, Some(failure)),
            );
        }
        let failed = window(&root, 0);
        assert_eq!(
            failed.mailboxes_code().to_string(),
            failure.name(),
            "the code's name"
        );
        assert_eq!(failed.can_reconnect(), mendable, "{failure:?}");
        assert_eq!(*failed.mailboxes_mendable(), mendable, "{failure:?}");
        assert!(!*failed.messages_mendable(), "the list has not failed");
        assert_eq!(name.take(), 1, "{failure:?} is named once");
    }
    assert_eq!(again.take(), 2, "it came and went");

    // Either pane alone is reason enough.
    let inbox = window(&root, 0)
        .mailbox_tree()
        .mailbox_at(0)
        .expect("the tree has a first row");
    let failed = Selected {
        mailbox: inbox,
        messages: Pane {
            view: Id::from_raw(2).expect("two is an identifier"),
            failure: Some(ViewFailure::Store),
        },
    };
    apply_changes(
        root.pin_mut(),
        vec![of_first(WindowChange::Selected(Some(failed)))],
    );
    let both = window(&root, 0);
    assert_eq!(
        both.messages_code().to_string(),
        "ListUnreadable",
        "the list's code"
    );
    assert!(both.can_reconnect(), "the list can be asked for again");
    assert!(*both.messages_mendable(), "the list's fault is mendable");
    assert!(!*both.mailboxes_mendable(), "the tree's is not");
    apply_changes(root.pin_mut(), vec![of_first(WindowChange::Selected(None))]);
    let none = window(&root, 0);
    assert!(none.messages_code().is_empty(), "no pane, no code");
    assert!(!none.can_reconnect(), "nothing is left to ask for");
    assert!(!*none.messages_mendable(), "no pane, nothing to mend");
}

fn each_method_of_a_window_changes_its_frame() {
    let application = TestApplication::start();
    let (_program, root) = shown_root(&application, 3, 10);
    let shown = window(&root, 0);
    for code in [
        ReadingPaneCode::Below,
        ReadingPaneCode::Hidden,
        ReadingPaneCode::Beside,
    ] {
        shown.place_reading_pane(code);
        until(&application, "the pane is placed", || {
            *shown.reading_pane() == code
        });
    }
    for tree in [false, true] {
        shown.show_tree(tree);
        until(&application, "the tree follows", || {
            *shown.tree_shown() == tree
        });
    }
    for code in [
        DetailsCode::Open,
        DetailsCode::Closed,
        DetailsCode::Automatic,
    ] {
        shown.set_details(code);
        until(&application, "the details follow", || {
            *shown.details() == code
        });
    }
    shown.move_divider(DividerCode::TreeDivider, 200);
    shown.move_divider(DividerCode::ListDivider, 300);
    shown.move_divider(DividerCode::ListBelowDivider, 90);
    until(&application, "the sizes follow", || {
        (
            *shown.tree_width(),
            *shown.list_width(),
            *shown.list_height(),
        ) == (200_i32, 300_i32, 90_i32)
    });
    // A value no variant has posts nothing: the event after it is handled and it is not.
    shown.place_reading_pane(ReadingPaneCode { repr: 99 });
    shown.set_details(DetailsCode { repr: 99 });
    shown.move_divider(DividerCode { repr: 99 }, 100);
    shown.dismiss_notice(NoticeCode { repr: 99 });
    shown.show_tree(false);
    until(&application, "the later event is handled", || {
        !*shown.tree_shown()
    });
    assert!(
        *shown.reading_pane() == ReadingPaneCode::Beside,
        "the place is unchanged"
    );
    assert!(
        *shown.details() == DetailsCode::Automatic,
        "the details are unchanged"
    );
    assert_eq!(*shown.tree_width(), 200_i32, "the width is unchanged");
}

fn a_window_asks_again_for_its_failed_views() {
    let application = TestApplication::start();
    let (program, root) = shown_root(&application, 3, 10);
    let shown = window(&root, 0);
    program.handle().send(Event::ViewFailed {
        view: Id::from_raw(1).expect("one is an identifier"),
        failure: ViewFailure::Store,
    });
    until(&application, "the pane fails", || shown.can_reconnect());
    shown.reconnect();
    until(&application, "the pane is open again", || {
        !shown.can_reconnect() && shown.mailboxes_code().is_empty() && mailboxes(shown).len() == 3
    });
}

fn each_method_of_the_root_changes_the_program() {
    let application = TestApplication::start();
    let (_program, root) = shown_root(&application, 3, 10);
    let start = font::application();
    root.zoom_in();
    until(&application, "the text grows", || {
        *root.text_size() == 110_i32
    });
    assert!(
        font::application() == font::scaled(&start, 110),
        "the font grows with it"
    );
    root.zoom_out();
    root.zoom_out();
    until(&application, "the text shrinks", || {
        *root.text_size() == 90_i32
    });
    root.reset_zoom();
    until(&application, "the text is reset", || {
        *root.text_size() == 100_i32
    });
    assert!(font::application() == start, "the font it started with");
    for on in [true, false] {
        root.set_single_keys(on);
        until(&application, "the keys follow", || {
            *root.single_keys() == on
        });
    }
    root.request_window();
    until(&application, "a second window appears", || {
        windows(&root) == 2_i32
    });
}

fn a_hundred_divider_moves_in_one_turn_end_on_the_last() {
    let application = TestApplication::start();
    let (_program, root) = shown_root(&application, 3, 10);
    let shown = window(&root, 0);
    for width in 101_i32..=200_i32 {
        shown.move_divider(DividerCode::TreeDivider, width);
    }
    until(&application, "the last move is shown", || {
        *shown.tree_width() == 200_i32
    });
}

fn a_width_beyond_an_int_is_held() {
    let application = TestApplication::start();
    let (_program, root) = shown_root(&application, 3, 10);
    let shown = window(&root, 0);
    // The second and fourth would be within the bounds if their upper bits were cut off.
    for (width, held) in [
        (i32::MAX, 250_i32),
        (0x0001_0096_i32, 250_i32),
        (i32::MIN, 100_i32),
        (-65_386_i32, 100_i32),
    ] {
        shown.move_divider(DividerCode::TreeDivider, width);
        until(&application, "the width is held", || {
            *shown.tree_width() == held
        });
    }
    shown.move_divider(DividerCode::ListDivider, i32::MAX);
    until(&application, "the list's width is held", || {
        *shown.list_width() == 2_000_i32
    });
}

/// A refusal goes the whole way: the window asks, the core has the runtime name the folder, the
/// shell asks the desktop, and the refusal comes back to the window that asked.
fn a_refused_folder_becomes_a_notice_of_its_window() {
    let application = TestApplication::start();
    let (program, root) = shown_root(&application, 3, 10);
    program.handle().send(Event::WindowRequested);
    until(&application, "a second window appears", || {
        windows(&root) == 2_i32
    });
    program.make_log_folder();
    let (shown, other) = (window(&root, 0), window(&root, 1));

    shown.open_log_folder();
    let mut opened = Vec::new();
    until(&application, "the desktop is asked", || {
        opened.extend(opener::take());
        !opened.is_empty()
    });
    assert!(notices(shown).is_empty(), "a folder that opens is no news");

    opener::refuse();
    shown.open_log_folder();
    until(&application, "the window has a notice", || {
        !notices(shown).is_empty()
    });
    assert_eq!(
        notices(shown),
        [NoticeCode::LogFolderNotOpened.repr],
        "the window's notice"
    );
    assert_eq!(opener::take().len(), 1, "the desktop was asked");
    assert!(notices(other).is_empty(), "the other window has none");

    shown.dismiss_notice(NoticeCode::LogFolderNotOpened);
    until(&application, "the notice is gone", || {
        notices(shown).is_empty()
    });
}

/// The size in points of a font, which is the second field of its text form once its family is a
/// name with no comma in it.
fn points(shown: &QFont) -> f64 {
    let mut named = shown.clone();
    named.set_family(&QString::from("plain"));
    named
        .to_string()
        .split(',')
        .nth(1)
        .and_then(|field| field.parse().ok())
        .expect("a font's text holds its size")
}

fn the_font_follows_the_text_size() {
    let application = TestApplication::start();
    let (_program, mut root) = shown_root(&application, 3, 10);
    let start = font::application();
    let mut size = TextSize::default();
    // Up to the largest step, down to the smallest, and back: no step adds to the one before.
    let mut steps = Vec::new();
    while size.larger() != size {
        size = size.larger();
        steps.push(size);
    }
    while size.smaller() != size {
        size = size.smaller();
        steps.push(size);
    }
    for step in steps {
        apply_changes(root.pin_mut(), vec![Change::TextSize(step)]);
        let expected = points(&start) * f64::from(step.percent()) / 100.0_f64;
        let shown = font::application();
        assert!(
            (points(&shown) - expected).abs() < 0.001_f64,
            "{} points at {} percent, not {expected}",
            points(&shown),
            step.percent()
        );
        assert_eq!(shown.family(), start.family(), "the same family");
    }
    apply_changes(root.pin_mut(), vec![Change::TextSize(TextSize::default())]);
    assert!(font::application() == start, "the font it started with");
}

/// A family's name is written into a font's text form as it is, so a comma in it, or no name at
/// all, must not keep the font from being scaled.
fn a_font_of_any_family_name_is_scaled() {
    let _application = TestApplication::start();
    let base = font::application();
    let named = ["Foo, Bar", "Foo,12"].map(|name| {
        let mut start = base.clone();
        start.set_family(&QString::from(name));
        start
    });
    let mut unnamed = base;
    unnamed.set_families(&QStringList::default());
    for start in named.into_iter().chain([unnamed]) {
        let scaled = font::scaled(&start, 150);
        assert!(
            points(&start).mul_add(-1.5_f64, points(&scaled)).abs() < 0.001_f64,
            "{} points from {start}",
            points(&scaled)
        );
        assert!(
            scaled.families() == start.families(),
            "the families of {start} are kept"
        );
    }
}

/// A window that is new to the shell shows the whole frame it comes with.
fn a_window_opens_with_the_frame_it_has() {
    let application = TestApplication::start();
    let (_program, mut root) = shown_root(&application, 3, 10);
    // No view of the program has this number.
    let view = Id::from_raw(99).expect("99 is an identifier");
    root.pin_mut().expect_mailboxes(view);
    let shown_view = WindowView {
        mailboxes: Pane {
            view,
            failure: None,
        },
        selected: None,
        frame: Frame {
            reading_pane: ReadingPane::Below,
            tree: TreePane::Hidden,
            details: Details::Closed,
            tree_width: Divider::Tree.clamp(200),
            list_width: Divider::List.clamp(300),
            list_height: Some(Divider::ListBelow.clamp(90)),
            notices: vec![Notice::LogFolderNotOpened],
        },
    };
    let second = WindowId::new(NonZeroU64::new(2).expect("two is not zero"));
    apply_changes(
        root.pin_mut(),
        vec![Change::WindowOpened(second, shown_view)],
    );
    let opened = window(&root, 1);
    assert!(
        *opened.reading_pane() == ReadingPaneCode::Below && !*opened.tree_shown(),
        "the panes"
    );
    assert!(*opened.details() == DetailsCode::Closed, "the details");
    assert_eq!(
        (
            *opened.tree_width(),
            *opened.list_width(),
            *opened.list_height()
        ),
        (200_i32, 300_i32, 90_i32),
        "the sizes"
    );
    assert_eq!(
        notices(opened),
        [NoticeCode::LogFolderNotOpened.repr],
        "the notice"
    );
}

fn a_font_sized_in_pixels_is_scaled_in_pixels() {
    let _application = TestApplication::start();
    let mut start = font::application();
    start.set_pixel_size(20);
    let scaled = font::scaled(&start, 175);
    assert_eq!(
        (scaled.pixel_size(), scaled.point_size()),
        (35_i32, -1_i32),
        "a larger size in pixels"
    );
    assert_eq!(
        font::scaled(&start, 80).pixel_size(),
        16_i32,
        "a smaller one"
    );
}
