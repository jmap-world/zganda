// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Generated sequences of what a front end does, each on a runtime of its own.

use std::fs;

use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;
use proptest::test_runner::{Config, TestRunner, contextualize_config};
use zganda_app::{Event, Phase, WindowId};
use zganda_runtime::testing::Seq;

use crate::support::{Contents, filled, running, stop, temp_dir, toggle};

/// The messages of each store: several in the larger mailboxes.
const MESSAGES: u64 = 60;

/// The cases of the fast group, unless `PROPTEST_CASES` says otherwise. Each case starts and
/// stops a runtime on a store of its own, which takes tens of milliseconds, so the usual count
/// would pass the fast group's limit for one test. This count stays well under the limit on a
/// machine that is slow or busy.
const FAST_CASES: u32 = 24;

/// One thing a front end, or a synchronisation, does.
#[derive(Debug, Clone)]
enum Step {
    RequestWindow,
    CloseWindow(Index),
    SelectMailbox(Index, Index),
    CommitKeyword(Index),
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    let step = prop_oneof![
        Just(Step::RequestWindow),
        any::<Index>().prop_map(Step::CloseWindow),
        any::<(Index, Index)>().prop_map(|(window, mailbox)| Step::SelectMailbox(window, mailbox)),
        any::<Index>().prop_map(Step::CommitKeyword),
    ];
    vec(step, 0..=40)
}

/// A store filled once, whose closed files each case copies.
struct Template {
    directory: tempfile::TempDir,
    contents: Contents,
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
    for step in steps {
        match step {
            Step::RequestWindow => {
                handle.send(Event::WindowRequested);
                opened = opened.saturating_add(1);
            }
            Step::CloseWindow(window) => {
                front.until("the windows", |heard| {
                    heard.opened == opened && heard.closed == closed
                });
                if !front.windows.is_empty() {
                    let open: Vec<WindowId> = front.windows.keys().copied().collect();
                    let named = window.get(&open);
                    handle.send(Event::WindowClosed(*named));
                    closed = closed.saturating_add(1);
                }
            }
            Step::SelectMailbox(window, mailbox) => {
                front.until("the windows", |heard| {
                    heard.opened == opened && heard.closed == closed
                });
                if !front.windows.is_empty() {
                    let open: Vec<WindowId> = front.windows.keys().copied().collect();
                    let named = window.get(&open);
                    handle.send(Event::MailboxSelected {
                        window: *named,
                        mailbox: *mailbox.get(&mailboxes),
                    });
                }
            }
            Step::CommitKeyword(message) => {
                let at = message.index(messages.len());
                let _: Seq = toggle(&writer, &mut [&mut messages[at]]);
            }
        }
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
