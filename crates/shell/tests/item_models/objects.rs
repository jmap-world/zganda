// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The record and aggregate objects: what a source sends through a delivery is shown on their
//! properties, and a connection to their one change signal sees every property already written.

use std::sync::mpsc::{self, Receiver};

use cxx_qt::Threading as _;
use libtest_mimic::Trial;
use proptest::strategy::{Strategy as _, ValueTree as _};
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
use zganda_domain::diff::{AggregateDiff, Presence, RecordDiff};
use zganda_domain::entity::{Header, Message};
use zganda_domain::kind::Kind;
use zganda_domain::number::Count;
use zganda_models::delivery::{DELIVERY_BOUND, delivery};
use zganda_runtime::view::{Fetched, RecordSent, RowFault};
use zganda_shell::model::aggregate_object::qobject::aggregate_new;
use zganda_shell::model::record_object::qobject::record_new;
use zganda_shell::model::{aggregate, record};
use zganda_shell::testing::app::TestApplication;
use zganda_testkit::generators::entity::message;

/// The trials of the record and the aggregate.
pub fn trials() -> Vec<Trial> {
    vec![
        super::trial(
            "record::both_fields_change_before_one_signal",
            both_fields_change_before_one_signal,
        ),
        super::trial(
            "record::a_damaged_record_is_present_and_empty",
            a_damaged_record_is_present_and_empty,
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

/// What a view sends a record whose entity is `entity`, or is absent.
const fn sent(entity: Option<Fetched<Message>>) -> RecordSent<Message> {
    let presence = if entity.is_some() {
        Presence::Present
    } else {
        Presence::Absent
    };
    RecordSent {
        diff: RecordDiff::Reset(presence),
        entity,
    }
}

/// A record whose message could not be read exists, and shows no subject.
fn a_damaged_record_is_present_and_empty() {
    let application = TestApplication::start();
    let mut object = record_new();
    let (deliverer, inbox) = delivery(DELIVERY_BOUND);
    object.pin_mut().connect(inbox);
    let thread = object.qt_thread();
    let (present, _subject) = message_with_subject();
    assert!(
        deliverer
            .try_send(sent(Some(Ok(present))), || record::wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
    application.process_posted();
    let fault = RowFault {
        kind: Kind::Message,
        id: 1,
    };
    assert!(
        deliverer
            .try_send(sent(Some(Err(fault))), || record::wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
    application.process_posted();
    assert!(*object.present(), "the record is present");
    assert_eq!(object.subject().to_string(), "", "and has no subject");
}

/// Everything a connection saw, oldest first.
fn seen<T>(receiver: &Receiver<T>) -> Vec<T> {
    receiver.try_iter().collect()
}

/// What a connection saw at one emission: both properties as it read them.
type Emission = (bool, String);

/// A record that becomes present and then absent: a connection to `changed` reads both
/// properties and finds them both already written, and `changed` fires once per arrival that
/// changes anything.
fn both_fields_change_before_one_signal() {
    let application = TestApplication::start();
    let mut object = record_new();
    let (sender, receiver) = mpsc::channel::<Emission>();
    let _changed = object.pin_mut().on_changed(move |shown| {
        sender
            .send((*shown.present(), shown.subject().to_string()))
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
    assert!(
        deliverer
            .try_send(sent(Some(Ok(present))), || record::wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
    application.process_posted();
    assert_eq!(
        seen(&receiver),
        [(true, subject.clone())],
        "one signal, which sees both properties new"
    );
    assert!(*object.present(), "the record is present");
    assert_eq!(
        object.subject().to_string(),
        subject,
        "the subject is shown"
    );
    assert!(
        deliverer
            .try_send(sent(None), || record::wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
    application.process_posted();
    assert_eq!(
        seen(&receiver),
        [(false, String::new())],
        "one signal, which sees both properties cleared"
    );
    assert!(
        deliverer
            .try_send(sent(None), || record::wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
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
    let _connection = object.pin_mut().on_changed(move |shown| {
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
    assert!(
        deliverer
            .try_send(reset(41), || aggregate::wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
    assert!(
        deliverer
            .try_send(reset(42), || aggregate::wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
    application.process_posted();
    assert_eq!(
        seen(&receiver),
        [42_i64],
        "one emission shows the newest count"
    );
    assert!(
        deliverer
            .try_send(reset(0), || aggregate::wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
    application.process_posted();
    assert_eq!(*object.count(), 0_i64, "the reset to zero is shown");
    assert_eq!(seen(&receiver), [0_i64], "the reset emitted once");
}
