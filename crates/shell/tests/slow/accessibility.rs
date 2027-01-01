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
use zganda_shell::kde::ffi::QCoreApplication;
use zganda_shell::testing::accessibility::{Node, Role, load_main, tree};
use zganda_shell::testing::app::TestApplication;
use zganda_shell::testing::session::TestProgram;
use zganda_shell::testing::stall::ffi::stall_probe_new;

/// The trials of the accessible tree.
pub fn trials() -> Vec<Trial> {
    vec![Trial::test(
        "accessibility::the_lists_expose_their_roles_and_names",
        the_lists_expose_their_roles_and_names,
    )]
}

/// How long the loop runs before each reading of the tree.
const TURN: Duration = Duration::from_millis(100);

/// How long the window has to be laid out and its views to load the rows they show. A row that
/// waits for its message is named "Loading" and has no description.
const LIMIT: Duration = Duration::from_secs(10);

/// The accessible names of the two lists, in the untranslated messages the test runs under.
const MAILBOXES: &str = "Mailboxes";
const MESSAGES: &str = "Messages";

/// Each list is a list node with its name, and holds a list item for each row it has realised,
/// with a name; a message row also has a description, and no child repeats the row's text.
fn the_lists_expose_their_roles_and_names() -> Result<(), Failed> {
    let mut application = TestApplication::start();
    let _program = TestProgram::filled(20, 500);
    let _main = load_main();
    let started = Instant::now();
    loop {
        run_loop(&mut application)?;
        let checked = check(&tree(&application));
        if checked.is_ok() || started.elapsed() >= LIMIT {
            return checked;
        }
    }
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
            if name == MESSAGES && row.description.is_empty() {
                return Err(format!("the message row {:?} has no description", row.name).into());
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
