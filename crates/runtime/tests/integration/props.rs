// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Generated sequences of what a front end does, each on a runtime of its own, and of the lines
//! written to a log.

use std::collections::BTreeSet;
use std::fs;

use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;
use proptest::test_runner::{Config, TestRunner, contextualize_config};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::registry::Registry;
use zganda_app::{
    Details, Divider, Event, Folder, Notice, Phase, ReadingPane, SingleKeys, TreePane, ViewFailure,
    WindowId, Zoom,
};
use zganda_runtime::log;
use zganda_runtime::testing::Seq;

use crate::recorder::Front;
use crate::support::{Contents, filled, running, stop, temp_dir, toggle};

/// The messages of each store: several in the larger mailboxes.
const MESSAGES: u64 = 60;

/// The cases of the fast group, unless `PROPTEST_CASES` says otherwise. Each case starts and
/// stops a runtime on a store of its own, which takes tens of milliseconds, so the usual count
/// would pass the fast group's limit for one test. This count stays well under the limit on a
/// machine that is slow or busy.
const FAST_CASES: u32 = 24;

/// The cases of the log's property in the fast group. Each writes some tens of lines.
const LOG_CASES: u32 = 64;

/// One thing a front end, or a synchronisation, does.
#[derive(Debug, Clone)]
enum Step {
    RequestWindow,
    CloseWindow(Index),
    SelectMailbox(Index, Index),
    CommitKeyword(Index),
    PlaceReadingPane(Index, ReadingPane),
    ShowTree(Index, TreePane),
    SetDetails(Index, Details),
    MoveDivider(Index, Divider, u16),
    Zoom(Zoom),
    SetSingleKeys(SingleKeys),
    /// The view of a window's mailboxes, or of its messages, fails.
    FailView(Index, bool),
    Reconnect(Index),
    /// A folder is asked for in a window, or with none.
    AskFolder(Option<Index>),
    RefuseFolder(Option<Index>),
    DismissNotice(Index),
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    let step = prop_oneof![
        Just(Step::RequestWindow),
        any::<Index>().prop_map(Step::CloseWindow),
        any::<(Index, Index)>().prop_map(|(window, mailbox)| Step::SelectMailbox(window, mailbox)),
        any::<Index>().prop_map(Step::CommitKeyword),
        (
            any::<Index>(),
            prop_oneof![
                Just(ReadingPane::Beside),
                Just(ReadingPane::Below),
                Just(ReadingPane::Hidden)
            ]
        )
            .prop_map(|(window, place)| Step::PlaceReadingPane(window, place)),
        (
            any::<Index>(),
            prop_oneof![Just(TreePane::Shown), Just(TreePane::Hidden)]
        )
            .prop_map(|(window, tree)| Step::ShowTree(window, tree)),
        (
            any::<Index>(),
            prop_oneof![
                Just(Details::Automatic),
                Just(Details::Open),
                Just(Details::Closed)
            ]
        )
            .prop_map(|(window, details)| Step::SetDetails(window, details)),
        (
            any::<Index>(),
            prop_oneof![
                Just(Divider::Tree),
                Just(Divider::List),
                Just(Divider::ListBelow)
            ],
            any::<u16>()
        )
            .prop_map(|(window, divider, tenths)| Step::MoveDivider(window, divider, tenths)),
        prop_oneof![Just(Zoom::In), Just(Zoom::Out), Just(Zoom::Reset)].prop_map(Step::Zoom),
        prop_oneof![Just(SingleKeys::Off), Just(SingleKeys::On)].prop_map(Step::SetSingleKeys),
        (any::<Index>(), any::<bool>())
            .prop_map(|(window, messages)| Step::FailView(window, messages)),
        any::<Index>().prop_map(Step::Reconnect),
        any::<Option<Index>>().prop_map(Step::AskFolder),
        any::<Option<Index>>().prop_map(Step::RefuseFolder),
        any::<Index>().prop_map(Step::DismissNotice),
    ];
    vec(step, 0..=40)
}

/// A store filled once, whose closed files each case copies.
struct Template {
    directory: tempfile::TempDir,
    contents: Contents,
}

/// The window `at` names among those open, once the shell has heard of every window opened and
/// closed so far.
fn named(front: &mut Front, at: Index, opened: usize, closed: usize) -> Option<WindowId> {
    front.until("the windows", |heard| {
        heard.opened == opened && heard.closed == closed
    });
    let open: Vec<WindowId> = front.windows.keys().copied().collect();
    (!open.is_empty()).then(|| *at.get(&open))
}

fn run_case(template: &Template, steps: &[Step]) {
    let directory = temp_dir();
    for file in fs::read_dir(template.directory.path()).unwrap() {
        let entry = file.unwrap();
        let _: u64 = fs::copy(entry.path(), directory.path().join(entry.file_name())).unwrap();
    }
    let mailboxes = template.contents.mailbox_ids();
    let mut messages = template.contents.messages.clone();
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();
    let writer = handle.writer();
    let _: WindowId = front.first_window();
    // The events sent so far open and close this many windows. A step that names a window waits
    // until the shell has heard of all of them, and the others send without waiting.
    let (mut opened, mut closed) = (1_usize, 0_usize);
    // What the steps leave the front end to hear: the folders, and the windows with a notice.
    let mut folders = 0_usize;
    let mut noticed = BTreeSet::new();
    for step in steps {
        match step {
            Step::RequestWindow => {
                handle.send(Event::WindowRequested);
                opened = opened.saturating_add(1);
            }
            Step::CloseWindow(window) => {
                if let Some(named) = named(&mut front, *window, opened, closed) {
                    handle.send(Event::WindowClosed(named));
                    let _: bool = noticed.remove(&named);
                    closed = closed.saturating_add(1);
                }
            }
            Step::SelectMailbox(window, mailbox) => {
                if let Some(named) = named(&mut front, *window, opened, closed) {
                    handle.send(Event::MailboxSelected {
                        window: named,
                        mailbox: *mailbox.get(&mailboxes),
                    });
                }
            }
            Step::CommitKeyword(message) => {
                let at = message.index(messages.len());
                let _: Seq = toggle(&writer, &mut [&mut messages[at]]);
            }
            Step::PlaceReadingPane(at, place) => {
                if let Some(window) = named(&mut front, *at, opened, closed) {
                    handle.send(Event::ReadingPanePlaced {
                        window,
                        place: *place,
                    });
                }
            }
            Step::ShowTree(at, tree) => {
                if let Some(window) = named(&mut front, *at, opened, closed) {
                    handle.send(Event::TreeShown {
                        window,
                        tree: *tree,
                    });
                }
            }
            Step::SetDetails(at, details) => {
                if let Some(window) = named(&mut front, *at, opened, closed) {
                    handle.send(Event::DetailsSet {
                        window,
                        details: *details,
                    });
                }
            }
            Step::MoveDivider(at, divider, tenths) => {
                if let Some(window) = named(&mut front, *at, opened, closed) {
                    handle.send(Event::DividerMoved {
                        window,
                        divider: *divider,
                        tenths: *tenths,
                    });
                }
            }
            Step::Zoom(zoom) => handle.send(Event::Zoomed(*zoom)),
            Step::SetSingleKeys(keys) => handle.send(Event::SingleKeysSet(*keys)),
            Step::FailView(at, messages_pane) => {
                if let Some(window) = named(&mut front, *at, opened, closed) {
                    let shown = &front.windows[&window];
                    let view = shown
                        .selected
                        .as_ref()
                        .filter(|_chosen| *messages_pane)
                        .map_or(shown.mailboxes.view, |chosen| chosen.messages.view);
                    handle.send(Event::ViewFailed {
                        view,
                        failure: ViewFailure::Store,
                    });
                }
            }
            Step::Reconnect(at) => {
                if let Some(window) = named(&mut front, *at, opened, closed) {
                    handle.send(Event::ReconnectAsked(window));
                }
            }
            Step::AskFolder(at) => {
                let window = at.and_then(|index| named(&mut front, index, opened, closed));
                handle.send(Event::FolderAsked {
                    window,
                    folder: Folder::Log,
                });
                folders = folders.saturating_add(1);
            }
            Step::RefuseFolder(at) => {
                let window = at.and_then(|index| named(&mut front, index, opened, closed));
                handle.send(Event::FolderNotOpened {
                    window,
                    folder: Folder::Log,
                });
                noticed.extend(window);
            }
            Step::DismissNotice(at) => {
                if let Some(window) = named(&mut front, *at, opened, closed) {
                    handle.send(Event::NoticeDismissed {
                        window,
                        notice: Notice::LogFolderNotOpened,
                    });
                    let _: bool = noticed.remove(&window);
                }
            }
        }
    }
    // Every window is asked to reconnect, which mends each failure sent above.
    front.until("the windows", |heard| {
        heard.opened == opened && heard.closed == closed
    });
    for window in front.windows.keys() {
        handle.send(Event::ReconnectAsked(*window));
    }
    // Once the core has handled every step, the views are settled. A view that failed has then
    // sent its failure, which the core handles before the window asked for next.
    handle.send(Event::WindowRequested);
    opened = opened.saturating_add(1);
    front.until("every step", |heard| heard.opened == opened);
    let seq = toggle(&writer, &mut [&mut messages[0]]);
    handle.settle(seq).unwrap();
    handle.send(Event::WindowRequested);
    opened = opened.saturating_add(1);
    front.until("the last window", |heard| heard.opened == opened);
    handle.settle(seq).unwrap();

    assert_eq!(front.phase, Phase::Ready);
    assert_eq!(Some(front.windows.len()), opened.checked_sub(closed));
    assert_eq!(front.folders.len(), folders);
    let with_a_notice: BTreeSet<WindowId> = front
        .windows
        .iter()
        .filter(|(_, window)| !window.frame.notices.is_empty())
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(with_a_notice, noticed);
    for window in front.windows.values() {
        assert_eq!(window.mailboxes.failure, None);
        if let Some(chosen) = &window.selected {
            assert_eq!(chosen.messages.failure, None);
        }
    }
    let shown = front.shown();
    front.forget_offered();
    for view in front.views.keys() {
        assert_eq!(
            front.let_go(*view),
            !shown.contains(view),
            "{view:?} is open in the store if the model shows it"
        );
    }
    stop(runtime);
}

#[test]
fn any_sequence_keeps_the_views_and_the_model_in_step() {
    let directory = filled(MESSAGES);
    let contents = Contents::read(directory.path());
    let template = Template {
        directory,
        contents,
    };
    let mut config = contextualize_config(Config::with_cases(FAST_CASES));
    // Where a failing case is saved is told from the source file.
    config.source_file = Some(file!());
    config.test_name = Some("any_sequence_keeps_the_views_and_the_model_in_step");
    let mut runner = TestRunner::new(config);
    if let Err(failure) = runner.run(&steps(), |steps| {
        run_case(&template, &steps);
        Ok(())
    }) {
        panic!("{failure}\n{runner}");
    }
}

proptest! {
    #![proptest_config(Config::with_cases(LOG_CASES))]

    /// Whatever the lengths of the lines, no file passes its bound, and the two files hold the
    /// newest lines in order, without the ones too long for any file.
    #[test]
    fn any_lines_leave_the_newest_within_the_bound(
        most in 1_u64..1_000,
        lengths in vec(0_usize..400, 0..60),
    ) {
        let data = temp_dir();
        let opened = log::open_with_bound(data.path(), most).unwrap();
        opened.rotate();
        let messages: Vec<String> = lengths
            .iter()
            .enumerate()
            .map(|(number, length)| format!("{number}:{}", "x".repeat(*length)))
            .collect();
        tracing::subscriber::with_default(Registry::default().with(opened.layer()), || {
            for message in &messages {
                tracing::info!("{message}");
            }
        });

        let current = log::directory(data.path()).join("zganda.log");
        let mut kept = Vec::new();
        for file in [current.with_file_name("zganda.log.1"), current] {
            let text = fs::read_to_string(file).unwrap_or_default();
            prop_assert!(within(text.len(), most), "{} of {most}", text.len());
            kept.extend(text.lines().map(str::to_owned));
        }
        // Each line is as long as its message and the same words before it.
        let before = "2027-01-02T03:04:05.678Z INFO integration::props ";
        let fitting: Vec<&String> = messages
            .iter()
            .filter(|message| within(format!("{before}{message}\n").len(), most))
            .collect();
        prop_assert!(kept.len() <= fitting.len());
        prop_assert_eq!(kept.is_empty(), fitting.is_empty());
        for (line, message) in kept.iter().rev().zip(fitting.iter().rev()) {
            prop_assert!(line.ends_with(&format!(" {message}")), "{line} is not {message}");
        }
    }
}

/// Whether `length` bytes are at most `most`.
fn within(length: usize, most: u64) -> bool {
    u64::try_from(length).is_ok_and(|bytes| bytes <= most)
}
