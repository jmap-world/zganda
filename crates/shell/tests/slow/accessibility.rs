// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The accessible tree Qt computes for the window, read in this process.
//!
//! The tree is what Qt hands each platform's bridge to assistive technology. The trial loads the
//! window's QML and draws it, as no trial of the fast group does, so it is in the slow group.

use std::thread;
use std::time::{Duration, Instant};

use cxx_qt::Threading as _;
use libtest_mimic::{Failed, Trial};
use zganda_domain::view::EAGER_ROWS_MOST;
use zganda_shell::kde::ffi::QCoreApplication;
use zganda_shell::testing::accessibility::{
    Announcement, Listener, Node, Politeness, Role, focused, load_file, load_main, tree,
};
use zganda_shell::testing::app::TestApplication;
use zganda_shell::testing::rows::MAILBOX_NAMES;
use zganda_shell::testing::session::TestProgram;
use zganda_shell::testing::stall::ffi::stall_probe_new;

/// The trials of the accessible tree.
pub fn trials() -> Vec<Trial> {
    vec![
        Trial::test(
            "accessibility::the_lists_expose_their_roles_and_names",
            the_lists_expose_their_roles_and_names,
        ),
        Trial::test(
            "accessibility::the_message_of_a_phase_is_readable",
            the_message_of_a_phase_is_readable,
        ),
        Trial::test(
            "accessibility::the_message_of_a_failed_pane_is_readable",
            the_message_of_a_failed_pane_is_readable,
        ),
        Trial::test(
            "accessibility::the_row_under_the_cursor_has_the_focus",
            the_row_under_the_cursor_has_the_focus,
        ),
        Trial::test(
            "accessibility::a_divider_has_a_name_and_no_value",
            a_divider_has_a_name_and_no_value,
        ),
        Trial::test(
            "accessibility::a_failed_pane_is_spoken_once",
            a_failed_pane_is_spoken_once,
        ),
        Trial::test(
            "accessibility::a_failed_start_is_spoken_once",
            a_failed_start_is_spoken_once,
        ),
        Trial::test(
            "accessibility::an_empty_list_is_spoken_by_its_message",
            an_empty_list_is_spoken_by_its_message,
        ),
    ]
}

/// How long the loop runs before each reading of the tree.
const TURN: Duration = Duration::from_millis(100);

/// How long the window has to be laid out and its views to load the rows they show. A row that
/// waits for its message is named [`LOADING`].
const LIMIT: Duration = Duration::from_secs(10);

/// The accessible names of the two lists, in the untranslated messages the test runs under.
const MAILBOXES: &str = "Mailboxes";
const MESSAGES: &str = "Messages";

/// The accessible name of a message row that waits for its message.
const LOADING: &str = "Loading";

/// What a pane says of a list with too many rows.
const TOO_LONG: &str = "This list is too long to show.";

/// The program with the keyboard on its tree and the cursor on the third row.
const CURSOR_PROGRAM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/qml/CursorProgram.qml");

/// Each list is a list node with its name, and holds a list item for each row it has realised,
/// with a name; a message row has loaded and says all in its name, and no child repeats the text.
fn the_lists_expose_their_roles_and_names() -> Result<(), Failed> {
    let mut application = TestApplication::start();
    let _program = TestProgram::filled(20, 500);
    let _main = load_main();
    eventually(&mut application, |running| check(&tree(running)))
}

/// The window shown for a store with no account says so in its tree.
fn the_message_of_a_phase_is_readable() -> Result<(), Failed> {
    let mut application = TestApplication::start();
    let _program = TestProgram::empty();
    let _main = load_main();
    eventually(&mut application, |running| {
        readable(
            &tree(running),
            &["No account", "zganda has no account yet."],
        )
    })
}

/// A pane that failed says why in the tree, and the other list is there still.
fn the_message_of_a_failed_pane_is_readable() -> Result<(), Failed> {
    let mailboxes = u32::try_from(EAGER_ROWS_MOST.saturating_add(1))?;
    let mut application = TestApplication::start();
    let _program = TestProgram::filled(mailboxes, 10);
    let _main = load_main();
    eventually(&mut application, |running| {
        let nodes = &tree(running);
        readable(nodes, &[TOO_LONG, "Open another mailbox. [TooManyRows]"])?;
        if rows_of(nodes, MESSAGES)?.is_empty() {
            return Err("the message list has no rows".into());
        }
        Ok(())
    })
}

/// The node with the focus is the row under the tree's cursor, which is not the selected row.
fn the_row_under_the_cursor_has_the_focus() -> Result<(), Failed> {
    let mut application = TestApplication::start();
    let _program = TestProgram::filled(3, 10);
    let _main = load_file(CURSOR_PROGRAM);
    // The third row of the tree shows the third mailbox; the first, the inbox, stays selected.
    let cursor = MAILBOX_NAMES
        .get(3)
        .map(|name| format!("\u{2068}{name}\u{2069}"))
        .ok_or("the samples have a name for the third mailbox")?;
    eventually(&mut application, |running| {
        let nodes = tree(running);
        let rows = rows_of(&nodes, MAILBOXES)?;
        if !rows.iter().any(|row| row.name == cursor) {
            return Err(format!("the tree has no row {cursor:?}").into());
        }
        match focused(running) {
            Some(node) if node.role == Role::LIST_ITEM && node.name == cursor => Ok(()),
            other => Err(format!("the focus is on {other:?}, not on the row {cursor:?}").into()),
        }
    })
}

/// The two dividers are the separators of the tree that have a name. Qt gives a separator no value,
/// so neither says where it stands; when this fails on a value, `docs/REGISTER.md` has an entry to
/// remove.
fn a_divider_has_a_name_and_no_value() -> Result<(), Failed> {
    let mut application = TestApplication::start();
    let _program = TestProgram::filled(3, 10);
    let _main = load_main();
    eventually(&mut application, |running| {
        let nodes = tree(running);
        let dividers: Vec<(&str, &str)> = nodes
            .iter()
            .filter(|node| node.role == Role::SEPARATOR && !node.name.is_empty())
            .map(|node| (node.name.as_str(), node.value.as_str()))
            .collect();
        if dividers == [("Messages width", ""), ("Mailboxes width", "")] {
            Ok(())
        } else {
            Err(format!("the dividers are {dividers:?}").into())
        }
    })
}

/// A failed pane is spoken by the window's announcement alone, and not by Kirigami's message too.
fn a_failed_pane_is_spoken_once() -> Result<(), Failed> {
    let mailboxes = u32::try_from(EAGER_ROWS_MOST.saturating_add(1))?;
    let mut application = TestApplication::start();
    let _program = TestProgram::filled(mailboxes, 10);
    let heard = Listener::start();
    let _main = load_main();
    spoken_once(&mut application, &heard, TOO_LONG, "TooManyRows")
}

/// The same for a start-up that failed.
fn a_failed_start_is_spoken_once() -> Result<(), Failed> {
    let mut application = TestApplication::start();
    let _program = TestProgram::with_a_failed_request();
    let heard = Listener::start();
    let _main = load_main();
    spoken_once(
        &mut application,
        &heard,
        "zganda could not read its data.",
        "DataUnreadable",
    )
}

/// An empty list is spoken by Kirigami's message, politely, beside the window's own announcement
/// of the mailbox that opened.
fn an_empty_list_is_spoken_by_its_message() -> Result<(), Failed> {
    let mut application = TestApplication::start();
    let _program = TestProgram::filled(3, 0);
    let heard = Listener::start();
    let _main = load_main();
    let opened = MAILBOX_NAMES
        .get(1)
        .map(|name| format!("\u{2068}{name}\u{2069}, 0 messages"))
        .ok_or("the samples have a name for the first mailbox")?;
    eventually(&mut application, |_running| {
        let all = heard.announcements();
        for text in ["No messages", &opened] {
            let count = all.iter().filter(|said| said.text == text).count();
            if count != 1 {
                return Err(format!("{text:?} was said {count} times in {all:?}").into());
            }
        }
        if all.iter().any(|said| said.politeness != Politeness::POLITE) {
            return Err(format!("something was said assertively: {all:?}").into());
        }
        Ok(())
    })
}

/// `heading` is announced, assertively and once, and nothing announced names `code`, which the
/// message on screen shows under the heading.
fn spoken_once(
    application: &mut TestApplication,
    heard: &Listener,
    heading: &str,
    code: &str,
) -> Result<(), Failed> {
    eventually(application, |_running| {
        if heard
            .announcements()
            .iter()
            .any(|said| said.text == heading)
        {
            Ok(())
        } else {
            Err(format!("{heading:?} was not said").into())
        }
    })?;
    // Time for whatever would say it again.
    for _turn in 0_u8..5 {
        run_loop(application)?;
    }
    let all = heard.announcements();
    let of_the_failure: Vec<&Announcement> = all
        .iter()
        .filter(|said| said.text == heading || said.text.contains(code))
        .collect();
    match of_the_failure.as_slice() {
        [said] if said.politeness == Politeness::ASSERTIVE => Ok(()),
        other => Err(format!("the failure was said as {other:?}").into()),
    }
}

/// Runs the loop until `checked` accepts what it reads of the program, or for [`LIMIT`].
fn eventually(
    application: &mut TestApplication,
    checked: impl Fn(&TestApplication) -> Result<(), Failed>,
) -> Result<(), Failed> {
    let started = Instant::now();
    loop {
        run_loop(application)?;
        let result = checked(application);
        if result.is_ok() || started.elapsed() >= LIMIT {
            return result;
        }
    }
}

/// Each of `texts` is the name or the description of a node of `nodes`.
fn readable(nodes: &[Node], texts: &[&str]) -> Result<(), Failed> {
    for &text in texts {
        if !nodes
            .iter()
            .any(|node| node.name == text || node.description == text)
        {
            return Err(format!("no node reads {text:?}").into());
        }
    }
    Ok(())
}

/// Runs the event loop for [`TURN`].
fn run_loop(application: &mut TestApplication) -> Result<(), Failed> {
    let probe = stall_probe_new();
    let gui = probe.qt_thread();
    let ender = thread::spawn(move || {
        thread::sleep(TURN);
        gui.queue(|_probe| QCoreApplication::exit(0))
            .expect("a closure can be queued to a live object");
    });
    let code = application.exec();
    ender
        .join()
        .map_err(|_panic| "the thread that ends the loop panicked")?;
    if code != 0_i32 {
        return Err(format!("the loop ended with {code}").into());
    }
    Ok(())
}

/// Checks the roles, names and descriptions of both lists' rows in the tree `nodes`.
fn check(nodes: &[Node]) -> Result<(), Failed> {
    for name in [MAILBOXES, MESSAGES] {
        let rows = rows_of(nodes, name)?;
        if rows.is_empty() {
            return Err(format!("the list {name:?} has no rows").into());
        }
        for row in &rows {
            if row.name.is_empty() {
                return Err(format!("a row of {name:?} has no name").into());
            }
            if name == MESSAGES && (row.name == LOADING || !row.description.is_empty()) {
                return Err(format!("the message row {row:?} does not say all in its name").into());
            }
        }
    }
    let repeated = message_children(nodes)?;
    if repeated != 0 {
        return Err(format!("{repeated} children of message rows repeat their text").into());
    }
    Ok(())
}

/// The list items directly under the list node named `name`.
fn rows_of<'tree>(nodes: &'tree [Node], name: &str) -> Result<Vec<&'tree Node>, Failed> {
    let start = nodes
        .iter()
        .position(|node| node.role == Role::LIST && node.name == name)
        .ok_or_else(|| format!("no list named {name:?}"))?;
    let depth = nodes.get(start).map_or(0, |list| list.depth);
    Ok(nodes
        .iter()
        .skip(start.saturating_add(1))
        .take_while(|node| node.depth > depth)
        .filter(|node| node.depth == depth.saturating_add(1) && node.role == Role::LIST_ITEM)
        .collect())
}

/// How many nodes lie under the message list's rows: their labels are hidden, as the row's name
/// and description already carry the text.
fn message_children(nodes: &[Node]) -> Result<usize, Failed> {
    let start = nodes
        .iter()
        .position(|node| node.role == Role::LIST && node.name == MESSAGES)
        .ok_or("no message list")?;
    let depth = nodes.get(start).map_or(0, |list| list.depth);
    Ok(nodes
        .iter()
        .skip(start.saturating_add(1))
        .take_while(|node| node.depth > depth)
        .filter(|node| node.depth > depth.saturating_add(1))
        .count())
}
