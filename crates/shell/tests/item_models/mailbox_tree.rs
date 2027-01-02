// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The mailbox tree under the model tester.
//!
//! Changes to the flat list of mailboxes arrive through a delivery as a reader thread would send
//! them, rows are expanded and collapsed as QML would ask, and after each step the model shows
//! what a tree arranged apart shows.

use std::collections::BTreeMap;
use std::io::{self, Write as _};
use std::sync::atomic::{AtomicUsize, Ordering};

use cxx::UniquePtr;
use cxx_qt::Threading as _;
use cxx_qt_lib::{QModelIndex, QPersistentModelIndex, QString, QVariant};
use libtest_mimic::Trial;
use proptest::prelude::{Just, Strategy, any, prop_oneof};
use proptest::strategy::ValueTree as _;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
use zganda_domain::diff::{Changed, Inserted, ListDiff, Moved, Removed, Reset};
use zganda_domain::entity::{Mailbox, MailboxParts};
use zganda_domain::id::Id;
use zganda_domain::kind::Kind;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_domain::number::{Row, RowCount};
use zganda_domain::text::MailboxName;
use zganda_models::delivery::{DELIVERY_BOUND, Deliverer, delivery};
use zganda_models::eager::EagerDiff;
use zganda_models::tree::{Arranged, TreeState};
use zganda_runtime::view::{EagerSent, RowFault};
use zganda_shell::model::mailbox_tree::{cycle_message, wake};
use zganda_shell::model::mailbox_tree_model::qobject::{MailboxTreeModel, mailbox_tree_new};
use zganda_shell::model::replay::runs;
use zganda_shell::model::tree_roles::TreeRole;
use zganda_shell::testing::app::TestApplication;
use zganda_shell::testing::spy::{ChangeSpy, DataChangedSpy};
use zganda_shell::testing::tester::attach_tester;
use zganda_testkit::generators::entity::mailbox;

/// How many seeds the generated trials run, each a trial of its own.
const SEEDS: u8 = 32;

/// The most mailboxes a drawn forest starts with: the tester walks the whole model on every
/// signal, so forests stay at a few hundred rows.
const MOST_ROWS: usize = 200;

/// The largest identifier drawn: a little more than the most rows, so that some parents are not
/// listed.
const LARGEST_ID: u64 = 240;

/// The most steps drawn after the starting forest.
const MOST_STEPS: usize = 40;

/// The trials of the mailbox tree.
pub fn trials() -> Vec<Trial> {
    let mut trials: Vec<Trial> = (0..SEEDS)
        .map(|seed| {
            Trial::test(
                format!("tester::mailbox_tree::random_steps_seed_{seed}"),
                move || {
                    random_steps(seed);
                    Ok(())
                },
            )
        })
        .collect();
    trials.push(super::trial(
        "tester::mailbox_tree::loading_until_the_view_first_answers",
        loading_until_the_view_first_answers,
    ));
    trials.push(super::trial(
        "tester::mailbox_tree::a_cycle_is_shown_at_the_top",
        a_cycle_is_shown_at_the_top,
    ));
    trials.push(super::trial(
        "tester::mailbox_tree::a_collapse_from_a_slot_during_a_change_is_ignored",
        a_collapse_from_a_slot_during_a_change_is_ignored,
    ));
    trials.push(super::trial(
        "tester::mailbox_tree::a_change_of_selection_announces_two_rows",
        a_change_of_selection_announces_two_rows,
    ));
    trials.push(super::trial(
        "tester::mailbox_tree::a_damaged_mailbox_sits_at_the_top_with_its_children_under_it",
        a_damaged_mailbox_sits_at_the_top_with_its_children_under_it,
    ));
    trials.push(super::trial(
        "tester::mailbox_tree::mailbox_at_gives_the_row_s_identifier",
        mailbox_at_gives_the_row_s_identifier,
    ));
    trials.push(super::trial(
        "tester::mailbox_tree::the_selected_name_follows_the_selection_and_a_rename",
        the_selected_name_follows_the_selection_and_a_rename,
    ));
    trials
}

/// The flat list: each mailbox's identifier and the parent it names.
type Flat = Vec<(Id<Mailbox>, Option<Id<Mailbox>>)>;

/// What a step did.
enum Taken {
    /// What the change did to the reference's visible rows.
    Arranged(Arranged<Mailbox>),
    /// The step cannot be taken on the list as it is.
    Skipped,
}

/// One drawn step. Row numbers are scaled into the list when the step is taken.
#[derive(Debug, Clone)]
enum Step {
    Insert {
        at: u32,
        id: Id<Mailbox>,
        parent: Option<Id<Mailbox>>,
    },
    Remove {
        at: u32,
        count: u32,
    },
    Reparent {
        at: u32,
        parent: Option<Id<Mailbox>>,
    },
    Move {
        from: u32,
        to: u32,
    },
    Collapse(u32),
    Expand(u32),
}

fn id() -> impl Strategy<Value = Id<Mailbox>> {
    (1..=LARGEST_ID).prop_map(|raw| Id::from_raw(raw).expect("a drawn identifier is not zero"))
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        (any::<u32>(), id(), proptest::option::of(id()))
            .prop_map(|(at, id, parent)| Step::Insert { at, id, parent }),
        (any::<u32>(), 1..=3_u32).prop_map(|(at, count)| Step::Remove { at, count }),
        (any::<u32>(), proptest::option::of(id()))
            .prop_map(|(at, parent)| Step::Reparent { at, parent }),
        (any::<u32>(), any::<u32>()).prop_map(|(from, to)| Step::Move { from, to }),
        any::<u32>().prop_map(Step::Collapse),
        any::<u32>().prop_map(Step::Expand),
        Just(Step::Collapse(0)),
    ]
}

/// A forest of distinct identifiers, each naming a parent among the drawn identifiers or none,
/// so that absent parents and cycles both occur.
fn forest() -> impl Strategy<Value = Flat> {
    let every: Vec<Id<Mailbox>> = (1..=LARGEST_ID)
        .map(|raw| Id::from_raw(raw).expect("a drawn identifier is not zero"))
        .collect();
    (
        Just(every).prop_shuffle(),
        proptest::collection::vec(proptest::option::of(id()), 0..=MOST_ROWS),
    )
        .prop_map(|(ids, parents)| ids.into_iter().zip(parents).collect())
}

/// A runner drawing from `seed` alone, so that a failing trial is replayed by its name.
fn runner(seed: u8) -> TestRunner {
    let mut bytes = [0_u8; 32];
    bytes.fill(seed);
    TestRunner::new_with_rng(
        Config::default(),
        TestRng::from_seed(RngAlgorithm::ChaCha, &bytes),
    )
}

fn draw<S: Strategy>(runner: &mut TestRunner, strategy: &S) -> S::Value {
    strategy
        .new_tree(runner)
        .expect("the strategy draws a value")
        .current()
}

/// `raw` scaled into `0..=most`.
fn scaled(raw: u32, most: usize) -> usize {
    let wide = usize::try_from(raw).expect("a u32 fits in a usize");
    wide.checked_rem(most.checked_add(1).expect("a short list's length"))
        .expect("one more than a length is not zero")
}

fn row(index: usize) -> Row {
    Row::new(u32::try_from(index).expect("a short list's row")).expect("a short list's row")
}

fn count(rows: usize) -> RowCount {
    RowCount::new(u32::try_from(rows).expect("a short run")).expect("a run of at least one row")
}

fn qt_row(row: usize) -> i32 {
    i32::try_from(row).expect("a test tree fits in Qt's int")
}

/// The mailbox tree under the tester, connected to a delivery, and a tree arranged apart from
/// the same changes, which the model must match.
struct Harness {
    application: TestApplication,
    model: UniquePtr<MailboxTreeModel>,
    deliverer: Deliverer<EagerSent<Mailbox>>,
    reference: TreeState<Mailbox, Mailbox>,
    /// The mailbox every row is made from, under the row's own identifier, name and parent.
    template: Mailbox,
}

impl Harness {
    fn start(template: Mailbox) -> Self {
        let application = TestApplication::start();
        let mut model = mailbox_tree_new();
        attach_tester(model.pin_mut());
        let (deliverer, inbox) = delivery(DELIVERY_BOUND);
        model.pin_mut().attach(inbox);
        application.process_posted();
        Self {
            application,
            model,
            deliverer,
            reference: TreeState::new(),
            template,
        }
    }

    /// The template under `id`, naming `parent`.
    fn mailbox(&self, id: Id<Mailbox>, parent: Option<Id<Mailbox>>) -> Mailbox {
        let template = &self.template;
        Mailbox::new(MailboxParts {
            id,
            account: template.account(),
            parent,
            // A name of its own, so that a row read from another mailbox shows.
            name: MailboxName::typed(&format!("mailbox {}", id.get()))
                .expect("a short name is a mailbox name"),
            role: template.role().cloned(),
            sort_order: template.sort_order(),
            rights: template.rights(),
            subscription: template.subscription(),
        })
        .expect("a mailbox that does not name itself as its parent")
    }

    /// `diff` with the content of `rows`.
    fn change(
        &self,
        diff: &ListDiff<Mailbox>,
        rows: &[(Id<Mailbox>, Option<Id<Mailbox>>)],
    ) -> EagerDiff<Mailbox, Mailbox> {
        EagerDiff {
            diff: diff.clone(),
            rows: rows
                .iter()
                .map(|(id, parent)| (*id, self.mailbox(*id, *parent)))
                .collect(),
        }
    }

    /// Sends `sent` as a view's thread would and lets the GUI thread replay it.
    fn send(&self, sent: EagerSent<Mailbox>) {
        let thread = self.model.qt_thread();
        assert!(
            self.deliverer.try_send(sent, || wake(&thread)).is_ok(),
            "the inbox has room"
        );
        self.application.process_posted();
    }

    /// Sends `diff` with `rows` as a view's thread would, lets the GUI thread replay it, and
    /// applies the same change to the reference.
    fn deliver(
        &mut self,
        diff: &ListDiff<Mailbox>,
        rows: &[(Id<Mailbox>, Option<Id<Mailbox>>)],
    ) -> Arranged<Mailbox> {
        let EagerDiff {
            diff: sent,
            rows: content,
        } = self.change(diff, rows);
        self.send(EagerSent {
            diff: sent,
            rows: content.into_iter().map(|(id, row)| (id, Ok(row))).collect(),
        });
        let change = self.change(diff, rows);
        self.reference.apply(change)
    }

    /// Runs `step` on the model and on the reference, and checks that a view's persistent index
    /// of each row follows it, that `dataChanged` named the rows the reference changed, and that
    /// the model then shows what the reference shows.
    fn take(&mut self, flat: &mut Flat, step: &Step) {
        let before = self.reference.rows().to_vec();
        let held: Vec<QPersistentModelIndex> = (0..before.len())
            .map(|at| {
                QPersistentModelIndex::from(&self.model.index(
                    qt_row(at),
                    0,
                    &QModelIndex::default(),
                ))
            })
            .collect();
        let mut spy = DataChangedSpy::on(&*self.model);
        let Taken::Arranged(arranged) = self.run(flat, step) else {
            return;
        };
        let named: Vec<(i32, i32)> = runs(&arranged.changed)
            .into_iter()
            .map(|(first, last)| (qt_row(first), qt_row(last)))
            .collect();
        assert_eq!(
            spy.take(),
            named,
            "dataChanged names the rows whose values changed"
        );
        let after: BTreeMap<Id<Mailbox>, usize> = self
            .reference
            .rows()
            .iter()
            .enumerate()
            .map(|(at, shown)| (shown.id, at))
            .collect();
        for (shown, index) in before.iter().zip(held) {
            match after.get(&shown.id) {
                Some(&at) => assert_eq!(
                    index.row(),
                    qt_row(at),
                    "a view's index of {:?} follows it to row {at}",
                    shown.id,
                ),
                None => assert!(
                    !index.is_valid(),
                    "a view's index of {:?}, which left, is invalid",
                    shown.id,
                ),
            }
        }
        self.check();
    }

    /// Runs `step`, unless it cannot be taken.
    fn run(&mut self, flat: &mut Flat, step: &Step) -> Taken {
        let len = flat.len();
        match *step {
            Step::Insert {
                at: raw,
                id,
                parent,
            } => {
                if flat.iter().any(|(listed, _)| *listed == id) {
                    return Taken::Skipped;
                }
                let named = parent.filter(|up| *up != id);
                let at = scaled(raw, len);
                flat.insert(at, (id, named));
                let inserted = Inserted::new(row(at), (id, Vec::new()).into()).expect("one row");
                Taken::Arranged(self.deliver(&ListDiff::Inserted(inserted), &[(id, named)]))
            }
            Step::Remove {
                at: raw,
                count: drawn,
            } => {
                let Some(last) = len.checked_sub(1) else {
                    return Taken::Skipped;
                };
                let at = scaled(raw, last);
                let room = len.checked_sub(at).expect("a row is before the end");
                let rows = usize::try_from(drawn).expect("a short run").min(room);
                drop(flat.drain(at..at.checked_add(rows).expect("a short run")));
                let removed = Removed::new(row(at), count(rows)).expect("a run");
                Taken::Arranged(self.deliver(&ListDiff::Removed(removed), &[]))
            }
            Step::Reparent { at: raw, parent } => {
                let Some(last) = len.checked_sub(1) else {
                    return Taken::Skipped;
                };
                let at = scaled(raw, last);
                let Some(entry) = flat.get_mut(at) else {
                    return Taken::Skipped;
                };
                let id = entry.0;
                entry.1 = parent.filter(|up| *up != id);
                let named = entry.1;
                let changed = Changed::new(row(at), count(1)).expect("one row");
                Taken::Arranged(self.deliver(&ListDiff::Changed(changed), &[(id, named)]))
            }
            Step::Move {
                from: raw_from,
                to: raw_to,
            } => {
                let Some(last) = len.checked_sub(1) else {
                    return Taken::Skipped;
                };
                let from = scaled(raw_from, last);
                let to = scaled(raw_to, last);
                if from == to {
                    return Taken::Skipped;
                }
                let moving = flat.remove(from);
                flat.insert(to, moving);
                let moved = Moved::new(row(from), count(1), row(to)).expect("a move");
                Taken::Arranged(self.deliver(&ListDiff::Moved(moved), &[]))
            }
            // A row one past the end is drawn too: QML may ask for a row that has just left.
            Step::Collapse(raw) => {
                let at = scaled(raw, self.reference.rows().len());
                self.model.pin_mut().collapse(qt_row(at));
                Taken::Arranged(self.reference.collapse(at))
            }
            Step::Expand(raw) => {
                let at = scaled(raw, self.reference.rows().len());
                self.model.pin_mut().expand(qt_row(at));
                Taken::Arranged(self.reference.expand(at))
            }
        }
    }

    /// The model shows the reference's rows, and each row's roles read as the reference has them.
    fn check(&self) {
        let rows = self.reference.rows();
        assert_eq!(
            self.model.rows(),
            rows,
            "the model's rows are the reference's"
        );
        assert_eq!(
            self.model.row_count(&QModelIndex::default()),
            qt_row(rows.len()),
            "rowCount is the reference's"
        );
        for (at, shown) in rows.iter().enumerate() {
            let content = self
                .reference
                .content(at)
                .expect("a visible row has content");
            assert_eq!(
                self.text(at, TreeRole::Name),
                content.name().as_str(),
                "the name"
            );
            assert_eq!(
                self.text(at, TreeRole::Role),
                content.role().map_or("", MailboxRole::as_str),
                "the role's text"
            );
            assert_eq!(
                self.read(at, TreeRole::Depth).value::<i32>(),
                Some(i32::try_from(shown.depth).expect("a shallow tree")),
                "the depth"
            );
            assert_eq!(
                self.read(at, TreeRole::Expanded).value::<bool>(),
                Some(shown.expanded),
                "whether expanded"
            );
            assert_eq!(
                self.read(at, TreeRole::HasChildren).value::<bool>(),
                Some(shown.has_children),
                "whether it has children"
            );
        }
    }

    /// The value of `role` at `row`, as a view reads it.
    fn read(&self, row: usize, role: TreeRole) -> QVariant {
        let index = self.model.index(qt_row(row), 0, &QModelIndex::default());
        self.model.data(&index, role.qt())
    }

    /// The text of `role` at `row`.
    fn text(&self, row: usize, role: TreeRole) -> String {
        self.read(row, role)
            .value::<QString>()
            .expect("a text role is a string")
            .to_string()
    }
}

/// A drawn forest and steps, including expansions and collapses, each taken under the tester;
/// after each, the model shows what a tree arranged apart shows, a view's persistent indexes
/// follow their rows, and `dataChanged` names the rows whose values changed.
fn random_steps(seed: u8) {
    // A process that the tester ends cannot shrink its case, so the seed is printed first; the
    // trial's name replays it.
    writeln!(io::stdout().lock(), "seed {seed}").unwrap_or_default();
    let mut runner = runner(seed);
    let start = draw(&mut runner, &forest());
    let steps = draw(
        &mut runner,
        &proptest::collection::vec(step(), 0..=MOST_STEPS),
    );
    let mut harness = Harness::start(draw(&mut runner, &mailbox()));
    let mut flat: Flat = start
        .into_iter()
        .map(|(id, parent)| (id, parent.filter(|up| *up != id)))
        .collect();
    let reset = Reset::new(flat.iter().map(|(id, _)| *id).collect()).expect("a drawn list");
    drop(harness.deliver(&ListDiff::Reset(reset), &flat.clone()));
    harness.check();
    for step in &steps {
        harness.take(&mut flat, step);
    }
}

/// Each row the model shows, as its identifier and depth.
fn depths(harness: &Harness) -> Vec<(Id<Mailbox>, u32)> {
    harness
        .model
        .rows()
        .iter()
        .map(|row| (row.id, row.depth))
        .collect()
}

fn mailbox_id(raw: u64) -> Id<Mailbox> {
    Id::from_raw(raw).expect("a test identifier is not zero")
}

/// Two mailboxes naming each other as parent, and a third under one of them: both of the cycle
/// are shown at the top level, the third nests, the cycle is reported once however often it is
/// sent, and again after it clears and returns.
fn a_cycle_is_shown_at_the_top() {
    let mut runner = runner(0);
    let mut harness = Harness::start(draw(&mut runner, &mailbox()));
    let (one, two, three) = (mailbox_id(1), mailbox_id(2), mailbox_id(3));
    let looped = [(one, Some(two)), (two, Some(one)), (three, Some(one))];
    let reset = |rows: &[(Id<Mailbox>, Option<Id<Mailbox>>)]| {
        ListDiff::Reset(Reset::new(rows.iter().map(|(id, _)| *id).collect()).expect("three rows"))
    };
    let arranged = harness.deliver(&reset(&looped), &looped);
    harness.check();
    assert_eq!(
        depths(&harness),
        [(one, 0), (three, 1), (two, 0)],
        "both of the cycle are at the top; the row under one of them nests"
    );
    assert_eq!(
        arranged.cycle.map(|found| found.rows),
        Some(2),
        "two rows lie on the cycle"
    );
    assert_eq!(
        harness.model.cycle_reported(),
        Some(2),
        "the cycle is reported"
    );
    assert_eq!(harness.model.cycle_lines(), 1, "one line is written");
    assert_eq!(
        cycle_message(2),
        "2 mailboxes form a cycle of parents and are shown at the top level",
        "the line written",
    );
    let unchanged = Changed::new(row(2), count(1)).expect("one row");
    drop(harness.deliver(&ListDiff::Changed(unchanged), &[(three, Some(one))]));
    assert_eq!(
        harness.model.cycle_reported(),
        Some(2),
        "the same cycle stays reported"
    );
    assert_eq!(harness.model.cycle_lines(), 1, "and is not written again");
    let broken = Changed::new(row(0), count(1)).expect("one row");
    drop(harness.deliver(&ListDiff::Changed(broken), &[(one, None)]));
    harness.check();
    assert_eq!(
        harness.model.cycle_reported(),
        None,
        "the cycle has cleared"
    );
    assert_eq!(
        depths(&harness),
        [(one, 0), (two, 1), (three, 1)],
        "once the cycle is broken, both rows nest under the top one"
    );
    let again = Changed::new(row(0), count(1)).expect("one row");
    drop(harness.deliver(&ListDiff::Changed(again), &[(one, Some(two))]));
    assert_eq!(
        harness.model.cycle_reported(),
        Some(2),
        "the cycle is reported again when it returns"
    );
    assert_eq!(harness.model.cycle_lines(), 2, "a second line is written");
    harness.check();
}

/// How many times the slot below ran.
static SLOT_RUNS: AtomicUsize = AtomicUsize::new(0);

/// A slot that collapses the third row whenever the model emits.
fn collapse_third(model: core::pin::Pin<&mut MailboxTreeModel>) {
    let _: usize = SLOT_RUNS.fetch_add(1, Ordering::Relaxed);
    model.collapse(2);
}

/// A slot that collapses a row while the model is still telling its views of a change, from
/// inside an end call or a `dataChanged`, is ignored: the views were told of rows that would no
/// longer be there.
///
/// Mailboxes `top`, `moving` under it, `middle`, `under`, and `last` under `under` show in that
/// order. `moving` moves under `under`, to row 3, and rows 0 and 3 change, two separate runs. A
/// collapse of `under` (row 2) after the move would leave three rows, and the second run would
/// name row 3, past the end, which the tester refuses.
fn a_collapse_from_a_slot_during_a_change_is_ignored() {
    let mut runner = runner(0);
    let mut harness = Harness::start(draw(&mut runner, &mailbox()));
    let [top, moving, middle, under, last] = [1, 2, 3, 4, 5].map(mailbox_id);
    let rows = [
        (top, None),
        (moving, Some(top)),
        (middle, None),
        (under, None),
        (last, Some(under)),
    ];
    let reset = Reset::new(rows.iter().map(|(id, _)| *id).collect()).expect("five rows");
    drop(harness.deliver(&ListDiff::Reset(reset), &rows));
    harness.check();
    harness.model.on_emitted(collapse_third);
    let reparent = Changed::new(row(1), count(1)).expect("one row");
    let arranged = harness.deliver(&ListDiff::Changed(reparent), &[(moving, Some(under))]);
    assert_eq!(arranged.changed, [0, 3], "two separate runs change");
    assert!(
        SLOT_RUNS.load(Ordering::Relaxed) > 0,
        "the slot ran during the change"
    );
    harness.check();
    assert!(
        harness.model.rows().iter().all(|shown| shown.expanded),
        "the collapse asked for during the change was ignored"
    );
    harness.model.pin_mut().collapse(2);
    drop(harness.reference.collapse(2));
    harness.check();
    assert!(
        harness
            .model
            .rows()
            .get(2)
            .is_some_and(|shown| !shown.expanded),
        "once the change is shown, a collapse is taken"
    );
}

/// A reset to `rows` top-level mailboxes, numbered from 1.
fn listing(rows: u64) -> (Harness, Vec<Id<Mailbox>>) {
    let mut runner = runner(0);
    let mut harness = Harness::start(draw(&mut runner, &mailbox()));
    let ids: Vec<Id<Mailbox>> = (1..=rows).map(mailbox_id).collect();
    let flat: Flat = ids.iter().map(|&id| (id, None)).collect();
    let reset = Reset::new(ids.clone()).expect("a short list");
    drop(harness.deliver(&ListDiff::Reset(reset), &flat));
    (harness, ids)
}

/// Selecting another mailbox announces the row that lost the selection and the row that gained
/// it, each by the role `selected` alone; selecting the selected one announces nothing.
fn a_change_of_selection_announces_two_rows() {
    let (mut harness, ids) = listing(3);
    let mut spy = DataChangedSpy::on(&*harness.model);
    let selected = |row: i32| vec![(row, row, vec![TreeRole::Selected.qt()])];
    let [first, last] = [ids.first().copied(), ids.last().copied()];
    harness.model.pin_mut().set_selected(first);
    assert_eq!(
        spy.take_with_roles(),
        selected(0_i32),
        "the one row selected"
    );
    harness.model.pin_mut().set_selected(last);
    assert_eq!(
        spy.take_with_roles(),
        [selected(0_i32), selected(2_i32)].concat(),
        "the old row, then the new"
    );
    let flags: Vec<Option<bool>> = (0..3)
        .map(|row| harness.read(row, TreeRole::Selected).value::<bool>())
        .collect();
    assert_eq!(
        flags,
        [Some(false), Some(false), Some(true)],
        "the last row alone"
    );
    harness.model.pin_mut().set_selected(last);
    assert!(spy.take().is_empty(), "nothing changed");
    harness.model.pin_mut().set_selected(Some(mailbox_id(9)));
    assert_eq!(
        spy.take_with_roles(),
        selected(2_i32),
        "a mailbox that is not shown has no row to announce"
    );
    harness.model.pin_mut().set_selected(None);
    assert!(spy.take().is_empty(), "neither mailbox is shown");
}

/// The tree is loading from the view's attachment to its first change, even one to no rows.
fn loading_until_the_view_first_answers() {
    let mut runner = runner(0);
    let mut harness = Harness::start(draw(&mut runner, &mailbox()));
    assert!(*harness.model.loading(), "the view has not answered");
    let mut changed = ChangeSpy::on_model(&*harness.model, c"2loadingChanged()");
    let none = || EagerSent {
        diff: ListDiff::Reset(Reset::new(Vec::new()).expect("no rows are few")),
        rows: Vec::new(),
    };
    harness.send(none());
    assert!(!*harness.model.loading(), "the view has no mailboxes");
    assert_eq!(changed.take(), 1, "one change");
    harness.send(none());
    assert_eq!(
        changed.take(),
        0,
        "a later change is not an answer to the attachment"
    );
    let (_deliverer, inbox) = delivery(DELIVERY_BOUND);
    harness.model.pin_mut().attach(inbox);
    assert!(*harness.model.loading(), "another view has not answered");
    assert_eq!(changed.take(), 1, "one change");
    harness.model.pin_mut().detach();
    assert!(!*harness.model.loading(), "the view is gone");
    assert_eq!(changed.take(), 1, "one change");
}

/// The name of the selected mailbox is that of the mailbox, shown or under a closed row, and is
/// empty with none selected or while the tree has none of that identifier.
fn the_selected_name_follows_the_selection_and_a_rename() {
    let mut runner = runner(0);
    let mut harness = Harness::start(draw(&mut runner, &mailbox()));
    let [top, child] = [1, 2].map(mailbox_id);
    let mut spy = ChangeSpy::on_model(&*harness.model, c"2selectedNameChanged()");
    harness.model.pin_mut().set_selected(Some(child));
    assert_eq!(selected_name(&harness), "", "the tree has no mailbox yet");
    assert_eq!(spy.take(), 0, "nothing was named");

    harness.send(EagerSent {
        diff: ListDiff::Reset(Reset::new(vec![top, child]).expect("two rows")),
        rows: vec![
            (top, Ok(harness.mailbox(top, None))),
            (child, Ok(harness.mailbox(child, Some(top)))),
        ],
    });
    assert_eq!(
        selected_name(&harness),
        "mailbox 2",
        "the selection was waiting for it"
    );
    assert_eq!(spy.take(), 1, "the name arrived once");

    harness.model.pin_mut().collapse(0);
    assert_eq!(
        selected_name(&harness),
        "mailbox 2",
        "a closed row hides it only"
    );
    assert_eq!(spy.take(), 0, "the name is what it was");

    let renamed = |name: &str| EagerSent {
        diff: ListDiff::Changed(Changed::new(row(1), count(1)).expect("one row")),
        rows: vec![(child, Ok(named(&harness.mailbox(child, Some(top)), name)))],
    };
    let sent = renamed("Archive");
    harness.send(sent);
    assert_eq!(selected_name(&harness), "Archive", "the new name");
    assert_eq!(spy.take(), 1, "it changed once");

    harness.model.pin_mut().set_selected(Some(top));
    assert_eq!(selected_name(&harness), "mailbox 1", "the other mailbox");
    assert_eq!(spy.take(), 1, "it changed once");
    harness.model.pin_mut().set_selected(None);
    assert_eq!(selected_name(&harness), "", "none is selected");
    assert_eq!(spy.take(), 1, "it changed once");

    harness.model.pin_mut().set_selected(Some(child));
    harness.send(EagerSent {
        diff: ListDiff::Changed(Changed::new(row(1), count(1)).expect("one row")),
        rows: vec![(
            child,
            Err(RowFault {
                kind: Kind::Mailbox,
                id: 2,
            }),
        )],
    });
    assert_eq!(selected_name(&harness), "", "a damaged mailbox has no name");
    assert_eq!(spy.take(), 2, "the name came and went");

    harness.model.pin_mut().set_selected(Some(top));
    let _: usize = spy.take();
    harness.send(EagerSent {
        diff: ListDiff::Removed(Removed::new(row(0), count(1)).expect("a run")),
        rows: Vec::new(),
    });
    assert_eq!(selected_name(&harness), "", "the selected one was removed");
    assert_eq!(spy.take(), 1, "the name went with it");

    harness.send(EagerSent {
        diff: ListDiff::Reset(Reset::new(vec![top]).expect("one row")),
        rows: vec![(top, Ok(harness.mailbox(top, None)))],
    });
    assert_eq!(selected_name(&harness), "mailbox 1", "it came back");
    assert_eq!(spy.take(), 1, "it changed once");
    harness.model.pin_mut().detach();
    assert_eq!(selected_name(&harness), "", "the tree has none");
    assert_eq!(spy.take(), 1, "it changed once");
}

fn selected_name(harness: &Harness) -> String {
    harness.model.selected_name().to_string()
}

/// `mailbox` under the name `name`.
fn named(mailbox: &Mailbox, name: &str) -> Mailbox {
    Mailbox::new(MailboxParts {
        id: mailbox.id(),
        account: mailbox.account(),
        parent: mailbox.parent(),
        name: MailboxName::typed(name).expect("a short name is a mailbox name"),
        role: mailbox.role().cloned(),
        sort_order: mailbox.sort_order(),
        rights: mailbox.rights(),
        subscription: mailbox.subscription(),
    })
    .expect("a mailbox that does not name itself as its parent")
}

/// A mailbox that could not be read has no name and no role, sits at the top level whatever its
/// parent was, and keeps its children under it.
fn a_damaged_mailbox_sits_at_the_top_with_its_children_under_it() {
    let mut runner = runner(0);
    let harness = Harness::start(draw(&mut runner, &mailbox()));
    let [top, damaged, child] = [1, 2, 3].map(mailbox_id);
    let fault = RowFault {
        kind: Kind::Mailbox,
        id: 2,
    };
    harness.send(EagerSent {
        diff: ListDiff::Reset(Reset::new(vec![top, damaged, child]).expect("three rows")),
        rows: vec![
            (top, Ok(harness.mailbox(top, None))),
            (damaged, Err(fault)),
            (child, Ok(harness.mailbox(child, Some(damaged)))),
        ],
    });
    assert_eq!(
        depths(&harness),
        [(top, 0), (damaged, 0), (child, 1)],
        "the damaged one is at the top"
    );
    let flags: Vec<Option<bool>> = (0..3)
        .map(|row| harness.read(row, TreeRole::Damaged).value::<bool>())
        .collect();
    assert_eq!(
        flags,
        [Some(false), Some(true), Some(false)],
        "one is damaged"
    );
    assert_eq!(harness.text(1, TreeRole::Name), "", "no name");
    assert_eq!(harness.text(1, TreeRole::Role), "", "no role");
    assert_eq!(
        harness.read(1, TreeRole::HasChildren).value::<bool>(),
        Some(true),
        "its child is under it"
    );
}

/// `mailbox_at` gives the identifier of the row, and none for a row outside the tree.
fn mailbox_at_gives_the_row_s_identifier() {
    let (harness, ids) = listing(3);
    let found: Vec<Option<Id<Mailbox>>> = [-1_i32, 0_i32, 2_i32, 3_i32]
        .into_iter()
        .map(|row| harness.model.mailbox_at(row))
        .collect();
    assert_eq!(
        found,
        [None, ids.first().copied(), ids.last().copied(), None],
        "the ends of the tree and past each"
    );
}
