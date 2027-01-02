// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The message list under the model tester: diffs and rows arrive through a delivery as a
//! reader thread would send them, and the rows the list asks for are answered with generated
//! messages.

use core::cell::{Cell, RefCell};
use core::pin::Pin;
use std::collections::BTreeMap;
use std::io::{self, Write as _};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

use cxx::UniquePtr;
use cxx_qt::Threading as _;
use cxx_qt_lib::{QModelIndex, QPersistentModelIndex, QVariant};
use libtest_mimic::Trial;
use proptest::strategy::{Strategy, ValueTree as _};
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
use zganda_domain::diff::{Inserted, ListDiff, Moved, Reset, apply};
use zganda_domain::entity::{Message, MessageParts};
use zganda_domain::id::Id;
use zganda_domain::kind::Kind;
use zganda_domain::number::{Row, RowCount};
use zganda_domain::view::ViewDefinition;
use zganda_models::bracket::Bracket;
use zganda_models::delivery::{DELIVERY_BOUND, Deliverer, delivery};
use zganda_models::port::{Request, RequestSink};
use zganda_runtime::view::{ListSent, RowFault};
use zganda_shell::model::message_list::wake;
use zganda_shell::model::message_list_model::qobject::{MessageListModel, message_list_new};
use zganda_shell::model::replay::{Replayer, Signal, replay};
use zganda_shell::model::roles::Role;
use zganda_shell::testing::app::TestApplication;
use zganda_shell::testing::spy::{ChangeSpy, DataChangedSpy, ResetSpy};
use zganda_shell::testing::tester::attach_tester;
use zganda_testkit::generators::diff::long_list_and_fitting_diffs;
use zganda_testkit::generators::entity::message;

/// How many seeds the generated trials run, each a trial of its own.
const SEEDS: u8 = 32;

/// The most rows a generated list starts with: the tester walks the whole model on every
/// signal, so lists stay at a few hundred rows.
const MOST_ROWS: u32 = 300;

/// The trials of the message list.
pub fn trials() -> Vec<Trial> {
    let mut trials: Vec<Trial> = (0..SEEDS)
        .map(|seed| {
            Trial::test(
                format!("tester::message_list::random_diffs_seed_{seed}"),
                move || {
                    random_diffs(seed);
                    Ok(())
                },
            )
        })
        .collect();
    trials.push(super::trial(
        "tester::message_list::moves_to_both_ends",
        moves_to_both_ends,
    ));
    trials.push(super::trial(
        "tester::message_list::loading_until_the_view_first_answers",
        loading_until_the_view_first_answers,
    ));
    trials.push(super::trial(
        "tester::message_list::rows_arrive_after_placeholders",
        rows_arrive_after_placeholders,
    ));
    trials.push(super::trial(
        "tester::message_list::a_refused_request_is_offered_again",
        a_refused_request_is_offered_again,
    ));
    trials.push(super::trial(
        "tester::message_list::attached_again_it_shows_only_the_new_view",
        attached_again_it_shows_only_the_new_view,
    ));
    trials.push(super::trial(
        "tester::message_list::detached_it_is_empty",
        detached_it_is_empty,
    ));
    trials.push(super::trial(
        "tester::message_list::a_damaged_row_has_empty_roles_and_says_so",
        a_damaged_row_has_empty_roles_and_says_so,
    ));
    trials.push(super::trial(
        "tester::replay::borrows_only_between_begin_and_end",
        borrows_only_between_begin_and_end,
    ));
    trials
}

/// Where the list's requests go: a channel the test reads. The first `refusals` offers are
/// refused, as a source with no room refuses them, and their identifiers go to `refused`.
struct Sink {
    accepted: Sender<Request<Message>>,
    refused: Sender<Vec<Id<Message>>>,
    refusals: Arc<AtomicUsize>,
}

impl RequestSink<Message> for Sink {
    fn offer(&self, request: Request<Message>) -> Result<(), Request<Message>> {
        let refuse = self
            .refusals
            .try_update(Ordering::AcqRel, Ordering::Acquire, |left| {
                left.checked_sub(1)
            })
            .is_ok();
        if refuse {
            // The send fails only once the test has stopped reading, when nothing is checked.
            drop(self.refused.send(request.ids().to_vec()));
            return Err(request);
        }
        self.accepted.send(request).map_err(|refused| refused.0)
    }
}

/// A message list under the tester, attached to a delivery and a request channel, as to a view.
struct Harness {
    application: TestApplication,
    model: UniquePtr<MessageListModel>,
    deliverer: Deliverer<ListSent<Message>>,
    requests: Receiver<Request<Message>>,
    /// The identifiers of each request the sink refused.
    refused: Receiver<Vec<Id<Message>>>,
    /// How many offers the sink is still to refuse.
    refusals: Arc<AtomicUsize>,
    /// The content every answered row is made from, under the row's own identifier.
    template: Message,
}

impl Harness {
    fn start(template: Message) -> Self {
        Self::refusing(template, 0)
    }

    /// A harness whose sink refuses the first `refusals` requests.
    fn refusing(template: Message, refusals: usize) -> Self {
        let application = TestApplication::start();
        let mut model = message_list_new();
        attach_tester(model.pin_mut());
        let (deliverer, inbox) = delivery(DELIVERY_BOUND);
        let Made {
            sink,
            requests,
            refused,
            refusals: left,
        } = sink(refusals);
        model.pin_mut().attach(view(1), inbox, Box::new(sink));
        application.process_posted();
        Self {
            application,
            model,
            deliverer,
            requests,
            refused,
            refusals: left,
            template,
        }
    }

    /// The identifiers of every request accepted since the last call.
    fn asked(&self) -> Vec<Vec<Id<Message>>> {
        self.requests
            .try_iter()
            .map(|request| request.ids().to_vec())
            .collect()
    }

    /// Sends `sent` as a view's thread would and lets the GUI thread replay it.
    fn deliver(&self, sent: ListSent<Message>) {
        let thread = self.model.qt_thread();
        assert!(
            self.deliverer.try_send(sent, || wake(&thread)).is_ok(),
            "the inbox has room"
        );
        self.application.process_posted();
    }

    /// Delivers `diff` to a list that shows `before`, and checks that a view's persistent index
    /// of each row follows the row: Qt moves persistent indexes as the bracket's rows say, so a
    /// bracket that names other rows than the diff changes leaves an index on another row. A reset
    /// invalidates every index; a change moves none.
    fn deliver_diff(&self, before: &[Id<Message>], diff: ListDiff<Message>) {
        let held: Vec<QPersistentModelIndex> = (0..before.len())
            .map(|row| {
                QPersistentModelIndex::from(&self.model.index(
                    qt_row(row),
                    0,
                    &QModelIndex::default(),
                ))
            })
            .collect();
        let reset = matches!(diff, ListDiff::Reset(_));
        self.deliver(ListSent::Diff(diff));
        let after: BTreeMap<Id<Message>, usize> = self
            .model
            .row_ids()
            .into_iter()
            .enumerate()
            .map(|(row, id)| (id, row))
            .collect();
        for (id, index) in before.iter().zip(held) {
            match after.get(id) {
                Some(&row) if !reset => assert_eq!(
                    index.row(),
                    qt_row(row),
                    "a view's index of {id:?} follows it to row {row}",
                ),
                Some(_) | None => assert!(
                    !index.is_valid(),
                    "a view's index of {id:?}, which the diff removed or reset, is invalid",
                ),
            }
        }
    }

    /// Answers every request sent so far with a message for each identifier asked for.
    fn answer_requests(&self) {
        let asked: Vec<Id<Message>> = self
            .requests
            .try_iter()
            .flat_map(|request| request.ids().to_vec())
            .collect();
        if !asked.is_empty() {
            let rows = asked.into_iter().map(|id| (id, Ok(self.row(id)))).collect();
            self.deliver(ListSent::Rows(rows));
        }
    }

    /// The template's content under `id`.
    fn row(&self, id: Id<Message>) -> Message {
        let template = &self.template;
        Message::new(MessageParts {
            id,
            account: template.account(),
            thread: template.thread(),
            mailboxes: template.mailboxes().clone(),
            keywords: template.keywords().clone(),
            size: template.size(),
            received_at: template.received_at(),
            attachments: template.attachments(),
            preview: template.preview().clone(),
            envelope: template.envelope().clone(),
        })
        .expect("the template's parts make a message")
    }

    /// The value of `role` at `row`, as a view reads it.
    fn read(&self, row: usize, role: Role) -> QVariant {
        let index = self.model.index(qt_row(row), 0, &QModelIndex::default());
        self.model.data(&index, role.qt())
    }

    /// Whether `row` shows a loaded message.
    fn loaded(&self, row: usize) -> bool {
        self.read(row, Role::Loaded)
            .value::<bool>()
            .expect("`loaded` is a boolean")
    }
}

/// A sink, with the channels that receive what it takes and what it refuses, and the count of
/// the offers it is still to refuse.
struct Made {
    sink: Sink,
    requests: Receiver<Request<Message>>,
    refused: Receiver<Vec<Id<Message>>>,
    refusals: Arc<AtomicUsize>,
}

/// A sink that refuses the first `refusals` requests.
fn sink(refusals: usize) -> Made {
    let (accepted, requests) = mpsc::channel();
    let (refused_sender, refused) = mpsc::channel();
    let left = Arc::new(AtomicUsize::new(refusals));
    Made {
        sink: Sink {
            accepted,
            refused: refused_sender,
            refusals: Arc::clone(&left),
        },
        requests,
        refused,
        refusals: left,
    }
}

fn qt_row(row: usize) -> i32 {
    i32::try_from(row).expect("a test list fits in Qt's int")
}

/// `raw` as a message's identifier.
fn message_id(raw: Id<()>) -> Id<Message> {
    Id::from_raw(raw.get().get()).expect("an identifier is not zero")
}

/// `diff` over the identifiers of messages: the generator draws identifiers of no kind.
fn of_messages(diff: &ListDiff<()>) -> ListDiff<Message> {
    match diff {
        ListDiff::Inserted(inserted) => {
            let (first, rest) = inserted.ids().split_first();
            let ids = (
                message_id(*first),
                rest.iter().copied().map(message_id).collect::<Vec<_>>(),
            );
            ListDiff::Inserted(
                Inserted::new(inserted.at(), ids.into()).expect("the insertion fitted before"),
            )
        }
        ListDiff::Removed(removed) => ListDiff::Removed(*removed),
        ListDiff::Moved(moved) => ListDiff::Moved(*moved),
        ListDiff::Changed(changed) => ListDiff::Changed(*changed),
        ListDiff::Reset(reset) => ListDiff::Reset(
            Reset::new(reset.ids().iter().copied().map(message_id).collect())
                .expect("the reset fitted before"),
        ),
    }
}

/// A runner drawing from `seed` alone, so that a failing trial is replayed by its name.
#[must_use]
pub fn runner(seed: u8) -> TestRunner {
    let mut bytes = [0_u8; 32];
    bytes.fill(seed);
    TestRunner::new_with_rng(
        Config::default(),
        TestRng::from_seed(RngAlgorithm::ChaCha, &bytes),
    )
}

/// A value of `strategy`, drawn by `runner`.
///
/// # Panics
///
/// When the strategy cannot draw a value.
pub fn draw<S: Strategy>(runner: &mut TestRunner, strategy: &S) -> S::Value {
    strategy
        .new_tree(runner)
        .expect("the strategy draws a value")
        .current()
}

/// Rows a view would read after a step: both ends and the middle.
fn rows_read(len: usize) -> Vec<usize> {
    let Some(last) = len.checked_sub(1) else {
        return Vec::new();
    };
    let mut rows = vec![0, last.div_euclid(2), last];
    rows.dedup();
    rows
}

/// A generated list and diffs, each delivered and replayed under the tester, with a view's
/// persistent index of every row checked to follow its row. After each step a view reads three
/// rows, which shows placeholders and asks for them, and the requests are
/// answered; the model's identifiers then equal the list the domain's own `apply` gives, and the
/// rows read are loaded.
fn random_diffs(seed: u8) {
    // A process that the tester ends cannot shrink its case, so the seed is printed first; the
    // trial's name replays it.
    writeln!(io::stdout().lock(), "seed {seed}").unwrap_or_default();
    let mut runner = runner(seed);
    let (start, diffs) = draw(&mut runner, &long_list_and_fitting_diffs(MOST_ROWS));
    let harness = Harness::start(draw(&mut runner, &message()));
    let first =
        Reset::new(start.iter().copied().map(message_id).collect()).expect("a drawn list is short");
    let mut reference: Vec<Id<Message>> = Vec::new();
    for diff in core::iter::once(ListDiff::Reset(first)).chain(diffs.iter().map(of_messages)) {
        let before = reference.clone();
        apply(&mut reference, &diff).expect("a drawn diff fits the list");
        harness.deliver_diff(&before, diff);
        assert_eq!(
            harness.model.row_ids(),
            reference,
            "the model's rows are the domain's"
        );
        let read = rows_read(reference.len());
        for &row in &read {
            drop(harness.read(row, Role::Sender));
        }
        harness.application.process_posted();
        harness.answer_requests();
        for &row in &read {
            assert!(harness.loaded(row), "row {row} is loaded once answered");
        }
    }
}

fn row(number: u32) -> Row {
    Row::new(number).expect("a test row is at most the largest")
}

fn count(number: u32) -> RowCount {
    RowCount::new(number).expect("a test count is from one to the most")
}

/// The identifiers `1..=rows` of messages.
fn numbered(rows: u64) -> Vec<Id<Message>> {
    (1..=rows)
        .map(|raw| Id::from_raw(raw).expect("identifiers are numbered from one"))
        .collect()
}

/// A list of `rows` numbered messages under the tester, its first message made from seed 0.
fn listing(rows: u64) -> Harness {
    refusing_listing(rows, 0)
}

/// [`listing`], with a sink that refuses the first `refusals` requests.
fn refusing_listing(rows: u64, refusals: usize) -> Harness {
    let mut runner = runner(0);
    let harness = Harness::refusing(draw(&mut runner, &message()), refusals);
    harness.deliver(ListSent::Diff(ListDiff::Reset(
        Reset::new(numbered(rows)).expect("a short list"),
    )));
    harness
}

/// Moves to the very ends: a run moved down to the end is placed before the row count, and one
/// moved up to row 0 before row 0; `beginMoveRows` accepts both, the tester accepts both, and a
/// view's indexes follow the rows.
fn moves_to_both_ends() {
    let harness = listing(5);
    let ids = numbered(5);
    let down = Moved::new(row(0), count(2), row(3)).expect("a move down to the end");
    harness.deliver_diff(&ids, ListDiff::Moved(down));
    let moved_down: Vec<Id<Message>> = [2, 3, 4, 0, 1]
        .into_iter()
        .filter_map(|at: usize| ids.get(at).copied())
        .collect();
    assert_eq!(
        harness.model.row_ids(),
        moved_down,
        "the first two rows are now last"
    );
    let up = Moved::new(row(3), count(2), row(0)).expect("a move up to row 0");
    harness.deliver_diff(&moved_down, ListDiff::Moved(up));
    assert_eq!(
        harness.model.row_ids(),
        ids,
        "the last two rows are first again"
    );
}

/// The list is loading from the view's attachment to its first change, even one to no rows.
fn loading_until_the_view_first_answers() {
    let mut harness = Harness::start(draw(&mut runner(0), &message()));
    assert!(*harness.model.loading(), "the view has not answered");
    let mut changed = ChangeSpy::on_model(&*harness.model, c"2loadingChanged()");
    harness.deliver_diff(
        &[],
        ListDiff::Reset(Reset::new(Vec::new()).expect("no rows are few")),
    );
    assert!(!*harness.model.loading(), "the view has no rows");
    assert_eq!(changed.take(), 1, "one change");
    harness.deliver_diff(
        &[],
        ListDiff::Reset(Reset::new(numbered(2)).expect("a short list")),
    );
    assert_eq!(
        changed.take(),
        0,
        "a later change is not an answer to the attachment"
    );
    harness.model.pin_mut().detach();
    assert!(!*harness.model.loading(), "nothing is asked for");
    let (_deliverer, inbox) = delivery(DELIVERY_BOUND);
    harness
        .model
        .pin_mut()
        .attach(view(2), inbox, Box::new(sink(0).sink));
    assert!(*harness.model.loading(), "another view has not answered");
    assert_eq!(changed.take(), 1, "one change");
    harness.model.pin_mut().detach();
    assert!(!*harness.model.loading(), "the view is gone");
}

/// A row not held shows a placeholder and is asked for; its answer loads it, and `dataChanged`
/// names that row alone.
fn rows_arrive_after_placeholders() {
    let harness = listing(3);
    let mut spy = DataChangedSpy::on(&*harness.model);
    assert!(!harness.loaded(0), "row 0 is a placeholder until answered");
    assert_eq!(
        harness
            .read(0, Role::Subject)
            .value::<cxx_qt_lib::QString>()
            .map(|subject| subject.to_string()),
        Some(String::new()),
        "a placeholder's subject is an empty string",
    );
    harness.application.process_posted();
    let asked: Vec<Vec<Id<Message>>> = harness
        .requests
        .try_iter()
        .map(|request| request.ids().to_vec())
        .collect();
    let first = numbered(1);
    assert_eq!(asked, vec![first.clone()], "one request names row 0");
    assert!(spy.take().is_empty(), "nothing has changed yet");
    let rows = first
        .into_iter()
        .map(|id| (id, Ok(harness.row(id))))
        .collect();
    harness.deliver(ListSent::Rows(rows));
    assert!(harness.loaded(0), "row 0 is loaded once answered");
    assert_eq!(
        spy.take(),
        vec![(0_i32, 0_i32)],
        "dataChanged named row 0 alone, once"
    );
}

/// A request the view refuses is offered again on a later turn of the event loop, with no
/// further read of a row, until it is taken.
fn a_refused_request_is_offered_again() {
    let harness = refusing_listing(3, 2);
    let ids = numbered(2);
    assert!(!harness.loaded(0), "row 0 is a placeholder");
    assert!(!harness.loaded(1), "row 1 is a placeholder");
    for _ in 0_i32..5_i32 {
        harness.application.process_posted();
    }
    let refused: Vec<Vec<Id<Message>>> = harness.refused.try_iter().collect();
    assert_eq!(
        refused,
        vec![ids.clone(), ids.clone()],
        "both refusals were of the rows asked for"
    );
    assert_eq!(
        harness.asked(),
        vec![ids],
        "the third offer was taken, and no fourth was made"
    );
}

/// A list of 100 rows, ten of them held, with a refused request still to be offered again and
/// changes of its view still to be drained, is attached to a view of three rows: it is emptied
/// in one reset, shows the three rows of the new view, asks it for those rows alone, and nothing
/// sent to the first inbox reaches it.
fn attached_again_it_shows_only_the_new_view() {
    let mut harness = listing(100);
    for row in 0..10 {
        drop(harness.read(row, Role::Sender));
    }
    harness.application.process_posted();
    harness.answer_requests();
    assert!(harness.loaded(9), "ten rows are held");
    harness.refusals.store(1, Ordering::Release);
    drop(harness.read(50, Role::Sender));
    harness.application.process_posted();
    assert_eq!(
        harness.refused.try_iter().count(),
        1,
        "row 50 is refused, and the call that offers it again is queued"
    );
    let thread = harness.model.qt_thread();
    assert!(
        harness
            .deliverer
            .try_send(
                ListSent::Diff(ListDiff::Reset(
                    Reset::new(numbered(100)).expect("a short list"),
                )),
                || wake(&thread),
            )
            .is_ok(),
        "the inbox has room"
    );

    let mut resets = ResetSpy::on(&*harness.model);
    let (deliverer, inbox) = delivery(DELIVERY_BOUND);
    let three: Vec<Id<Message>> = numbered(103).split_off(100);
    assert!(
        deliverer
            .try_send(
                ListSent::Diff(ListDiff::Reset(
                    Reset::new(three.clone()).expect("a short list"),
                )),
                || {},
            )
            .is_ok(),
        "the inbox has room"
    );
    let Made {
        sink: second,
        requests,
        refused: _,
        refusals: _,
    } = sink(0);
    harness
        .model
        .pin_mut()
        .attach(view(2), inbox, Box::new(second));
    assert_eq!(
        resets.take(),
        2,
        "one reset empties the list, and one is the new view's own"
    );
    assert_eq!(
        harness.model.row_count(&QModelIndex::default()),
        3_i32,
        "three rows"
    );
    harness.requests = requests;
    let first = core::mem::replace(&mut harness.deliverer, deliverer);
    drop(harness.read(0, Role::Sender));
    harness.application.process_posted();
    let asked = harness.asked();
    assert!(!asked.is_empty(), "the new view is asked for its row");
    assert!(
        asked.iter().flatten().all(|id| three.contains(id)),
        "only rows of the new view are asked for: {asked:?}"
    );

    assert!(
        first
            .try_send(
                ListSent::Diff(ListDiff::Reset(
                    Reset::new(numbered(100)).expect("a short list"),
                )),
                || wake(&thread),
            )
            .is_ok(),
        "the inbox has room"
    );
    let late = numbered(1)
        .into_iter()
        .map(|id| (id, Ok(harness.row(id))))
        .collect();
    assert!(
        first
            .try_send(ListSent::Rows(late), || wake(&thread))
            .is_ok(),
        "the inbox has room"
    );
    harness.application.process_posted();
    assert_eq!(harness.model.row_ids(), three, "the first inbox is gone");
    assert!(
        !harness.loaded(0),
        "no row of the first view is held for the new one"
    );
}

/// A detached list is empty, and neither asks its view for rows nor takes what it sends.
fn detached_it_is_empty() {
    let mut harness = listing(5);
    drop(harness.read(0, Role::Sender));
    let mut resets = ResetSpy::on(&*harness.model);
    harness.model.pin_mut().detach();
    assert_eq!(resets.take(), 1, "detaching empties the list in one reset");
    assert_eq!(
        harness.model.row_count(&QModelIndex::default()),
        0_i32,
        "no row"
    );
    harness.application.process_posted();
    assert!(harness.asked().is_empty(), "the queued request is not sent");
    harness.deliver(ListSent::Diff(ListDiff::Reset(
        Reset::new(numbered(2)).expect("a short list"),
    )));
    assert_eq!(
        harness.model.row_count(&QModelIndex::default()),
        0_i32,
        "no row"
    );
}

/// A row whose message could not be read has the value of a placeholder for every role but
/// `damaged`, which is true for it alone.
fn a_damaged_row_has_empty_roles_and_says_so() {
    let harness = listing(3);
    let damaged = |row: usize| harness.read(row, Role::Damaged).value::<bool>();
    assert_eq!(damaged(0), Some(false), "a placeholder is not damaged");
    harness.application.process_posted();
    let mut spy = DataChangedSpy::on(&*harness.model);
    harness.deliver(ListSent::Rows(numbered(1).into_iter().map(fault).collect()));
    assert_eq!(
        spy.take_with_roles(),
        vec![(0_i32, 0_i32, Role::ALL.map(Role::qt).to_vec())],
        "the row is announced with every role"
    );
    assert_eq!(damaged(0), Some(true), "row 0 is damaged");
    for role in Role::ALL {
        if role != Role::Damaged {
            assert!(
                harness.read(0, role) == harness.read(1, role),
                "{role:?} of a damaged row is a placeholder's"
            );
        }
    }
    assert_eq!(damaged(1), Some(false), "row 1 is not damaged");
}

/// A list shows a view of three rows that cannot be read, which arrive two and then one, and is
/// then attached to another view, whose rows cannot be read either. The log's trials read what it
/// writes.
///
/// # Panics
///
/// When the model tester refuses the list, or the list does not take what it is sent.
pub fn damaged_rows_of_two_views() {
    let mut harness = listing(3);
    for row in 0..3 {
        drop(harness.read(row, Role::Damaged));
    }
    harness.application.process_posted();
    let mut ids = numbered(3);
    let last = ids.split_off(2);
    harness.deliver(ListSent::Rows(ids.into_iter().map(fault).collect()));
    harness.deliver(ListSent::Rows(last.into_iter().map(fault).collect()));

    let (deliverer, inbox) = delivery(DELIVERY_BOUND);
    let Made {
        sink: second,
        requests,
        refused: _,
        refusals: _,
    } = sink(0);
    harness
        .model
        .pin_mut()
        .attach(view(2), inbox, Box::new(second));
    harness.requests = requests;
    harness.deliverer = deliverer;
    harness.deliver(ListSent::Diff(ListDiff::Reset(
        Reset::new(numbered(2)).expect("a short list"),
    )));
    harness.deliver(ListSent::Rows(numbered(2).into_iter().map(fault).collect()));
}

/// The identifier of a view.
///
/// # Panics
///
/// When `raw` is zero, which no identifier is.
fn view(raw: u64) -> Id<ViewDefinition> {
    Id::from_raw(raw).expect("not zero")
}

/// The row of `id` as a row that cannot be read.
const fn fault(id: Id<Message>) -> (Id<Message>, Result<Message, RowFault>) {
    (
        id,
        Err(RowFault {
            kind: Kind::Message,
            id: id.get().get(),
        }),
    )
}

/// A model of no Qt type, whose Qt calls check that its state is not borrowed while they run.
#[derive(Debug, Default)]
struct Recorder {
    state: RefCell<Vec<u32>>,
    calls: RefCell<Vec<Signal>>,
    /// Whether every Qt call found the state free to borrow.
    free: Cell<bool>,
}

const fn recorder_state(model: &Recorder) -> &RefCell<Vec<u32>> {
    &model.state
}

fn recorder_signal(model: Pin<&mut Recorder>, signal: Signal) -> bool {
    let recorder = model.get_mut();
    let free = recorder.state.try_borrow_mut().is_ok();
    *recorder.free.get_mut() &= free;
    recorder.calls.get_mut().push(signal);
    true
}

const RECORDER: Replayer<Recorder, Vec<u32>> = Replayer {
    state: recorder_state,
    signal: recorder_signal,
};

/// `replay` reads the bracket under a shared borrow and changes the state under a mutable one,
/// each dropped before the next Qt call: Qt and the tester read the model from inside each call.
fn borrows_only_between_begin_and_end() {
    let mut model = Recorder {
        free: Cell::new(true),
        ..Recorder::default()
    };
    let insert = Bracket::Insert {
        first: 0_i32,
        last: 0_i32,
    };
    let applied = replay(
        Pin::new(&mut model),
        &RECORDER,
        |state| {
            assert!(state.is_empty(), "the bracket reads the state before");
            insert
        },
        |state| {
            state.push(1);
            state.len()
        },
    );
    assert_eq!(applied, 1, "replay returns what the change returned");
    let change = Bracket::Change {
        first: 0_i32,
        last: 0_i32,
    };
    let _: () = replay(
        Pin::new(&mut model),
        &RECORDER,
        |_state| change,
        |_state| (),
    );
    assert!(model.free.get(), "no Qt call ran under a borrow");
    assert_eq!(
        model.calls.take(),
        vec![
            Signal::Begin(insert),
            Signal::End(insert),
            Signal::Begin(change),
            Signal::End(change),
        ],
        "each change is bracketed, begin before end",
    );
    assert_eq!(model.state.take(), vec![1], "the change was applied once");
}
