// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Qt's model tester attached to each item model: each test starts the application object,
//! creates a model, attaches the tester and drives the model. The tester checks the model on
//! every signal and, in its `Fatal` mode, ends the process with the check that failed, which the
//! test runner reports as a failed test.
//!
//! Tests are named `tester::<model>::<scenario>`. nextest runs each in a process of its own, so a
//! test that ends the process takes no other test with it.
//!
//! The tests named `stall::<scenario>` check the stall detector, which times how long the event
//! loop takes to answer, on the same application object.

#![forbid(unsafe_code)]

use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use cxx_qt::Threading as _;
use libtest_mimic::{Arguments, Trial};
use zganda_shell::kde::ffi::QCoreApplication;
use zganda_shell::model::message_list::qobject::message_list_new;
use zganda_shell::testing::app::TestApplication;
use zganda_shell::testing::stall::StallDetector;
use zganda_shell::testing::stall::ffi::stall_probe_new;
use zganda_shell::testing::tester::attach_tester;

fn main() -> ExitCode {
    let mut arguments = Arguments::from_args();
    // Qt's application object belongs to the thread that created it, and only one exists at a
    // time: with one thread, libtest-mimic runs every test on the main thread, one after another.
    arguments.test_threads = Some(1);
    let trials = vec![
        trial(
            "tester::message_list::an_empty_model_passes",
            an_empty_message_list_passes,
        ),
        trial(
            "stall::the_heartbeat_is_answered_on_offscreen",
            the_heartbeat_is_answered_on_offscreen,
        ),
    ];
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

/// How many closures the event loop runs at once, on its first turn.
const QUEUED: usize = 10;

/// How long the loop then runs, with nothing else to do, before another thread queues the
/// closure that ends it: long enough for many heartbeats.
const IDLE: Duration = Duration::from_millis(50);

/// The detector's heartbeat is answered on the `offscreen` platform, and a loop that only runs
/// closures of a few microseconds is never held past the limit. The probe, which Qt Quick tests
/// read, agrees with the detector.
fn the_heartbeat_is_answered_on_offscreen() {
    let mut application = TestApplication::start();
    let detector = StallDetector::install();
    detector.arm();
    let probe = stall_probe_new();
    probe.arm();
    let gui = probe.qt_thread();
    for _ in 0..QUEUED {
        gui.queue(|_probe| {})
            .expect("a closure can be queued to a live object");
    }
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
    assert!(
        detector.stalls().is_empty(),
        "the loop stalled:\n{}",
        detector.report()
    );
    assert_eq!(
        probe.stall_count(),
        0_i32,
        "the probe saw stalls:\n{}",
        probe.report()
    );
}
