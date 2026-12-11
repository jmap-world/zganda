// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The record and aggregate objects: what a source sends through a delivery is shown on their
//! properties, and a connection to any of their change signals sees every property already
//! written.

use std::sync::mpsc::{self, Receiver};

use cxx_qt::Threading as _;
use libtest_mimic::Trial;
use proptest::strategy::{Strategy as _, ValueTree as _};
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
use zganda_domain::diff::AggregateDiff;
use zganda_domain::entity::{Header, Message};
use zganda_domain::number::Count;
use zganda_models::delivery::{DELIVERY_BOUND, delivery};
use zganda_models::port::RecordArrival;
use zganda_shell::model::aggregate::qobject::aggregate_new;
use zganda_shell::model::record::qobject::record_new;
use zganda_shell::model::{aggregate, record};
use zganda_shell::testing::app::TestApplication;
use zganda_testkit::generators::entity::message;

/// The trials of the record and the aggregate.
pub fn trials() -> Vec<Trial> {
    vec![
        super::trial(
            "record::both_fields_are_written_before_either_signal",
            both_fields_are_written_before_either_signal,
        ),
        super::trial("aggregate::a_count_reset_is_shown", a_count_reset_is_shown),
    ]
}

/// A message drawn from a fixed seed, with a subject present and not empty.
fn message_with_subject() -> (Message, String) {
    let mut runner = TestRunner::new_with_rng(
        Config::default(),
        TestRng::from_seed(RngAlgorithm::ChaCha, &[0_u8; 32]),
    );
    loop {
        let drawn = message()
            .new_tree(&mut runner)
            .expect("the strategy draws a message")
            .current();
        if let Header::Present(subject) = drawn.envelope().subject()
            && !subject.as_str().is_empty()
        {
            let text = subject.as_str().to_owned();
            return (drawn, text);
        }
    }
}

/// Everything a connection saw, oldest first.
fn seen<T>(receiver: &Receiver<T>) -> Vec<T> {
    receiver.try_iter().collect()
}

/// Which of the record's signals a connection heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Heard {
    Present,
    Subject,
}

/// What a connection saw at one emission: the signal, and both properties as it read them.
type Emission = (Heard, bool, String);

/// The emissions of one arrival, in an order that does not depend on which signal went first.
fn sorted(mut emissions: Vec<Emission>) -> Vec<Emission> {
    emissions.sort();
    emissions
}

/// A record that becomes present and then absent: a connection to either signal reads both
/// properties and finds them both already written, and each signal whose value changed fires
/// once per arrival.
fn both_fields_are_written_before_either_signal() {
    let application = TestApplication::start();
    let mut object = record_new();
    let (sender, receiver) = mpsc::channel::<Emission>();
    let on_subject = sender.clone();
    let _present = object.pin_mut().on_present_changed(move |shown| {
        sender
            .send((
                Heard::Present,
                *shown.present(),
                shown.subject().to_string(),
            ))
            .expect("the test reads what the connection saw");
    });
    let _subject = object.pin_mut().on_subject_changed(move |shown| {
        on_subject
            .send((
                Heard::Subject,
                *shown.present(),
                shown.subject().to_string(),
            ))
            .expect("the test reads what the connection saw");
    });
    let (deliverer, inbox) = delivery(DELIVERY_BOUND);
    object.pin_mut().connect(inbox);
    application.process_posted();
    assert!(
        seen(&receiver).is_empty(),
        "nothing arrived, nothing changed"
    );
    let thread = object.qt_thread();
    let (present, subject) = message_with_subject();
    deliverer.send(RecordArrival::Present(present), || record::wake(&thread));
    application.process_posted();
    assert_eq!(
        sorted(seen(&receiver)),
        [
            (Heard::Present, true, subject.clone()),
            (Heard::Subject, true, subject.clone()),
        ],
        "each signal fires once, and each sees both properties new"
    );
    assert!(*object.present(), "the record is present");
    assert_eq!(
        object.subject().to_string(),
        subject,
        "the subject is shown"
    );
    deliverer.send(RecordArrival::Absent, || record::wake(&thread));
    application.process_posted();
    assert_eq!(
        sorted(seen(&receiver)),
        [
            (Heard::Present, false, String::new()),
            (Heard::Subject, false, String::new()),
        ],
        "each signal fires once, and each sees both properties cleared"
    );
    deliverer.send(RecordArrival::Absent, || record::wake(&thread));
    application.process_posted();
    assert!(
        seen(&receiver).is_empty(),
        "an arrival that changes nothing emits nothing"
    );
}

/// A count that rises and is then reset to zero is shown each time, with one emission per drain.
fn a_count_reset_is_shown() {
    let application = TestApplication::start();
    let mut object = aggregate_new();
    let (sender, receiver) = mpsc::channel();
    let _connection = object.pin_mut().on_count_changed(move |shown| {
        sender
            .send(*shown.count())
            .expect("the test reads what the connection saw");
    });
    let (deliverer, inbox) = delivery(DELIVERY_BOUND);
    object.pin_mut().connect(inbox);
    application.process_posted();
    assert_eq!(*object.count(), 0_i64, "a count starts at zero");
    let thread = object.qt_thread();
    let reset = |count: u64| AggregateDiff::Reset(Count::new(count));
    deliverer.send(reset(41), || aggregate::wake(&thread));
    deliverer.send(reset(42), || aggregate::wake(&thread));
    application.process_posted();
    assert_eq!(
        seen(&receiver),
        [42_i64],
        "one emission shows the newest count"
    );
    deliverer.send(reset(0), || aggregate::wake(&thread));
    application.process_posted();
    assert_eq!(*object.count(), 0_i64, "the reset to zero is shown");
    assert_eq!(seen(&receiver), [0_i64], "the reset emitted once");
}
