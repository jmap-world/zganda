// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the store's live views are measured on: one function for each thing timed, each taking
//! the directory of a store, opening it, and returning how long the view took.
//!
//! The writer publishes a commit before it answers its caller, so a view's work can be over
//! before `commit` returns, and a time taken from the return would leave that work out. Each
//! scenario therefore takes the instant just before the call that commits (or that opens) and
//! returns two durations, [`Timed::to_return`], to the call's return, and [`Timed::to_last`], to
//! the arrival of the last item the change owes a view. A sink that records the instant of each
//! offer it takes shows when that item came. Where the change owes no view anything there is no
//! item to wait for, and `to_last` is to the return of [`Views::settle`] of the commit.
//!
//! A scenario that writes undoes its write before it returns, so that the next run finds what
//! this one found: it puts the messages back as they were, or destroys the ones it made. The
//! two scenarios on a mailbox list build a database of their own in a directory under the one
//! they are given, and keep it for the next call. The undone writes still grow the database's log
//! and use up identifiers, so a store is not byte for byte the same afterwards.
//!
//! The scenarios want a store of messages filed in one mailbox, unless one says otherwise, and
//! use [`COMMON`], a keyword of the generated corpus, and [`RARE`], which [`tag_rare`] gives.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use jiff::Timestamp;
use nonempty_collections::NEBTreeSet;
use zganda_domain::diff::{AggregateDiff, ListDiff};
use zganda_domain::entity::{Account, AccountParts, Mailbox, MailboxParts, Message, Subscription};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::mailbox_right::MailboxRights;
use zganda_domain::number::{Count, SortOrder};
use zganda_domain::server_ref::ServerRef;
use zganda_domain::service::{Service, Services};
use zganda_domain::text::{AccountName, MailboxName};
use zganda_domain::time::ReceivedAt;
use zganda_domain::view::{
    AggregateDefinition, Direction, EAGER_ROWS_MOST, KeywordCondition, ListView, MailboxFilter,
    MailboxSort, MessageFilter, MessageSort, MessageSortKey, ViewDefinition,
};
use zganda_store::bounds::{ASSIGN_MOST, BATCH_OPERATIONS_MOST};
use zganda_store::reader::Framed;
use zganda_store::views::source::{Frame as _, Source as _};
use zganda_store::{
    AssignList, Batch, EagerSent, IdList, ListSent, Operation, Reader, RecordSent, Seq, Sink,
    Store, TestOptions, ViewFault, Views, Writer,
};

use crate::generators::batch::write_empty_store;
use crate::message_copy::changed;

/// The keyword about seven in ten messages of the fixture carry, so that `Lacks` of it passes
/// about three in ten, the nearest the corpus comes to a third.
pub const COMMON: &str = "$seen";

/// A keyword the fixture does not have, which [`tag_rare`] gives to one message in a thousand.
///
/// The corpus's own rarest keyword is carried by one message in a hundred, which is too many for a
/// sparse list.
pub const RARE: &str = "zganda-rare";

/// How many messages apart [`tag_rare`] gives [`RARE`], and where it starts.
const RARE_EVERY: usize = 1_000;
const RARE_FROM: usize = 500;

/// The most messages one commit of a scenario puts, well inside the store's bound on a batch.
const PUT_PAGE: usize = 1_000;

/// The name of the directory under a scenario's own where the mailbox list's database is kept.
const MAILBOXES_DIRECTORY: &str = "mailboxes-database";

/// How a sink waits before it takes an item, so that a test can make one slow by a known time.
const NO_PAUSE: Duration = Duration::ZERO;

/// How long a scenario waited, from the instant just before its call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timed {
    /// To the return of the call that committed, or that opened the view.
    pub to_return: Duration,
    /// To the arrival of the last item the change owes, or for an opening of the whole first
    /// state. When nothing is owed, to the return of [`Views::settle`] of the commit.
    pub to_last: Duration,
    /// The items the sinks took after the instant, a measure of how much the change owed.
    pub offers: usize,
    /// The identifiers the resets among them carried together: the rows of a first state.
    pub listed: usize,
}

/// Whether the file the store is in has been read before the opening is timed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warmth {
    /// The store was just opened and no view has read it: SQLite's cache is empty. The
    /// operating system's cache is not emptied.
    Cold,
    /// The same view was opened and closed once before.
    Warm,
}

/// Which of the two keywords a test names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// [`COMMON`].
    Common,
    /// [`RARE`].
    Rare,
}

/// The keyword test of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Test {
    /// No test: every message of the mailbox.
    Plain,
    /// The messages that carry the keyword.
    Has(Which),
    /// The messages that do not.
    Lacks(Which),
}

/// A list of the mailbox's messages by time of reception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    /// The keyword test.
    pub test: Test,
    /// The direction of the order.
    pub direction: Direction,
}

impl Shape {
    /// The plain list, oldest first.
    pub const PLAIN: Self = Self {
        test: Test::Plain,
        direction: Direction::Ascending,
    };

    /// The sparse list: the messages that carry [`RARE`], oldest first.
    pub const SPARSE: Self = Self {
        test: Test::Has(Which::Rare),
        direction: Direction::Ascending,
    };
}

/// Which list a change is absorbed by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// [`Shape::PLAIN`].
    Plain,
    /// [`Shape::SPARSE`].
    Sparse,
}

impl Listing {
    /// The list this names.
    const fn shape(self) -> Shape {
        match self {
            Self::Plain => Shape::PLAIN,
            Self::Sparse => Shape::SPARSE,
        }
    }
}

/// What a record view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Record {
    /// A message.
    Message,
    /// A mailbox.
    Mailbox,
}

/// The median and the slowest of a number of commits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spread {
    /// The commits timed.
    pub samples: usize,
    /// The median commit.
    pub median: Duration,
    /// The slowest commit.
    pub slowest: Duration,
}

impl Spread {
    /// The spread of `samples`, which are not empty.
    fn of(mut samples: Vec<Duration>) -> Self {
        samples.sort_unstable();
        Self {
            samples: samples.len(),
            median: samples
                .get(samples.len().div_euclid(2))
                .copied()
                .expect("a spread is made of at least one sample"),
            slowest: samples
                .last()
                .copied()
                .expect("a spread is made of at least one sample"),
        }
    }
}

/// The commits of [`writer_beside_snapshots`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Beside {
    /// With a list open and the views thread kept busy by requests for rows.
    pub with_views: Spread,
    /// With no view open.
    pub alone: Spread,
}

/// What a sink was offered, and when it took it.
struct Offer {
    at: Instant,
    /// Whether the item was rows that were asked for.
    rows: bool,
    /// The identifiers a reset carried.
    ids: usize,
}

/// What the sinks of one scenario took, and how a view ended.
#[derive(Clone, Default)]
struct Log {
    offers: Arc<Mutex<Vec<Offer>>>,
    fault: Arc<Mutex<Option<ViewFault>>>,
}

impl Log {
    /// How many items were taken so far.
    fn mark(&self) -> usize {
        self.offers.lock().expect("the log is not poisoned").len()
    }

    /// The offers taken after the first `mark`, as the instant of the last of `kind` and the
    /// number and the identifiers of all of them.
    fn since(&self, mark: usize, only_rows: bool) -> (Option<Instant>, usize, usize) {
        let held = self.offers.lock().expect("the log is not poisoned");
        let taken = held.get(mark..).unwrap_or_default();
        let found = (
            taken
                .iter()
                .rev()
                .find(|offer| offer.rows || !only_rows)
                .map(|offer| offer.at),
            taken.len(),
            taken.iter().map(|offer| offer.ids).sum(),
        );
        drop(held);
        found
    }

    /// Stops the scenario when a view ended with a fault, which nothing measured would mean.
    fn assert_no_fault(&self) {
        assert!(
            self.fault
                .lock()
                .expect("the log is not poisoned")
                .is_none(),
            "a view ended with a fault"
        );
    }
}

/// What an item says of itself to the log.
trait Carries {
    /// Whether it is rows that were asked for.
    fn rows(&self) -> bool;
    /// The identifiers it carries as a whole new list.
    fn ids(&self) -> usize;
}

/// The identifiers a diff carries when it is a reset.
fn reset_ids<K>(diff: &ListDiff<K>) -> usize {
    match diff {
        ListDiff::Reset(reset) => reset.ids().len(),
        ListDiff::Inserted(_)
        | ListDiff::Removed(_)
        | ListDiff::Moved(_)
        | ListDiff::Changed(_) => 0,
    }
}

impl<K> Carries for ListSent<K> {
    fn rows(&self) -> bool {
        match self {
            Self::Rows(_) => true,
            Self::Diff(_) => false,
        }
    }

    fn ids(&self) -> usize {
        match self {
            Self::Rows(_) => 0,
            Self::Diff(diff) => reset_ids(diff),
        }
    }
}

impl<K> Carries for EagerSent<K> {
    fn rows(&self) -> bool {
        false
    }

    fn ids(&self) -> usize {
        reset_ids(&self.diff)
    }
}

impl<K> Carries for RecordSent<K> {
    fn rows(&self) -> bool {
        false
    }

    fn ids(&self) -> usize {
        0
    }
}

impl Carries for AggregateDiff {
    fn rows(&self) -> bool {
        false
    }

    fn ids(&self) -> usize {
        0
    }
}

/// A sink that takes everything, after a pause, and notes the instant it took each item.
///
/// The pause comes before the instant is read, as a consumer that is slow to take an item shows
/// the item late.
struct Recording {
    log: Log,
    pause: Duration,
}

impl<T: Carries + Send> Sink<T> for Recording {
    fn offer(&mut self, item: T) -> Result<(), T> {
        if !self.pause.is_zero() {
            thread::sleep(self.pause);
        }
        let offer = Offer {
            at: Instant::now(),
            rows: item.rows(),
            ids: item.ids(),
        };
        self.log
            .offers
            .lock()
            .expect("the log is not poisoned")
            .push(offer);
        Ok(())
    }

    fn ended(&mut self, fault: ViewFault) {
        *self.log.fault.lock().expect("the log is not poisoned") = Some(fault);
    }
}

/// How a bed's store is opened.
#[derive(Debug, Clone, Copy)]
struct Setup {
    /// The most changed rows a list places one by one, or the store's own bound.
    place_most: Option<usize>,
    /// How long each sink waits before it takes an item.
    pause: Duration,
    /// Whether a scenario that commits makes one commit, untimed, before its instant. The first
    /// write after a store is opened makes the log and flushes twice, which is the time of
    /// opening the log and not of the change.
    primed: bool,
}

impl Setup {
    const USUAL: Self = Self {
        place_most: None,
        pause: NO_PAUSE,
        primed: true,
    };
}

/// An open store of one account, its views, and the mailbox the lists are of.
struct Bed {
    store: Store,
    views: Views,
    writer: Writer,
    reader: Reader,
    account: Id<Account>,
    /// The mailbox with the most messages, which the lists are of.
    mailbox: Id<Mailbox>,
    /// The identifiers of the plain list and of the sparse one, read when first wanted.
    plain: Option<Arc<[Id<Message>]>>,
    sparse: Option<Arc<[Id<Message>]>>,
    log: Log,
    pause: Duration,
    next_view: u64,
}

impl Bed {
    /// Opens the store in `directory`.
    fn open(directory: &Path, setup: Setup) -> Self {
        let options = TestOptions {
            place_most: setup.place_most,
            ..TestOptions::default()
        };
        let (store, _opened) =
            Store::open_observed(directory, options).expect("the store in the directory opens");
        let views = store.views().expect("the views start");
        let writer = store.writer();
        let mut reader = store
            .reader()
            .expect("a reader opens")
            .expect("no other reader is open");
        let (account, mailbox) = {
            let account = reader
                .snapshot()
                .expect("a snapshot begins")
                .ids::<Account>(None, 1)
                .expect("the accounts can be read")
                .first()
                .copied()
                .expect("the store has an account");
            let frame = reader.begin().expect("a snapshot begins");
            (account, largest_mailbox(&frame, account).0)
        };
        Self {
            store,
            views,
            writer,
            reader,
            account,
            mailbox,
            plain: None,
            sparse: None,
            log: Log::default(),
            pause: setup.pause,
            next_view: 0,
        }
    }

    /// Closes the store, once nothing of it is open.
    fn finish(self) {
        self.log.assert_no_fault();
        drop(self.reader);
        self.store.close().expect("the store closes");
    }

    /// An identifier no view has had in this bed.
    fn new_view(&mut self) -> Id<ViewDefinition> {
        self.next_view = self.next_view.saturating_add(1);
        Id::from_raw(self.next_view).expect("view numbers start at one")
    }

    /// A sink that records into this bed's log.
    fn sink(&self) -> Recording {
        Recording {
            log: self.log.clone(),
            pause: self.pause,
        }
    }

    /// The number of the last commit.
    fn seq(&mut self) -> Seq {
        self.reader.snapshot().expect("a snapshot begins").seq()
    }

    /// The list `shape` names, of this bed's mailbox.
    fn list(&self, shape: Shape) -> ListView<Message> {
        let keyword = |which: Which| keyword_of(which);
        let condition = match shape.test {
            Test::Plain => None,
            Test::Has(which) => Some(KeywordCondition::Has(keyword(which))),
            Test::Lacks(which) => Some(KeywordCondition::Lacks(keyword(which))),
        };
        ListView::new(
            MessageFilter::new(self.mailbox, condition),
            MessageSort::new(MessageSortKey::ReceivedAt, shape.direction),
        )
    }

    /// Opens the list `shape` names.
    fn open_list(&mut self, shape: Shape) -> Id<ViewDefinition> {
        let id = self.new_view();
        let view = self.list(shape);
        let sink = Box::new(self.sink());
        self.views
            .open_messages(id, view, sink)
            .expect("the list opens");
        id
    }

    /// Waits until every view has caught up with the last commit, and everything made has been
    /// taken.
    fn settle(&mut self) {
        let seq = self.seq();
        self.views.settle(seq).expect("the views settle");
    }

    /// The identifiers of the plain list or of the sparse one, oldest first.
    fn listed(&mut self, listing: Listing) -> Arc<[Id<Message>]> {
        let shape = listing.shape();
        let held = match listing {
            Listing::Plain => self.plain.clone(),
            Listing::Sparse => self.sparse.clone(),
        };
        if let Some(ids) = held {
            return ids;
        }
        let view = self.list(shape);
        let ids = {
            let frame = self.reader.begin().expect("a snapshot begins");
            let size = frame
                .count(&AggregateDefinition::MessageCount(view.filter().clone()))
                .expect("the count is read")
                .get();
            let most = usize::try_from(size).expect("a count fits usize");
            Arc::<[Id<Message>]>::from(
                frame
                    .messages(&view, most.saturating_add(1))
                    .expect("the list is read"),
            )
        };
        match listing {
            Listing::Plain => self.plain = Some(Arc::clone(&ids)),
            Listing::Sparse => self.sparse = Some(Arc::clone(&ids)),
        }
        ids
    }

    /// The messages `ids` name, as stored now.
    fn messages(&mut self, ids: &[Id<Message>]) -> Vec<Message> {
        let frame = self.reader.begin().expect("a snapshot begins");
        ids.iter()
            .map(|id| {
                frame
                    .get(*id)
                    .expect("the message is read")
                    .expect("the message exists")
            })
            .collect()
    }

    /// The message of the plain list nearest its middle that does not carry [`RARE`].
    fn lacking_rare(&mut self) -> Message {
        let ids = self.listed(Listing::Plain);
        let (before, after) = ids.split_at(ids.len().div_euclid(2));
        let rare = keyword_of(Which::Rare);
        for id in after.iter().chain(before.iter().rev()) {
            let message = self.messages(&[*id]).remove(0);
            if !message.keywords().contains(&rare) {
                return message;
            }
        }
        unreachable!("the fixture holds messages without the rare keyword")
    }

    /// The message of the sparse list nearest its middle, which carries [`RARE`].
    fn having_rare(&mut self) -> Message {
        let ids = self.listed(Listing::Sparse);
        let id = ids
            .get(ids.len().div_euclid(2))
            .copied()
            .expect("the fixture holds messages with the rare keyword");
        self.messages(&[id]).remove(0)
    }

    /// New identifiers for as many messages, named by `prefix` and their number.
    fn new_messages(&self, prefix: &str, count: usize) -> Vec<Id<Message>> {
        let references: Vec<ServerRef<Message>> = (0..count)
            .map(|number| {
                ServerRef::from_bytes(format!("{prefix}-{number}").as_bytes())
                    .expect("a short text is a server reference")
            })
            .collect();
        references
            .chunks(ASSIGN_MOST)
            .flat_map(|page| {
                self.writer
                    .assign(
                        self.account,
                        &AssignList::new(page.to_vec()).expect("a page is within the bound"),
                    )
                    .expect("identifiers are assigned")
            })
            .collect()
    }

    /// Commits `operations` and returns the commit's number, with nothing timed.
    fn commit(&self, operations: Vec<Operation>) -> Seq {
        self.send(batch_of(operations))
    }

    /// Commits `batch` and returns the commit's number.
    fn send(&self, batch: Batch) -> Seq {
        self.writer.commit(batch).expect("the batch commits").seq
    }

    /// Makes the commits that get the log made, so that a change timed after them is not charged
    /// for it: a keyword of the first message of the plain list flipped and flipped back.
    fn prime(&mut self) {
        let first = self
            .listed(Listing::Plain)
            .first()
            .copied()
            .expect("the list is not empty");
        let message = self.messages(&[first]).remove(0);
        let _: Seq = self.commit(puts([changed_with_rare(&message)]));
        let _: Seq = self.commit(puts([message]));
        self.settle();
    }

    /// Flips `keyword` on the messages `ids` name, a page in one commit, and returns the last
    /// commit's number. Only a page of messages is held at a time.
    fn flip_pages(&mut self, ids: &[Id<Message>], keyword: &Keyword) -> Option<Seq> {
        let mut last = None;
        for page in ids.chunks(PUT_PAGE) {
            let flipped_page: Vec<Message> = self
                .messages(page)
                .iter()
                .map(|message| flipped(message, keyword))
                .collect();
            last = Some(self.commit(puts(flipped_page)));
        }
        last
    }

    /// Commits `operations` in pages and returns the last commit's number.
    fn commit_in_pages(&self, operations: Vec<Operation>) -> Option<Seq> {
        let mut last = None;
        let mut rest = operations;
        while !rest.is_empty() {
            let page: Vec<Operation> = rest.drain(..PUT_PAGE.min(rest.len())).collect();
            last = Some(self.commit(page));
        }
        last
    }

    /// Times `act`, which commits or opens, from just before it is called.
    ///
    /// `act` gives the number of the commit it made, if it made one. Afterwards the views are
    /// settled on that commit, or on the last one when `act` made none, so that every item the
    /// change owes has been taken. With `only_rows` the last item is the last rows that were asked
    /// for.
    fn timed(&mut self, only_rows: bool, act: impl FnOnce(&Self) -> Option<Seq>) -> Timed {
        let before = self.seq();
        let mark = self.log.mark();
        let started = Instant::now();
        let made = act(&*self);
        let returned = Instant::now();
        self.views
            .settle(made.unwrap_or(before))
            .expect("the views settle");
        let settled = Instant::now();
        let (last, offers, listed) = self.log.since(mark, only_rows);
        self.log.assert_no_fault();
        Timed {
            to_return: returned.saturating_duration_since(started),
            to_last: last.unwrap_or(settled).saturating_duration_since(started),
            offers,
            listed,
        }
    }
}

/// The keyword `which` names.
fn keyword_of(which: Which) -> Keyword {
    let name = match which {
        Which::Common => COMMON,
        Which::Rare => RARE,
    };
    Keyword::typed(name).expect("the corpus's keywords are keywords")
}

/// The mailbox of the account that holds the most messages, with its number of messages.
///
/// # Panics
///
/// When the mailboxes or their counts cannot be read, or the account has no mailbox.
#[must_use]
pub fn largest_mailbox(frame: &Framed<'_>, account: Id<Account>) -> (Id<Mailbox>, Count) {
    let view = ListView::new(
        MailboxFilter::new(account),
        MailboxSort::ServerOrderThenName,
    );
    let mut found: Option<(Id<Mailbox>, Count)> = None;
    for mailbox in frame
        .mailboxes(&view, EAGER_ROWS_MOST)
        .expect("the mailboxes can be read")
    {
        let counted = frame
            .count(&AggregateDefinition::MessageCount(MessageFilter::new(
                mailbox, None,
            )))
            .expect("the count can be read");
        if found.is_none_or(|(_, most)| counted.get() > most.get()) {
            found = Some((mailbox, counted));
        }
    }
    found.expect("the store has a mailbox")
}

/// `message` with `keyword` given when it lacked it and taken away when it had it.
fn flipped(message: &Message, keyword: &Keyword) -> Message {
    changed(message, |parts| {
        if !parts.keywords.remove(keyword) {
            let _: bool = parts.keywords.insert(keyword.clone());
        }
    })
}

/// The operations that put `messages`.
fn puts(messages: impl IntoIterator<Item = Message>) -> Vec<Operation> {
    messages
        .into_iter()
        .map(|message| Operation::PutMessage(Box::new(message)))
        .collect()
}

/// `operations` as a batch of no pending assignments.
fn batch_of(operations: Vec<Operation>) -> Batch {
    Batch::new(operations, Vec::new()).expect("the operations are a batch")
}

/// The operations that destroy `ids`.
fn destroys(ids: &[Id<Message>]) -> Vec<Operation> {
    ids.iter()
        .map(|id| Operation::DestroyMessage(*id))
        .collect()
}

/// `count` identifiers of `ids`, evenly spaced, or all of them when there are fewer.
fn spread(ids: &[Id<Message>], count: usize) -> Vec<Id<Message>> {
    let step = ids.len().div_euclid(count.max(1)).max(1);
    ids.iter().step_by(step).take(count).copied().collect()
}

/// Opens the lists `shapes` name, settles, and then times the commit of `do_` while they are
/// open, and afterwards commits `undo`. With no list the same writes are made and nothing is owed.
fn absorb(
    directory: &Path,
    setup: Setup,
    shapes: &[Shape],
    prepare: impl FnOnce(&mut Bed) -> (Vec<Operation>, Vec<Operation>),
) -> Timed {
    let mut bed = Bed::open(directory, setup);
    if setup.primed {
        bed.prime();
    }
    let (do_, undo) = prepare(&mut bed);
    let opened: Vec<Id<ViewDefinition>> =
        shapes.iter().map(|shape| bed.open_list(*shape)).collect();
    bed.settle();
    let batch = batch_of(do_);
    let timed = bed.timed(false, |now| Some(now.send(batch)));
    assert!(
        shapes.is_empty() || timed.offers > 0,
        "the change owed a view something"
    );
    if !undo.is_empty() {
        let _: Seq = bed.commit(undo);
    }
    bed.settle();
    for id in opened {
        bed.views.close(id);
    }
    bed.finish();
    timed
}

/// Times opening the list `shape` names, to the arrival of the whole first state.
///
/// The messages found in it, and so its share of the mailbox, are the result's `listed`.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn open(directory: &Path, shape: Shape, warmth: Warmth) -> Timed {
    open_paced(directory, shape, warmth, NO_PAUSE)
}

/// As [`open`], with every sink pausing `pause` before it takes an item.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn open_paced(directory: &Path, shape: Shape, warmth: Warmth, pause: Duration) -> Timed {
    let mut bed = Bed::open(
        directory,
        Setup {
            pause,
            ..Setup::USUAL
        },
    );
    if warmth == Warmth::Warm {
        let id = bed.open_list(shape);
        bed.settle();
        bed.views.close(id);
        // A closed view's sink may still be offered the item then on its way, so the warm-up's
        // items are left behind by the mark `timed` takes.
        bed.settle();
    }
    let id = bed.new_view();
    let view = bed.list(shape);
    let sink = Box::new(bed.sink());
    let timed = bed.timed(false, |now| {
        now.views
            .open_messages(id, view, sink)
            .expect("the list opens");
        None
    });
    assert!(timed.offers > 0, "the opening sent a first state");
    bed.views.close(id);
    bed.finish();
    timed
}

/// Times a keyword given to one message that lacked it: in the plain list a row changes, in the
/// sparse one a row enters. The message is put back as it was.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn absorb_flag(directory: &Path, listing: Listing) -> Timed {
    absorb_flag_paced(directory, listing, NO_PAUSE)
}

/// As [`absorb_flag`], with every sink pausing `pause` before it takes an item.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn absorb_flag_paced(directory: &Path, listing: Listing, pause: Duration) -> Timed {
    absorb(
        directory,
        Setup {
            pause,
            ..Setup::USUAL
        },
        &[listing.shape()],
        flag_one,
    )
}

/// Times what [`absorb_flag`] times on a store just opened, with no commit made before: the first
/// write after opening makes the log and flushes twice, which the other scenarios leave out.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn absorb_flag_first_write(directory: &Path) -> Timed {
    absorb(
        directory,
        Setup {
            primed: false,
            ..Setup::USUAL
        },
        &[Listing::Plain.shape()],
        flag_one,
    )
}

/// The change of [`absorb_flag`] and what puts it back.
fn flag_one(bed: &mut Bed) -> (Vec<Operation>, Vec<Operation>) {
    let message = bed.lacking_rare();
    let flag = changed_with_rare(&message);
    (puts([flag]), puts([message]))
}

/// `message` with [`RARE`] flipped.
fn changed_with_rare(message: &Message) -> Message {
    flipped(message, &keyword_of(Which::Rare))
}

/// Times [`RARE`] given to one message that lacked it and taken from one that had it, in one
/// commit: in the plain list two rows change, in the sparse one a row enters and one leaves.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn absorb_flag_filtered(directory: &Path, listing: Listing) -> Timed {
    absorb(
        directory,
        Setup::USUAL,
        &[listing.shape()],
        |bed: &mut Bed| {
            let entering = bed.lacking_rare();
            let leaving = bed.having_rare();
            (
                puts([changed_with_rare(&entering), changed_with_rare(&leaving)]),
                puts([entering, leaving]),
            )
        },
    )
}

/// Times one message arriving, carrying [`RARE`], received as the message nearest the middle of
/// the list was. It is destroyed again.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn absorb_arrival(directory: &Path, listing: Listing) -> Timed {
    absorb(
        directory,
        Setup::USUAL,
        &[listing.shape()],
        |bed: &mut Bed| {
            let template = bed.lacking_rare();
            let id = bed
                .new_messages("absorb-arrival", 1)
                .first()
                .copied()
                .expect("one reference, one identifier");
            let arrival = changed(&template, |parts| {
                parts.id = id;
                let _: bool = parts.keywords.insert(keyword_of(Which::Rare));
            });
            (puts([arrival]), destroys(&[id]))
        },
    )
}

/// Times one message that carries [`RARE`] destroyed.
///
/// A destroyed message cannot be put back, so the scenario makes the message first, received as
/// the message nearest the middle of the list was, with the lists not yet open.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn absorb_destroy(directory: &Path, listing: Listing) -> Timed {
    absorb(
        directory,
        Setup::USUAL,
        &[listing.shape()],
        |bed: &mut Bed| {
            let template = bed.lacking_rare();
            let id = bed
                .new_messages("absorb-destroy", 1)
                .first()
                .copied()
                .expect("one reference, one identifier");
            let made = changed(&template, |parts| {
                parts.id = id;
                let _: bool = parts.keywords.insert(keyword_of(Which::Rare));
            });
            let _: Seq = bed.commit(puts([made]));
            (destroys(&[id]), Vec::new())
        },
    )
}

/// Times [`absorb_flag`] with four lists of the mailbox open: the plain list and the sparse one,
/// each in both directions.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn absorb_with_lists(directory: &Path, lists: usize) -> Timed {
    let shapes: Vec<Shape> = [Direction::Ascending, Direction::Descending]
        .into_iter()
        .flat_map(|direction| {
            [Test::Plain, Test::Has(Which::Rare)]
                .into_iter()
                .map(move |test| Shape { test, direction })
        })
        .cycle()
        .take(lists)
        .collect();
    absorb(directory, Setup::USUAL, &shapes, flag_one)
}

/// Times `changed` messages of the open list, spread over it, each with [`RARE`] flipped, in one
/// commit, while a list places at most `place_most` of them one by one. The messages are put
/// back as they were.
///
/// On the plain list every one of them is a row that changes; on the sparse list most enter it.
///
/// # Panics
///
/// When `changed` is more than a batch holds.
#[must_use]
pub fn place_batch(
    directory: &Path,
    listing: Listing,
    changed_count: usize,
    place_most: usize,
) -> Timed {
    assert!(
        changed_count <= BATCH_OPERATIONS_MOST,
        "the changes are one batch"
    );
    absorb(
        directory,
        Setup {
            place_most: Some(place_most),
            ..Setup::USUAL
        },
        &[listing.shape()],
        |bed: &mut Bed| {
            let ids = spread(&bed.listed(Listing::Plain), changed_count);
            let before = bed.messages(&ids);
            let after: Vec<Message> = before.iter().map(changed_with_rare).collect();
            (puts(after), puts(before))
        },
    )
}

/// The arrival of `count` new messages in the mailbox, spread through the plain list, and what
/// destroys them again.
fn arrivals(count: usize) -> impl FnOnce(&mut Bed) -> (Vec<Operation>, Vec<Operation>) {
    move |bed: &mut Bed| {
        let templates = spread(&bed.listed(Listing::Plain), count);
        let ids = bed.new_messages("overflow-batch", templates.len());
        let made: Vec<Message> = bed
            .messages(&templates)
            .iter()
            .zip(&ids)
            .map(|(template, id)| changed(template, |parts| parts.id = *id))
            .collect();
        (puts(made), destroys(&ids))
    }
}

/// Times a batch of `count` new messages that arrive in the mailbox, spread through the plain
/// list. The list's changes are more than it places one by one. The messages are destroyed again.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn overflow_batch(directory: &Path, count: usize) -> Timed {
    absorb(directory, Setup::USUAL, &[Shape::PLAIN], arrivals(count))
}

/// The writes of [`overflow_batch`] with no list open, which owe nothing, so that the peak
/// resident size of the scenario can be told from that of the writes.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn overflow_batch_alone(directory: &Path, count: usize) -> Timed {
    absorb(directory, Setup::USUAL, &[], arrivals(count))
}

/// Times a plain list that fell behind: the views thread is held while `count` messages, spread
/// over the list, each have a keyword flipped, and then let go. The messages are put back.
///
/// The time is from just before the thread is let go, so `to_return` is the time that takes.
/// With a list of fewer than `count` messages every message changes. The messages are read, flipped
/// and committed a page at a time, so that the scenario's own memory is a page.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn overflow_behind(directory: &Path, count: usize) -> Timed {
    behind(directory, count, true)
}

/// The writes of [`overflow_behind`] with no list open, which owe nothing.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn overflow_behind_alone(directory: &Path, count: usize) -> Timed {
    behind(directory, count, false)
}

/// [`overflow_behind`], with the list open or not.
fn behind(directory: &Path, count: usize, open: bool) -> Timed {
    let mut bed = Bed::open(directory, Setup::USUAL);
    let ids = spread(&bed.listed(Listing::Plain), count);
    bed.prime();
    let flag = keyword_of(Which::Common);
    let id = open.then(|| bed.open_list(Shape::PLAIN));
    bed.settle();
    let held = bed.views.stall();
    let last = bed.flip_pages(&ids, &flag);
    let timed = bed.timed(false, |_| {
        drop(held);
        last
    });
    assert!(
        !open || timed.offers > 0,
        "the list was told what it had missed"
    );
    let _: Option<Seq> = bed.flip_pages(&ids, &flag);
    bed.settle();
    if let Some(view) = id {
        bed.views.close(view);
    }
    bed.finish();
    timed
}

/// The move of `count` neighbours in the plain list, from its middle, to the end of it, one
/// second apart, and what puts them back.
fn moved_block(count: usize) -> impl FnOnce(&mut Bed) -> (Vec<Operation>, Vec<Operation>) {
    move |bed: &mut Bed| {
        let ids = bed.listed(Listing::Plain);
        let from = ids.len().div_euclid(2);
        let block: Vec<Id<Message>> = ids.iter().skip(from).take(count).copied().collect();
        let newest = {
            let last = ids.last().copied().expect("the list is not empty");
            bed.messages(&[last]).remove(0).received_at().timestamp()
        };
        let before = bed.messages(&block);
        let after: Vec<Message> = before
            .iter()
            .zip(1_i64..)
            .map(|(message, offset)| {
                let at = Timestamp::new(
                    newest.as_second().saturating_add(offset),
                    newest.subsec_nanosecond(),
                )
                .expect("a second after a received time is a time");
                changed(message, |parts| parts.received_at = ReceivedAt::new(at))
            })
            .collect();
        (puts(after), puts(before))
    }
}

/// Times `count` neighbours in the plain list, from its middle, whose received time moves them
/// together to the end of it, one second apart. They are put back.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn overflow_block(directory: &Path, count: usize) -> Timed {
    absorb(directory, Setup::USUAL, &[Shape::PLAIN], moved_block(count))
}

/// The writes of [`overflow_block`] with no list open, which owe nothing.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn overflow_block_alone(directory: &Path, count: usize) -> Timed {
    absorb(directory, Setup::USUAL, &[], moved_block(count))
}

/// Times a batch of `count` messages that arrives in another mailbox while the largest mailbox's
/// list is open.
///
/// The list is owed nothing, which is asserted, as is that no list was run again, and `to_last`
/// is to the return of [`Views::settle`]. The messages are destroyed again.
///
/// # Panics
///
/// When the list is sent anything, or listed again.
#[must_use]
pub fn elsewhere_batch(directory: &Path, count: usize) -> Timed {
    let mut bed = Bed::open(directory, Setup::USUAL);
    bed.prime();
    let other = {
        let frame = bed.reader.begin().expect("a snapshot begins");
        let view = ListView::new(
            MailboxFilter::new(bed.account),
            MailboxSort::ServerOrderThenName,
        );
        frame
            .mailboxes(&view, EAGER_ROWS_MOST)
            .expect("the mailboxes can be read")
            .into_iter()
            .find(|mailbox| *mailbox != bed.mailbox)
            .expect("the account has a second mailbox")
    };
    let templates = spread(&bed.listed(Listing::Plain), count);
    let ids = bed.new_messages("elsewhere-batch", templates.len());
    let arrivals: Vec<Message> = bed
        .messages(&templates)
        .iter()
        .zip(&ids)
        .map(|(template, id)| {
            changed(template, |parts| {
                parts.id = *id;
                parts.mailboxes = NEBTreeSet::new(other);
            })
        })
        .collect();
    let view = bed.open_list(Shape::PLAIN);
    bed.settle();
    let before = bed.views.statements();
    let batch = batch_of(puts(arrivals));
    let timed = bed.timed(false, |now| Some(now.send(batch)));
    let after = bed.views.statements();
    assert_eq!(timed.offers, 0, "the list is sent nothing");
    assert_eq!(
        listings(&before, &after),
        0,
        "the list is not run again for messages that are not its own"
    );
    let _: Seq = bed.commit(destroys(&ids));
    bed.settle();
    bed.views.close(view);
    bed.finish();
    timed
}

/// How many more times a message list was listed in `after` than in `before`.
fn listings(
    before: &std::collections::BTreeMap<&'static str, u64>,
    after: &std::collections::BTreeMap<&'static str, u64>,
) -> u64 {
    [
        "ListMessagesAscending",
        "ListMessagesDescending",
        "ListMessagesHavingAscending",
        "ListMessagesHavingDescending",
        "ListMessagesLackingAscending",
        "ListMessagesLackingDescending",
    ]
    .into_iter()
    .map(|statement| {
        let of = |counts: &std::collections::BTreeMap<&'static str, u64>| {
            counts.get(statement).copied().unwrap_or(0)
        };
        of(after).saturating_sub(of(before))
    })
    .sum()
}

/// Times `commits` commits of one small change, with a list open and the views thread kept busy
/// by requests for rows without pause, and the same commits with no view open.
///
/// The commits with no view run before and after the others, so that neither way has a fresh
/// file or a grown log to itself. The message is put back as it was.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn writer_beside_snapshots(directory: &Path, commits: usize) -> Beside {
    let mut bed = Bed::open(directory, Setup::USUAL);
    bed.prime();
    let ids = bed.listed(Listing::Plain);
    let middle = ids
        .get(ids.len().div_euclid(2))
        .copied()
        .expect("the list is not empty");
    let original = bed.messages(&[middle]).remove(0);
    let flag = keyword_of(Which::Common);
    let versions = [flipped(&original, &flag), original.clone()];
    let run = |from: &Bed| -> Vec<Duration> {
        (0..commits)
            .map(|turn| {
                let version = versions
                    .get(turn.rem_euclid(2))
                    .expect("two versions")
                    .clone();
                let batch = Batch::new(puts([version]), Vec::new()).expect("one put is a batch");
                let started = Instant::now();
                let committed = from.writer.commit(batch);
                let took = started.elapsed();
                drop(committed.expect("the batch commits"));
                took
            })
            .collect()
    };
    let mut alone = run(&bed);
    let asked: Vec<Id<Message>> = ids
        .iter()
        .skip(ids.len().div_euclid(3))
        .take(64)
        .copied()
        .collect();
    let id = bed.open_list(Shape::PLAIN);
    bed.settle();
    let stop = AtomicBool::new(false);
    let together = thread::scope(|scope| {
        let busy = scope.spawn(|| {
            while !stop.load(Ordering::Acquire) {
                let request = IdList::new(asked.clone()).expect("sixty-four ids are a request");
                if bed.views.rows(id, request).is_err() {
                    thread::yield_now();
                }
            }
        });
        let times = run(&bed);
        stop.store(true, Ordering::Release);
        busy.join().expect("the requesting thread ends");
        times
    });
    bed.views.close(id);
    bed.settle();
    alone.extend(run(&bed));
    let _: Seq = bed.commit(puts([original]));
    bed.finish();
    Beside {
        with_views: Spread::of(together),
        alone: Spread::of(alone),
    }
}

/// Times a request for `rows` rows of an open list, put just after a second list of the mailbox
/// begins to open: the time to the arrival of the rows.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn rows_while_opening(directory: &Path, rows: usize) -> Timed {
    let mut bed = Bed::open(directory, Setup::USUAL);
    let ids = bed.listed(Listing::Plain);
    let asked: Vec<Id<Message>> = ids
        .iter()
        .skip(ids.len().div_euclid(2))
        .take(rows)
        .copied()
        .collect();
    let first = bed.open_list(Shape::PLAIN);
    bed.settle();
    let second = bed.open_list(Shape {
        test: Test::Plain,
        direction: Direction::Descending,
    });
    let timed = bed.timed(true, |now| {
        now.views
            .rows(first, IdList::new(asked).expect("the rows are a request"))
            .expect("the queue has room");
        None
    });
    assert!(timed.offers > 0, "the rows were sent");
    bed.views.close(first);
    bed.views.close(second);
    bed.settle();
    bed.finish();
    timed
}

/// The counts of the mailbox's messages that have [`COMMON`] and that lack it: a flip of that
/// keyword on one message changes both.
fn count_definitions(mailbox: Id<Mailbox>) -> [AggregateDefinition; 2] {
    let filter = |test: KeywordCondition| {
        AggregateDefinition::MessageCount(MessageFilter::new(mailbox, Some(test)))
    };
    [
        filter(KeywordCondition::Has(keyword_of(Which::Common))),
        filter(KeywordCondition::Lacks(keyword_of(Which::Common))),
    ]
}

/// The count of all the mailbox's messages.
const fn all_messages(mailbox: Id<Mailbox>) -> AggregateDefinition {
    AggregateDefinition::MessageCount(MessageFilter::new(mailbox, None))
}

/// Times opening one count of the mailbox's messages, to the arrival of its number.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn count_open(directory: &Path) -> Timed {
    let mut bed = Bed::open(directory, Setup::USUAL);
    let id = bed.new_view();
    let definition = all_messages(bed.mailbox);
    let sink = Box::new(bed.sink());
    let timed = bed.timed(false, |now| {
        now.views
            .open_count(id, definition, sink)
            .expect("the count opens");
        None
    });
    assert!(timed.offers > 0, "the count was sent");
    bed.views.close(id);
    bed.finish();
    timed
}

/// Times [`COMMON`] flipped on one message while `counts` counts of the mailbox are open.
///
/// Half the counts are of the messages that have the keyword and half of those that lack it, so
/// that every count changes. The time is to the arrival of the last number, and the message is put
/// back.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn counts_absorb(directory: &Path, counts: usize) -> Timed {
    let mut bed = Bed::open(directory, Setup::USUAL);
    bed.prime();
    let message = bed.lacking_rare();
    let seen = flipped(&message, &keyword_of(Which::Common));
    let opened: Vec<Id<ViewDefinition>> = count_definitions(bed.mailbox)
        .into_iter()
        .cycle()
        .take(counts)
        .map(|definition| {
            let id = bed.new_view();
            let sink = Box::new(bed.sink());
            bed.views
                .open_count(id, definition, sink)
                .expect("the count opens");
            id
        })
        .collect();
    bed.settle();
    let batch = batch_of(puts([seen]));
    let timed = bed.timed(false, |now| Some(now.send(batch)));
    assert_eq!(timed.offers, counts, "every count changed");
    let _: Seq = bed.commit(puts([message]));
    bed.settle();
    for id in opened {
        bed.views.close(id);
    }
    bed.finish();
    timed
}

/// Times opening the record of a message, or of a mailbox, to the arrival of its first state.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn record_open(directory: &Path, record: Record) -> Timed {
    let mut bed = Bed::open(directory, Setup::USUAL);
    let message = bed.having_rare().id();
    let mailbox = bed.mailbox;
    let id = bed.new_view();
    let (messages, mailboxes) = (Box::new(bed.sink()), Box::new(bed.sink()));
    let timed = bed.timed(false, |now| {
        match record {
            Record::Message => now.views.open_message(id, message, messages),
            Record::Mailbox => now.views.open_mailbox(id, mailbox, mailboxes),
        }
        .expect("the record opens");
        None
    });
    assert!(timed.offers > 0, "the record was sent");
    bed.views.close(id);
    bed.finish();
    timed
}

/// Times one change to the record of a message, a keyword flipped, or of a mailbox, a rename,
/// to the arrival of the diff. It is put back as it was.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn record_absorb(directory: &Path, record: Record) -> Timed {
    let mut bed = Bed::open(directory, Setup::USUAL);
    bed.prime();
    let id = bed.new_view();
    let (do_, undo) = match record {
        Record::Message => {
            let message = bed.having_rare();
            let sink = Box::new(bed.sink());
            bed.views
                .open_message(id, message.id(), sink)
                .expect("the record opens");
            (
                puts([flipped(&message, &keyword_of(Which::Common))]),
                puts([message]),
            )
        }
        Record::Mailbox => {
            let original = {
                let frame = bed.reader.begin().expect("a snapshot begins");
                frame
                    .get::<Mailbox>(bed.mailbox)
                    .expect("the mailbox is read")
                    .expect("the mailbox exists")
            };
            let sink = Box::new(bed.sink());
            bed.views
                .open_mailbox(id, bed.mailbox, sink)
                .expect("the record opens");
            (
                vec![Operation::PutMailbox(renamed(&original, "Renamed"))],
                vec![Operation::PutMailbox(original)],
            )
        }
    };
    bed.settle();
    let batch = batch_of(do_);
    let timed = bed.timed(false, |now| Some(now.send(batch)));
    assert!(timed.offers > 0, "the record changed");
    let _: Seq = bed.commit(undo);
    bed.settle();
    bed.views.close(id);
    bed.finish();
    timed
}

/// `mailbox` under another name.
fn renamed(mailbox: &Mailbox, name: &str) -> Mailbox {
    Mailbox::new(MailboxParts {
        id: mailbox.id(),
        account: mailbox.account(),
        parent: mailbox.parent(),
        name: MailboxName::typed(name).expect("the name is a mailbox name"),
        role: mailbox.role().cloned(),
        sort_order: mailbox.sort_order(),
        rights: mailbox.rights(),
        subscription: mailbox.subscription(),
    })
    .expect("a mailbox with another name is a mailbox")
}

/// The store of `count` mailboxes under `directory`, made when it is not there yet.
fn mailboxes_store(directory: &Path, count: usize) -> PathBuf {
    let own = directory.join(MAILBOXES_DIRECTORY);
    if own.join("zganda.sqlite3").exists() {
        return own;
    }
    fs::create_dir_all(&own).expect("the directory is made");
    write_empty_store(&own);
    let (store, _opened) = Store::open_observed(
        &own,
        TestOptions {
            skip_flush: true,
            ..TestOptions::default()
        },
    )
    .expect("the store opens");
    let writer = store.writer();
    let account = writer.assign_account().expect("an account is assigned");
    let put = Operation::PutAccount(
        Account::new(AccountParts {
            id: account,
            name: AccountName::typed("Mailboxes").expect("a name"),
            services: Services::only(Service::MailStore),
        })
        .expect("an account with a service is an account"),
    );
    let _: Seq = writer
        .commit(Batch::new(vec![put], Vec::new()).expect("one put is a batch"))
        .expect("the account commits")
        .seq;
    let references: Vec<ServerRef<Mailbox>> = (0..count)
        .map(|number| {
            ServerRef::from_bytes(format!("mailbox-{number}").as_bytes())
                .expect("a short text is a server reference")
        })
        .collect();
    let mut order = 0_u64;
    for page in references.chunks(ASSIGN_MOST.min(PUT_PAGE)) {
        let ids = writer
            .assign(
                account,
                &AssignList::new(page.to_vec()).expect("a page is within the bound"),
            )
            .expect("identifiers are assigned");
        let operations = ids
            .into_iter()
            .map(|id| {
                order = order.saturating_add(1);
                Operation::PutMailbox(
                    Mailbox::new(MailboxParts {
                        id,
                        account,
                        parent: None,
                        name: MailboxName::typed(&format!("Mailbox {order}"))
                            .expect("a mailbox name"),
                        role: None,
                        sort_order: SortOrder::new(order),
                        rights: MailboxRights::all(),
                        subscription: Subscription::Subscribed,
                    })
                    .expect("a mailbox at the top is a mailbox"),
                )
            })
            .collect();
        let _: Seq = writer
            .commit(Batch::new(operations, Vec::new()).expect("a page is a batch"))
            .expect("the page commits")
            .seq;
    }
    store.close().expect("the store closes");
    own
}

/// Opens the mailbox list of `count` mailboxes on a database of its own and times it to the
/// arrival of the whole first state, rows included.
///
/// The database is built under `directory` when it is not there, and kept.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn mailboxes_open(directory: &Path, count: usize) -> Timed {
    let own = mailboxes_store(directory, count);
    let mut bed = Bed::open(&own, Setup::USUAL);
    let id = bed.new_view();
    let view = mailbox_list(bed.account);
    let sink = Box::new(bed.sink());
    let timed = bed.timed(false, |now| {
        now.views
            .open_mailboxes(id, view, sink)
            .expect("the list opens");
        None
    });
    assert_eq!(timed.listed, count, "every mailbox is listed");
    bed.views.close(id);
    bed.finish();
    timed
}

/// Times one mailbox renamed while the list of `count` mailboxes is open, on a database of its
/// own as [`mailboxes_open`]'s. The mailbox is put back as it was.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn mailboxes_rename(directory: &Path, count: usize) -> Timed {
    let own = mailboxes_store(directory, count);
    let mut bed = Bed::open(&own, Setup::USUAL);
    let id = bed.new_view();
    let view = mailbox_list(bed.account);
    let sink = Box::new(bed.sink());
    bed.views
        .open_mailboxes(id, view.clone(), sink)
        .expect("the list opens");
    bed.settle();
    let original = {
        let frame = bed.reader.begin().expect("a snapshot begins");
        let ids = frame
            .mailboxes(&view, EAGER_ROWS_MOST)
            .expect("the mailboxes can be read");
        let middle = ids
            .get(ids.len().div_euclid(2))
            .copied()
            .expect("the list is not empty");
        frame
            .get::<Mailbox>(middle)
            .expect("the mailbox is read")
            .expect("the mailbox exists")
    };
    // The first write after opening makes the log, so one rename and its reverse come before.
    let _: Seq = bed.commit(vec![Operation::PutMailbox(renamed(&original, "Primed"))]);
    let _: Seq = bed.commit(vec![Operation::PutMailbox(original.clone())]);
    bed.settle();
    let batch = batch_of(vec![Operation::PutMailbox(renamed(&original, "Renamed"))]);
    let timed = bed.timed(false, |now| Some(now.send(batch)));
    assert!(timed.offers > 0, "the list changed");
    let _: Seq = bed.commit(vec![Operation::PutMailbox(original)]);
    bed.settle();
    bed.views.close(id);
    bed.finish();
    timed
}

/// The list of the account's mailboxes, in the server's order.
const fn mailbox_list(account: Id<Account>) -> ListView<Mailbox> {
    ListView::new(
        MailboxFilter::new(account),
        MailboxSort::ServerOrderThenName,
    )
}

/// Whether some message of the store has [`RARE`], which is so once [`tag_rare`] has run on it.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
#[must_use]
pub fn is_tagged(directory: &Path) -> bool {
    let mut bed = Bed::open(directory, Setup::USUAL);
    let tagged = !bed.listed(Listing::Sparse).is_empty();
    bed.finish();
    tagged
}

/// Gives [`RARE`] to every thousandth message of the plain list, from the five hundredth.
///
/// Nothing is done when a message has it already. The keyword is not the fixture's, so a plain
/// load is not changed, and the scenarios expect this to have been done to their store.
///
/// # Panics
///
/// When the store is not one the scenario can run on, or a call to it fails.
pub fn tag_rare(directory: &Path) {
    let mut bed = Bed::open(directory, Setup::USUAL);
    if bed.listed(Listing::Sparse).is_empty() {
        let ids: Vec<Id<Message>> = bed
            .listed(Listing::Plain)
            .iter()
            .skip(RARE_FROM)
            .step_by(RARE_EVERY)
            .copied()
            .collect();
        let rare = keyword_of(Which::Rare);
        let tagged: Vec<Message> = bed
            .messages(&ids)
            .iter()
            .map(|message| flipped(message, &rare))
            .collect();
        let _: Option<Seq> = bed.commit_in_pages(puts(tagged));
        bed.settle();
    }
    bed.finish();
}

/// The messages of the store as they are stored, by identifier, for a test that a scenario left
/// them as it found them.
#[must_use]
pub fn stored(directory: &Path) -> Vec<(Id<Message>, BTreeSet<Keyword>)> {
    let mut bed = Bed::open(directory, Setup::USUAL);
    let ids = bed.listed(Listing::Plain);
    let found = bed
        .messages(&ids)
        .iter()
        .map(|message| (message.id(), message.keywords().clone()))
        .collect();
    bed.finish();
    found
}
