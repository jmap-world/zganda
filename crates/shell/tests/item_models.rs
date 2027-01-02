// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Qt's model tester attached to each item model: each test starts the application object,
//! creates a model, attaches the tester and drives the model. The tester checks the model on
//! every signal and, in its `Fatal` mode, ends the process with the check that failed, which the
//! test runner reports as a failed test.
//!
//! Tests are named `tester::<model>::<scenario>`. nextest runs each in a process of its own, so a
//! test that ends the process takes no other test with it.
//!
//! The tests named `record::<scenario>` and `aggregate::<scenario>` check the objects QML binds
//! to one entity and to one count.
//!
//! The tests named `convert::<scenario>` check that what a view sends reaches a model as it was.
//!
//! The tests named `shell::<scenario>` check the objects the window's QML is bound to, each on a
//! program that runs on a store of its own.
//!
//! The test named `compiled_qml::<scenario>` checks that the window's QML was compiled to C++.
//!
//! The tests named `log::<scenario>` check what the program's events become in Qt's output and in
//! the log file.
//!
//! The tests named `stall::<scenario>` check the stall detector, which times how long the event
//! loop takes to answer, on the same application object.

#![forbid(unsafe_code)]

// The trials of each model and object, in files of their own beside this one.
#[path = "item_models/compiled_qml.rs"]
pub mod compiled_qml;
#[path = "item_models/convert.rs"]
pub mod convert;
#[path = "item_models/log.rs"]
pub mod log;
#[path = "item_models/mailbox_tree.rs"]
pub mod mailbox_tree;
#[path = "item_models/message_list.rs"]
pub mod message_list;
#[path = "item_models/objects.rs"]
pub mod objects;
#[path = "item_models/objects_shell.rs"]
pub mod objects_shell;

use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use cxx_qt::Threading as _;
use libtest_mimic::{Arguments, Trial};
use zganda_shell::kde::ffi::QCoreApplication;
use zganda_shell::model::message_list_model::qobject::message_list_new;
use zganda_shell::testing::app::TestApplication;
use zganda_shell::testing::stall::StallDetector;
use zganda_shell::testing::stall::ffi::stall_probe_new;
use zganda_shell::testing::tester::attach_tester;

fn main() -> ExitCode {
    let mut arguments = Arguments::from_args();
    // Qt's application object belongs to the thread that created it, and only one exists at a
    // time: with one thread, libtest-mimic runs every test on the main thread, one after another.
    arguments.test_threads = Some(1);
    let mut trials = vec![
        trial(
            "tester::message_list::an_empty_model_passes",
            an_empty_message_list_passes,
        ),
        trial(
            "stall::the_heartbeat_is_answered_on_offscreen",
            the_heartbeat_is_answered_on_offscreen,
        ),
        trial("stall::a_held_loop_is_recorded", a_held_loop_is_recorded),
        trial("stall::a_hold_under_way_is_seen", a_hold_under_way_is_seen),
    ];
    trials.extend(convert::trials());
    trials.extend(message_list::trials());
    trials.extend(mailbox_tree::trials());
    trials.extend(objects::trials());
    trials.extend(objects_shell::trials());
    trials.extend(compiled_qml::trials());
    trials.extend(log::trials());
    // A fault a trial plants is then a warning of Qt's, as it is in the window. A child of the log's
    // trials sets its own sinks.
    if !log::is_child() {
        zganda_shell::log::install(None);
    }
    libtest_mimic::run(&arguments, trials).exit_code()
}

/// A test run on the main thread. It has no failure of its own to return: a failed check of the
/// model tester ends the process, and a failed assertion panics; the runner reports either as
/// the test's failure.
fn trial(name: &str, scenario: fn()) -> Trial {
    Trial::test(name, move || {
        scenario();
        Ok(())
    })
}

/// The tester's checks on attaching, and on the events Qt has posted since, accept a list
/// with no rows.
fn an_empty_message_list_passes() {
    let application = TestApplication::start();
    let mut model = message_list_new();
    attach_tester(model.pin_mut());
    application.process_posted();
}

/// How long the loop runs, with nothing else to do, before another thread queues the closure
/// that ends it: long enough for many heartbeats.
const IDLE: Duration = Duration::from_millis(50);

/// How long a closure holds the GUI thread in the trials that plant a stall.
const HOLD: Duration = Duration::from_millis(60);

/// The least a planted hold is measured at: [`HOLD`] less the heartbeat's pause and the time
/// before the first heartbeat is sent, with room for a loaded machine.
const SEEN: Duration = Duration::from_millis(40);

/// The detector's heartbeat is answered on the `offscreen` platform. Whether the loop stalled is
/// not asserted: the detector measures wall time, and a loaded machine would make it fail.
fn the_heartbeat_is_answered_on_offscreen() {
    let mut application = TestApplication::start();
    let detector = StallDetector::install();
    let probe = stall_probe_new();
    let gui = probe.qt_thread();
    let ender = thread::spawn(move || {
        thread::sleep(IDLE);
        gui.queue(|_probe| QCoreApplication::exit(0))
            .expect("a closure can be queued to a live object");
    });
    assert_eq!(
        application.exec(),
        0_i32,
        "the loop ends with the code it was given"
    );
    ender
        .join()
        .expect("the thread that ends the loop does not panic");
    assert!(detector.turns() > 0, "the loop answered no heartbeat");
}

/// A closure that holds the GUI thread for [`HOLD`] is recorded as a stall, by the detector and
/// by the probe, once the loop is free again and has answered the heartbeat.
fn a_held_loop_is_recorded() {
    let mut application = TestApplication::start();
    let detector = StallDetector::install();
    detector.arm();
    let probe = stall_probe_new();
    probe.arm();
    let gui = probe.qt_thread();
    gui.queue(|_probe| thread::sleep(HOLD))
        .expect("a closure can be queued to a live object");
    let ender = thread::spawn(move || {
        thread::sleep(HOLD.saturating_add(IDLE));
        gui.queue(|_probe| QCoreApplication::exit(0))
            .expect("a closure can be queued to a live object");
    });
    assert_eq!(
        application.exec(),
        0_i32,
        "the loop ends with the code it was given"
    );
    ender
        .join()
        .expect("the thread that ends the loop does not panic");
    assert!(
        detector.stalls().iter().any(|stall| stall.length >= SEEN),
        "a hold of {HOLD:?} was not recorded as a stall of {SEEN:?} or more:\n{}",
        detector.report()
    );
    assert!(
        probe.stall_count() >= 1_i32,
        "the probe recorded no stall for a hold of {HOLD:?}"
    );
}

/// A hold is seen while it lasts: a closure that holds the GUI thread for [`HOLD`] and then
/// reads the probe, as a synchronous Qt Quick test would, finds the stall, though the loop has
/// not yet been free to answer the heartbeat.
fn a_hold_under_way_is_seen() {
    let mut application = TestApplication::start();
    let probe = stall_probe_new();
    probe.arm();
    let (seen, read) = mpsc::channel();
    probe
        .qt_thread()
        .queue(move |held_probe| {
            thread::sleep(HOLD);
            seen.send((held_probe.stall_count(), held_probe.longest_ms()))
                .expect("the test waits for what the probe saw");
            QCoreApplication::exit(0);
        })
        .expect("a closure can be queued to a live object");
    assert_eq!(
        application.exec(),
        0_i32,
        "the loop ends with the code it was given"
    );
    let (count, longest_ms) = read.recv().expect("the held closure sends what it saw");
    assert!(
        count >= 1_i32,
        "the probe saw no stall during a hold of {HOLD:?}"
    );
    assert!(
        longest_ms >= SEEN.as_secs_f64() * 1_000.0_f64,
        "the probe saw a longest hold of {longest_ms} ms during a hold of {HOLD:?}"
    );
}
