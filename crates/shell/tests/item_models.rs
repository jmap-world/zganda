// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Qt's model tester attached to each item model: each test starts the application object,
//! creates a model, attaches the tester and drives the model. The tester checks the model on
//! every signal and, in its `Fatal` mode, ends the process with the check that failed, which the
//! test runner reports as a failed test.
//!
//! Tests are named `tester::<model>::<scenario>`. nextest runs each in a process of its own, so a
//! test that ends the process takes no other test with it.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use libtest_mimic::{Arguments, Trial};
use zganda_shell::model::message_list::qobject::message_list_new;
use zganda_shell::testing::app::TestApplication;
use zganda_shell::testing::tester::attach_tester;

fn main() -> ExitCode {
    let mut arguments = Arguments::from_args();
    // Qt's application object belongs to the thread that created it, and only one exists at a
    // time: with one thread, libtest-mimic runs every test on the main thread, one after another.
    arguments.test_threads = Some(1);
    let trials = vec![tester_trial(
        "tester::message_list::an_empty_model_passes",
        an_empty_message_list_passes,
    )];
    libtest_mimic::run(&arguments, trials).exit_code()
}

/// A test of the model tester. It has no failure of its own to return: a failed check ends the
/// process, which the runner reports as the test's failure.
fn tester_trial(name: &str, scenario: fn()) -> Trial {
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
