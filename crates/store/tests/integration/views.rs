// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Views of a real store: what each kind sends, what a caller may do wrong, and that neither a
//! full queue nor a sink with no room holds anyone for ever.
//!
//! A test whose failure is a wait that never ends is stopped by the runner's limit on a test.

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::iter;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::Duration;

    use tempfile::TempDir;
    use zganda_domain::cursor::{Cursor, CursorKey, CursorScope};
    use zganda_domain::diff::{
        AggregateDiff, ListDiff, Presence, RecordDiff, apply, apply_aggregate, apply_record,
    };
    use zganda_domain::entity::{
        Account, AccountParts, Attachments, Envelope, EnvelopeParts, Header, Mailbox, MailboxParts,
        Message, MessageMailboxes, MessageParts, Subscription, Thread, ThreadParts,
    };
    use zganda_domain::id::Id;
    use zganda_domain::keyword::{Keyword, KnownKeyword};
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::{Count, MessageSize, SortOrder};
    use zganda_domain::server_ref::ServerRef;
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::{AccountName, MailboxName, Preview};
    use zganda_domain::time::ReceivedAt;
    use zganda_domain::view::{
        AggregateDefinition, Direction, EAGER_ROWS_MOST, KeywordCondition, ListView, MailboxFilter,
        MailboxSort, MessageFilter, MessageSort, MessageSortKey, ViewDefinition,
    };
    use zganda_store::bounds::{
        ASSIGN_MOST, READ_MOST, READERS_MOST, VIEW_PLACE_MOST, VIEWS_OPEN_MOST,
    };
    use zganda_store::{
        AssignList, Batch, EagerSent, IdList, ListSent, OpenError, Operation, Reader, RecordSent,
        Seq, Sink, Store, StoreError, Synced, TestOptions, ViewFault, Views, Writer,
    };
    use zganda_testkit::generators::batch::write_empty_store;

    /// How long a test waits for what must come. It is shorter than the runner's limit, so that a
    /// test that waits in vain says for what.
    const SOON: Duration = Duration::from_secs(4);

    /// A store with one account and one thread, and its views.
    struct World {
        _directory: TempDir,
        store: Store,
        writer: Writer,
        views: Views,
        account: Id<Account>,
        thread: Id<Thread>,
        /// A commit every view has reflected, so that settling on it waits only for what was
        /// asked before.
        start: Seq,
    }

    fn world() -> World {
        world_with(TestOptions::default())
    }

    /// A world opened with `options`, whose writes never wait for the disk.
    fn world_with(options: TestOptions) -> World {
        let directory = tempfile::tempdir().unwrap();
        write_empty_store(directory.path());
        let quick = TestOptions {
            skip_flush: true,
            ..options
        };
        let store = Store::open_observed(directory.path(), quick).unwrap().0;
        let writer = store.writer();
        let views = store.views().unwrap();
        let account = writer.assign_account().unwrap();
        let put = Operation::PutAccount(
            Account::new(AccountParts {
                id: account,
                name: AccountName::typed("a").unwrap(),
                services: Services::only(Service::MailStore),
            })
            .unwrap(),
        );
        let _: Seq = commit(&writer, vec![put]);
        let thread = assigned(&writer, account, "t", 1)[0];
        let threads = Operation::PutThread(Thread::new(ThreadParts {
            id: thread,
            account,
        }));
        let start = commit(&writer, vec![threads]);
        World {
            _directory: directory,
            store,
            writer,
            views,
            account,
            thread,
            start,
        }
    }

    /// The identifiers of `count` references that start with `prefix`.
    fn assigned<K: Synced>(
        writer: &Writer,
        account: Id<Account>,
        prefix: &str,
        count: usize,
    ) -> Vec<Id<K>> {
        let references: Vec<ServerRef<K>> = (0..count)
            .map(|number| ServerRef::from_bytes(format!("{prefix}{number}").as_bytes()).unwrap())
            .collect();
        references
            .chunks(ASSIGN_MOST)
            .flat_map(|page| {
                writer
                    .assign(account, &AssignList::new(page.to_vec()).unwrap())
                    .unwrap()
            })
            .collect()
    }

    fn commit(writer: &Writer, operations: Vec<Operation>) -> Seq {
        writer
            .commit(Batch::new(operations, Vec::new()).unwrap())
            .unwrap()
            .seq
    }

    impl World {
        fn commit(&self, operations: Vec<Operation>) -> Seq {
            commit(&self.writer, operations)
        }

        /// Commits `operations` and waits until the views have caught up.
        fn settled(&self, operations: Vec<Operation>) {
            self.views.settle(self.commit(operations)).unwrap();
        }

        /// Waits until what was asked of the views is done.
        fn done(&self) {
            self.views.settle(self.start).unwrap();
        }

        /// `count` mailboxes, put, named by `prefix` and their number.
        fn mailboxes<const N: usize>(&self, prefix: &str) -> [Id<Mailbox>; N] {
            let ids: Vec<Id<Mailbox>> = assigned(&self.writer, self.account, prefix, N);
            let puts = ids.iter().map(|&id| self.mailbox(id, prefix, 0)).collect();
            let _: Seq = self.commit(puts);
            ids.try_into().unwrap()
        }

        fn mailbox(&self, id: Id<Mailbox>, name: &str, order: u64) -> Operation {
            Operation::PutMailbox(
                Mailbox::new(MailboxParts {
                    id,
                    account: self.account,
                    parent: None,
                    name: MailboxName::typed(name).unwrap(),
                    role: None,
                    sort_order: SortOrder::new(order),
                    rights: MailboxRights::empty(),
                    subscription: Subscription::Unsubscribed,
                })
                .unwrap(),
            )
        }

        /// Identifiers for messages, none put.
        fn messages<const N: usize>(&self, prefix: &str) -> [Id<Message>; N] {
            assigned(&self.writer, self.account, prefix, N)
                .try_into()
                .unwrap()
        }

        /// Puts the message `id` in `mailbox`, received at `second`, with `keywords`.
        fn put(
            &self,
            id: Id<Message>,
            mailbox: Id<Mailbox>,
            second: u8,
            keywords: &[KnownKeyword],
        ) -> Operation {
            self.sized(id, mailbox, second, keywords, 1)
        }

        fn sized(
            &self,
            id: Id<Message>,
            mailbox: Id<Mailbox>,
            second: u8,
            keywords: &[KnownKeyword],
            size: u64,
        ) -> Operation {
            let received_at: ReceivedAt = format!("2026-01-01T00:00:{second:02}Z").parse().unwrap();
            let absent = EnvelopeParts {
                from: Header::Absent,
                sender: Header::Absent,
                reply_to: Header::Absent,
                to: Header::Absent,
                cc: Header::Absent,
                bcc: Header::Absent,
                subject: Header::Absent,
                sent_at: Header::Absent,
                message_id: Header::Absent,
                in_reply_to: Header::Absent,
                references: Header::Absent,
            };
            Operation::PutMessage(Box::new(
                Message::new(MessageParts {
                    id,
                    account: self.account,
                    thread: self.thread,
                    mailboxes: MessageMailboxes::new(mailbox),
                    keywords: keywords
                        .iter()
                        .map(|&known| Keyword::Known(known))
                        .collect::<BTreeSet<_>>(),
                    size: MessageSize::new(size),
                    received_at,
                    attachments: Attachments::Absent,
                    preview: Preview::typed("").unwrap(),
                    envelope: Envelope::new(absent),
                })
                .unwrap(),
            ))
        }

        fn list(
            &self,
            name: u64,
            mailbox: Id<Mailbox>,
            keyword: Option<KeywordCondition>,
            direction: Direction,
        ) -> Watch<ListSent<Message>> {
            let (sink, watch) = watched(name);
            self.views
                .open_messages(watch.name, rows_in(mailbox, keyword, direction), sink)
                .unwrap();
            watch
        }

        /// The plain list of `mailbox`, oldest first.
        fn plain(&self, name: u64, mailbox: Id<Mailbox>) -> Watch<ListSent<Message>> {
            self.list(name, mailbox, None, Direction::Ascending)
        }

        fn count(
            &self,
            name: u64,
            mailbox: Id<Mailbox>,
            keyword: Option<KeywordCondition>,
        ) -> Watch<AggregateDiff> {
            let (sink, watch) = watched(name);
            let definition =
                AggregateDefinition::MessageCount(MessageFilter::new(mailbox, keyword));
            self.views.open_count(watch.name, definition, sink).unwrap();
            watch
        }

        fn message(&self, name: u64, message: Id<Message>) -> Watch<RecordSent<Message>> {
            let (sink, watch) = watched(name);
            self.views.open_message(watch.name, message, sink).unwrap();
            watch
        }

        fn mailbox_list(&self, name: u64) -> Watch<EagerSent<Mailbox>> {
            let (sink, watch) = watched(name);
            let view = ListView::new(
                MailboxFilter::new(self.account),
                MailboxSort::ServerOrderThenName,
            );
            self.views.open_mailboxes(watch.name, view, sink).unwrap();
            watch
        }

        /// What the plain list of `mailbox` holds when it is opened now, under `name`.
        fn fresh(&self, name: u64, mailbox: Id<Mailbox>) -> Vec<Id<Message>> {
            let fresh = self.plain(name, mailbox);
            self.done();
            let held = fresh.list();
            self.views.close(fresh.name);
            held
        }
    }

    fn rows_in(
        mailbox: Id<Mailbox>,
        keyword: Option<KeywordCondition>,
        direction: Direction,
    ) -> ListView<Message> {
        ListView::new(
            MessageFilter::new(mailbox, keyword),
            MessageSort::new(MessageSortKey::ReceivedAt, direction),
        )
    }

    const fn has(keyword: KnownKeyword) -> KeywordCondition {
        KeywordCondition::Has(Keyword::Known(keyword))
    }

    const fn lacks(keyword: KnownKeyword) -> KeywordCondition {
        KeywordCondition::Lacks(Keyword::Known(keyword))
    }

    fn name(raw: u64) -> Id<ViewDefinition> {
        Id::from_raw(raw).unwrap()
    }

    /// What a test does to a sink and sees of it.
    #[derive(Default)]
    struct Gate {
        /// Whether every offer is refused.
        shut: AtomicBool,
        /// Offers refused.
        refused: AtomicUsize,
        /// Whether the test's `close` of the view has returned.
        closed: AtomicBool,
        /// Offers made after that.
        late: AtomicUsize,
    }

    impl Gate {
        fn shut(&self) {
            self.shut.store(true, Ordering::SeqCst);
        }

        fn open(&self) {
            self.shut.store(false, Ordering::SeqCst);
        }

        /// Waits until the sink has refused an offer, so that the views thread keeps an item.
        fn wait_for_refusal(&self) {
            while self.refused.load(Ordering::SeqCst) == 0 {
                thread::sleep(Duration::from_millis(1));
            }
        }
    }

    /// A sink over a bounded channel, as a real consumer has.
    struct Through<T> {
        items: mpsc::SyncSender<T>,
        faults: mpsc::SyncSender<ViewFault>,
        gate: Arc<Gate>,
    }

    impl<T: Send> Sink<T> for Through<T> {
        fn offer(&mut self, item: T) -> Result<(), T> {
            if self.gate.closed.load(Ordering::SeqCst) {
                let _: usize = self.gate.late.fetch_add(1, Ordering::SeqCst);
            }
            if self.gate.shut.load(Ordering::SeqCst) {
                let _: usize = self.gate.refused.fetch_add(1, Ordering::SeqCst);
                return Err(item);
            }
            self.items.try_send(item).map_err(|refused| match refused {
                mpsc::TrySendError::Full(back) | mpsc::TrySendError::Disconnected(back) => back,
            })
        }

        fn ended(&mut self, fault: ViewFault) {
            self.faults
                .try_send(fault)
                .expect("a view ends at most once");
        }
    }

    /// The consumer's end of a sink, with the name its view is opened under.
    struct Watch<T> {
        name: Id<ViewDefinition>,
        items: mpsc::Receiver<T>,
        faults: mpsc::Receiver<ViewFault>,
        gate: Arc<Gate>,
    }

    /// A sink and its consumer's end, for the view `raw`.
    fn watched<T: Send + 'static>(raw: u64) -> (Box<dyn Sink<T>>, Watch<T>) {
        let (items, taken) = mpsc::sync_channel(256);
        let (faults, told) = mpsc::sync_channel(1);
        let gate = Arc::new(Gate::default());
        let sink = Through {
            items,
            faults,
            gate: Arc::clone(&gate),
        };
        let watch = Watch {
            name: name(raw),
            items: taken,
            faults: told,
            gate,
        };
        (Box::new(sink), watch)
    }

    impl<T> Watch<T> {
        /// Everything that arrived and was not looked at.
        fn arrived(&self) -> Vec<T> {
            self.items.try_iter().collect()
        }

        /// The faults told and not looked at.
        fn faults(&self) -> Vec<ViewFault> {
            self.faults.try_iter().collect()
        }

        /// The next item, waiting for it.
        fn next(&self) -> T {
            self.items.recv_timeout(SOON).unwrap()
        }
    }

    impl Watch<ListSent<Message>> {
        /// Applies what arrived to `held` and returns the diffs. No rows were asked for.
        fn follow(&self, held: &mut Vec<Id<Message>>) -> Vec<ListDiff<Message>> {
            assert_eq!(self.faults(), [], "the view goes on");
            self.arrived()
                .into_iter()
                .map(|sent| match sent {
                    ListSent::Diff(diff) => {
                        apply(held, &diff).unwrap();
                        diff
                    }
                    ListSent::Rows(rows) => panic!("rows not asked for: {}", rows.len()),
                })
                .collect()
        }

        /// The rows of a list none of whose diffs was looked at yet.
        fn list(&self) -> Vec<Id<Message>> {
            let mut held = Vec::new();
            drop(self.follow(&mut held));
            held
        }
    }

    impl Watch<AggregateDiff> {
        /// Every number that arrived.
        fn numbers(&self) -> Vec<u64> {
            assert_eq!(self.faults(), [], "the view goes on");
            self.arrived()
                .into_iter()
                .map(|diff| {
                    let mut held = Count::new(0);
                    apply_aggregate(&mut held, diff);
                    held.get()
                })
                .collect()
        }
    }

    impl<K> Watch<RecordSent<K>> {
        /// The diffs that arrived, each with the part of its entity that `part` reads, applied to
        /// `held`.
        fn records<P>(
            &self,
            held: &mut Presence,
            part: impl Fn(&K) -> P,
        ) -> Vec<(RecordDiff, Option<P>)> {
            assert_eq!(self.faults(), [], "the view goes on");
            self.arrived()
                .into_iter()
                .map(|sent| {
                    apply_record(held, sent.diff).unwrap();
                    (sent.diff, sent.entity.map(|entity| part(&entity.unwrap())))
                })
                .collect()
        }
    }

    /// Runs `body` on a thread of its own and fails when it does not return soon.
    fn returns<T: Send + 'static>(what: &str, body: impl FnOnce() -> T + Send + 'static) -> T {
        let (answer, answered) = mpsc::sync_channel(1);
        let running = thread::spawn(move || answer.send(body()));
        let value = answered
            .recv_timeout(SOON)
            .unwrap_or_else(|_late| panic!("{what} does not return"));
        running.join().unwrap().unwrap();
        value
    }

    #[test]
    fn a_message_list_opens_with_its_rows_and_follows_commits() {
        use KnownKeyword::{Flagged, Seen};
        let world = world();
        let [inbox, other] = world.mailboxes("m");
        let [a, b, c, d] = world.messages("x");
        let _: Seq = world.commit(vec![
            world.put(a, inbox, 10, &[Seen]),
            world.put(b, inbox, 20, &[]),
            world.put(c, inbox, 30, &[Seen]),
            world.put(d, other, 15, &[Seen]),
        ]);
        let views = [
            (None, Direction::Ascending),
            (None, Direction::Descending),
            (Some(has(Seen)), Direction::Ascending),
            (Some(has(Seen)), Direction::Descending),
            (Some(lacks(Seen)), Direction::Ascending),
            (Some(lacks(Seen)), Direction::Descending),
        ];
        let watches: Vec<_> = (1..)
            .zip(views)
            .map(|(raw, (keyword, direction))| world.list(raw, inbox, keyword, direction))
            .collect();
        world.done();
        let mut held: Vec<Vec<Id<Message>>> = vec![Vec::new(); watches.len()];
        let mut follow = |step: &str, expected: [Vec<Id<Message>>; 6]| {
            for ((watch, rows), want) in watches.iter().zip(&mut held).zip(expected) {
                let diffs = watch.follow(rows);
                assert_eq!(*rows, want, "{step}, view {}: {diffs:?}", watch.name);
            }
        };
        follow(
            "opened",
            [
                vec![a, b, c],
                vec![c, b, a],
                vec![a, c],
                vec![c, a],
                vec![b],
                vec![b],
            ],
        );

        // The message of the other mailbox moves into this one, between the first two.
        world.settled(vec![world.put(d, inbox, 15, &[Seen])]);
        follow(
            "one enters",
            [
                vec![a, d, b, c],
                vec![c, b, d, a],
                vec![a, d, c],
                vec![c, d, a],
                vec![b],
                vec![b],
            ],
        );

        // One row passes from one test to the other, and one that stays is received later.
        world.settled(vec![
            world.put(c, inbox, 30, &[Flagged]),
            world.put(a, inbox, 25, &[Seen]),
        ]);
        follow(
            "one changes sides and one moves",
            [
                vec![d, b, a, c],
                vec![c, a, b, d],
                vec![d, a],
                vec![a, d],
                vec![b, c],
                vec![c, b],
            ],
        );

        world.settled(vec![
            Operation::DestroyMessage(b),
            world.put(d, other, 15, &[Seen]),
        ]);
        follow(
            "one is destroyed and one leaves",
            [vec![a, c], vec![c, a], vec![a], vec![a], vec![c], vec![c]],
        );
    }

    /// A change of a row that keeps its place is `Changed`, and a commit that names no row of the
    /// list sends nothing.
    #[test]
    fn a_message_list_names_the_rows_that_changed_and_no_others() {
        let world = world();
        let [inbox, other] = world.mailboxes("m");
        let [a, b, c] = world.messages("x");
        let _: Seq = world.commit(vec![
            world.put(a, inbox, 10, &[]),
            world.put(b, inbox, 20, &[]),
        ]);
        let watch = world.plain(1, inbox);
        world.done();
        let mut held = Vec::new();
        drop(watch.follow(&mut held));
        world.settled(vec![world.put(c, other, 10, &[])]);
        assert_eq!(watch.follow(&mut held), [], "another mailbox's message");
        world.settled(vec![world.sized(b, inbox, 20, &[], 7)]);
        match watch.follow(&mut held).as_slice() {
            [ListDiff::Changed(run)] => {
                assert_eq!((run.at().get(), run.count().get()), (1, 1), "the row of b");
            }
            diffs => panic!("one change of one row: {diffs:?}"),
        }
    }

    #[test]
    fn the_mailbox_list_carries_its_rows() {
        let world = world();
        let [a, b, c]: [Id<Mailbox>; 3] = assigned(&world.writer, world.account, "m", 3)
            .try_into()
            .unwrap();
        let _: Seq = world.commit(vec![world.mailbox(a, "a", 1), world.mailbox(b, "b", 1)]);
        let watch = world.mailbox_list(1);
        world.done();

        let mut held: Vec<Id<Mailbox>> = Vec::new();
        let mut rows: BTreeMap<Id<Mailbox>, String> = BTreeMap::new();
        let mut follow = |step: &str, expected: &[(Id<Mailbox>, &str)]| {
            assert_eq!(watch.faults(), [], "{step}: the view goes on");
            for EagerSent {
                diff,
                rows: carried,
            } in watch.arrived()
            {
                apply(&mut held, &diff).unwrap();
                for (id, row) in carried {
                    let mailbox = row.unwrap();
                    assert_eq!(mailbox.id(), id, "{step}: the row asked for");
                    drop(rows.insert(id, mailbox.name().as_str().to_owned()));
                }
            }
            let shown: Vec<(Id<Mailbox>, &str)> =
                held.iter().map(|id| (*id, rows[id].as_str())).collect();
            assert_eq!(shown, expected, "{step}");
        };
        follow("opened", &[(a, "a"), (b, "b")]);

        world.settled(vec![world.mailbox(c, "c", 0)]);
        follow("the server puts one first", &[(c, "c"), (a, "a"), (b, "b")]);

        world.settled(vec![world.mailbox(a, "z", 1)]);
        follow("a new name moves one", &[(c, "c"), (b, "b"), (a, "z")]);

        world.settled(vec![world.mailbox(b, "bb", 1)]);
        follow("a new name in place", &[(c, "c"), (b, "bb"), (a, "z")]);

        world.settled(vec![Operation::DestroyMailbox(c)]);
        follow("one is destroyed", &[(b, "bb"), (a, "z")]);
    }

    /// The rows of one diff are read in pages, and this list needs a second one.
    #[test]
    fn the_mailbox_list_carries_more_rows_than_one_page() {
        const ROWS: usize = READ_MOST + 1;
        let world = world();
        let ids: [Id<Mailbox>; ROWS] = world.mailboxes("m");
        let watch = world.mailbox_list(1);
        world.done();
        let sent = watch.arrived();
        let [first] = sent.as_slice() else {
            panic!("one reset: {sent:?}")
        };
        let rows: Vec<Id<Mailbox>> = first
            .rows
            .iter()
            .map(|(id, row)| {
                assert_eq!(row.as_ref().unwrap().id(), *id, "the row asked for");
                *id
            })
            .collect();
        assert_eq!(rows, ids, "every row, in the list's order");
    }

    #[test]
    fn a_record_follows_its_entity_from_absent_to_present_and_back() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [message] = world.messages("x");
        let [box_id]: [Id<Mailbox>; 1] = assigned(&world.writer, world.account, "n", 1)
            .try_into()
            .unwrap();
        let of_message = world.message(1, message);
        let (sink, of_mailbox) = watched(2);
        world
            .views
            .open_mailbox(of_mailbox.name, box_id, sink)
            .unwrap();
        world.done();

        world.settled(vec![
            world.sized(message, inbox, 1, &[], 10),
            world.mailbox(box_id, "n", 0),
        ]);
        world.settled(vec![
            world.sized(message, inbox, 1, &[], 11),
            world.mailbox(box_id, "o", 0),
        ]);
        world.settled(vec![
            Operation::DestroyMessage(message),
            Operation::DestroyMailbox(box_id),
        ]);
        let size = |stored: &Message| stored.size().get();
        assert_eq!(
            of_message.records(&mut Presence::Absent, size),
            [
                (RecordDiff::Reset(Presence::Absent), None),
                (RecordDiff::Reset(Presence::Present), Some(10)),
                (RecordDiff::Changed, Some(11)),
                (RecordDiff::Reset(Presence::Absent), None),
            ],
            "the message"
        );
        let label = |stored: &Mailbox| stored.name().as_str().to_owned();
        assert_eq!(
            of_mailbox.records(&mut Presence::Absent, label),
            [
                (RecordDiff::Reset(Presence::Absent), None),
                (RecordDiff::Reset(Presence::Present), Some("n".to_owned())),
                (RecordDiff::Changed, Some("o".to_owned())),
                (RecordDiff::Reset(Presence::Absent), None),
            ],
            "the mailbox"
        );
    }

    #[test]
    fn a_count_follows_its_mailbox() {
        use KnownKeyword::Seen;
        let world = world();
        let [inbox, other] = world.mailboxes("m");
        let [a, b] = world.messages("x");
        let all = world.count(1, inbox, None);
        let seen = world.count(2, inbox, Some(has(Seen)));
        let unread = world.count(3, inbox, Some(lacks(Seen)));
        world.done();
        world.settled(vec![
            world.put(a, inbox, 1, &[]),
            world.put(b, inbox, 2, &[Seen]),
        ]);
        world.settled(vec![world.put(a, inbox, 1, &[Seen])]);
        // A change that moves no number sends nothing.
        world.settled(vec![world.sized(a, inbox, 1, &[Seen], 9)]);
        world.settled(vec![world.put(b, other, 2, &[Seen])]);
        world.settled(vec![Operation::DestroyMessage(a)]);
        assert_eq!(all.numbers(), [0, 2, 1, 0], "every message");
        assert_eq!(seen.numbers(), [0, 1, 2, 1, 0], "those seen");
        assert_eq!(unread.numbers(), [0, 1, 0], "those not seen");
    }

    #[test]
    fn views_of_what_does_not_exist_open_and_come_alive() {
        let world = world();
        let [gone] = world.mailboxes("gone");
        let [later]: [Id<Mailbox>; 1] = assigned(&world.writer, world.account, "later", 1)
            .try_into()
            .unwrap();
        let [message] = world.messages("x");
        let _: Seq = world.commit(vec![Operation::DestroyMailbox(gone)]);

        let of_later = world.plain(1, later);
        let of_none = world.plain(2, Id::from_raw(u64::MAX).unwrap());
        let record = world.message(3, message);
        let none = world.message(4, Id::from_raw(u64::MAX).unwrap());
        let counted_gone = world.count(5, gone, None);
        let counted_later = world.count(6, later, None);
        // An opening that is read after the commit below would show it in its first item.
        world.done();
        world.settled(vec![
            world.mailbox(later, "later", 0),
            world.put(message, later, 1, &[]),
        ]);

        let mut held = Vec::new();
        let diffs = of_later.follow(&mut held);
        assert!(
            matches!(
                diffs.as_slice(),
                [ListDiff::Reset(_), ListDiff::Inserted(_)]
            ),
            "empty, then one row: {diffs:?}"
        );
        assert_eq!(held, [message], "the mailbox's first message");
        let mut empty = Vec::new();
        assert_eq!(of_none.follow(&mut empty).len(), 1, "one empty reset");
        assert_eq!(empty, [], "nothing can be filed there");
        let id = |stored: &Message| stored.id();
        assert_eq!(
            record.records(&mut Presence::Absent, id),
            [
                (RecordDiff::Reset(Presence::Absent), None),
                (RecordDiff::Reset(Presence::Present), Some(message)),
            ],
            "the message arrives"
        );
        assert_eq!(
            none.records(&mut Presence::Absent, id),
            [(RecordDiff::Reset(Presence::Absent), None)],
            "no message has that identifier"
        );
        assert_eq!(counted_gone.numbers(), [0], "a destroyed mailbox is empty");
        assert_eq!(counted_later.numbers(), [0, 1], "the first message");
    }

    #[test]
    fn an_unseen_keyword_becomes_seen_while_views_are_open() {
        use KnownKeyword::Flagged;
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a, b] = world.messages("x");
        let _: Seq = world.commit(vec![
            world.put(a, inbox, 1, &[]),
            world.put(b, inbox, 2, &[]),
        ]);
        let with = world.list(1, inbox, Some(has(Flagged)), Direction::Ascending);
        let without = world.list(2, inbox, Some(lacks(Flagged)), Direction::Ascending);
        world.done();
        let (mut flagged, mut plain) = (Vec::new(), Vec::new());
        drop((with.follow(&mut flagged), without.follow(&mut plain)));
        assert_eq!(flagged, [], "no message ever carried it");
        assert_eq!(plain, [a, b], "so every message lacks it");
        world.settled(vec![world.put(a, inbox, 1, &[Flagged])]);
        drop((with.follow(&mut flagged), without.follow(&mut plain)));
        assert_eq!(flagged, [a], "the first that carries it");
        assert_eq!(plain, [b], "and the one left");
    }

    /// The commits are more than three times what the queues of the writer and of the views hold together, so
    /// a commit that took a place in either for the view would wait for ever. More of them would
    /// only change the same row again.
    #[test]
    fn a_sink_with_no_room_never_holds_the_writer() {
        const COMMITS: u64 = 250;
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a, b] = world.messages("x");
        let _: Seq = world.commit(vec![world.put(a, inbox, 1, &[])]);
        let watch = world.plain(1, inbox);
        world.done();
        let mut held = Vec::new();
        drop(watch.follow(&mut held));
        watch.gate.shut();
        let _: Seq = world.commit(vec![world.put(b, inbox, 2, &[])]);
        watch.gate.wait_for_refusal();
        let mut last = world.start;
        for number in 0..COMMITS {
            last = world.commit(vec![world.sized(
                a,
                inbox,
                1,
                &[],
                number.saturating_add(2),
            )]);
        }
        watch.gate.open();
        world.views.settle(last).unwrap();
        drop(watch.follow(&mut held));
        assert_eq!(held, [a, b], "the view has caught up");
        assert_eq!(world.fresh(2, inbox), held, "as a view opened now");
    }

    #[test]
    fn a_view_closed_while_its_sink_has_no_room_frees_the_others() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a] = world.messages("x");
        let stuck = world.count(1, inbox, None);
        let second = world.message(2, a);
        world.done();
        drop(second.arrived());
        stuck.gate.shut();
        let _: Seq = world.commit(vec![world.put(a, inbox, 1, &[])]);
        stuck.gate.wait_for_refusal();
        world.views.close(stuck.name);
        let mut last = world.start;
        for size in 2..=101 {
            last = world.commit(vec![world.sized(a, inbox, 1, &[], size)]);
        }
        world.views.settle(last).unwrap();
        let size = |stored: &Message| stored.size().get();
        let arrived = second.records(&mut Presence::Absent, size);
        assert_eq!(
            arrived.last(),
            Some(&(RecordDiff::Changed, Some(101))),
            "the second view follows the commits"
        );
        assert_eq!(world.fresh(3, inbox), [a], "and a third opens");
    }

    /// A world where two views keep an item each, because their sinks have no room, and the queue
    /// is full.
    fn blocked() -> (World, Watch<AggregateDiff>, Watch<ListSent<Message>>) {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a] = world.messages("x");
        let first = world.count(1, inbox, None);
        let second = world.plain(2, inbox);
        world.done();
        first.gate.shut();
        second.gate.shut();
        let _: Seq = world.commit(vec![world.put(a, inbox, 1, &[])]);
        first.gate.wait_for_refusal();
        second.gate.wait_for_refusal();
        let asked = IdList::new(vec![a]).unwrap();
        let back = iter::repeat_with(|| world.views.rows(second.name, asked.clone()))
            .find_map(Result::err)
            .unwrap();
        assert_eq!(
            back, asked,
            "the identifiers come back when the queue is full"
        );
        (world, first, second)
    }

    #[test]
    fn two_views_with_full_sinks_are_closed_in_turn_while_the_queue_is_full() {
        let (world, first, second) = blocked();
        let views = world.views.clone();
        let names = [first.name, second.name];
        returns("closing two views in turn", move || {
            for name in names {
                views.close(name);
            }
        });
        let (settling, start) = (world.views.clone(), world.start);
        returns("settling", move || settling.settle(start)).unwrap();
    }

    #[test]
    fn closing_or_dropping_the_store_returns_while_a_sink_and_the_queue_are_full() {
        let (closing, _first, _second) = blocked();
        let (held, start) = (closing.views.clone(), closing.start);
        let opener = {
            let views = held.clone();
            thread::spawn(move || {
                let (sink, _watch) = watched(9);
                views.open_message(name(9), Id::from_raw(1).unwrap(), sink)
            })
        };
        returns("Store::close", move || closing.store.close()).unwrap();
        assert_eq!(
            opener.join().unwrap(),
            Err(OpenError::Closed),
            "a caller that waits for room is let go"
        );
        let (sink, _watch) = watched(3);
        assert_eq!(
            held.open_message(name(3), Id::from_raw(1).unwrap(), sink),
            Err(OpenError::Closed),
            "nothing opens afterwards"
        );
        let asked = IdList::new(Vec::new()).unwrap();
        assert_eq!(
            held.rows(name(1), asked.clone()),
            Err(asked),
            "a request for rows comes back"
        );
        assert_eq!(
            held.settle(start),
            Err(StoreError::Closed),
            "and nothing settles"
        );
        held.close(name(1));

        let (dropping, _third, _fourth) = blocked();
        returns("dropping the store", move || drop(dropping.store));
    }

    #[test]
    fn calls_that_cross_do_nothing_wrong() {
        let world = world();
        let [inbox, other] = world.mailboxes("m");
        let [a, b, gone] = world.messages("x");
        let _: Seq = world.commit(vec![
            world.put(a, inbox, 1, &[]),
            world.put(b, other, 2, &[]),
            world.put(gone, inbox, 3, &[]),
        ]);
        let _: Seq = world.commit(vec![Operation::DestroyMessage(gone)]);
        let list = world.plain(1, inbox);
        let record = world.message(2, a);
        world.done();
        drop((list.arrived(), record.arrived()));
        let all = || IdList::new(vec![a, b, gone]).unwrap();

        world.views.rows(name(7), all()).unwrap();
        world.views.rows(record.name, all()).unwrap();
        world.done();
        assert_eq!(list.arrived().len(), 0, "rows of a view never opened");
        assert_eq!(record.arrived().len(), 0, "rows of a record");

        // A row that is not in the view is answered as it is, and one that is destroyed is not.
        world.views.rows(list.name, all()).unwrap();
        world.done();
        match list.arrived().as_slice() {
            [ListSent::Rows(rows)] => {
                let ids: Vec<_> = rows.iter().map(|(id, _)| *id).collect();
                assert_eq!(ids, [a, b], "the rows that exist");
            }
            sent => panic!("one answer: {sent:?}"),
        }

        world.views.close(name(8));
        world.views.close(list.name);
        world.views.close(list.name);
        world.views.rows(list.name, all()).unwrap();
        world.done();
        assert_eq!(list.arrived().len(), 0, "rows of a view just closed");

        let again = world.plain(1, inbox);
        world.done();
        assert_eq!(
            again.list(),
            [a],
            "an identifier opened again after its close"
        );
        assert_eq!(list.arrived().len(), 0, "the closed view is sent nothing");
        world.settled(vec![world.put(b, inbox, 2, &[])]);
        assert_eq!(again.arrived().len(), 1, "the new view follows commits");
    }

    #[test]
    fn an_open_identifier_is_refused_at_once() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a] = world.messages("x");
        let first = world.plain(1, inbox);
        world.done();
        let (sink, second) = watched::<RecordSent<Message>>(1);
        assert_eq!(
            world.views.open_message(second.name, a, sink),
            Err(OpenError::AlreadyOpen),
            "the identifier is taken"
        );
        world.settled(vec![world.put(a, inbox, 1, &[])]);
        assert_eq!(first.list(), [a], "the first view goes on");
        assert_eq!(second.arrived().len(), 0, "the second never began");
    }

    /// The register of open identifiers outlives the store in every handle. What it holds must
    /// not decide the answer once the store is closed.
    #[test]
    fn a_handle_kept_after_the_store_closes_says_closed_whatever_is_open() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let most = u64::try_from(VIEWS_OPEN_MOST).unwrap();
        let _watches: Vec<_> = (1..=most)
            .map(|raw| world.count(raw, inbox, None))
            .collect();
        let held = world.views.clone();
        world.store.close().unwrap();
        let count = || AggregateDefinition::MessageCount(MessageFilter::new(inbox, None));
        let (taken, _watch) = watched(1);
        assert_eq!(
            held.open_count(name(1), count(), taken),
            Err(OpenError::Closed),
            "an identifier that was open"
        );
        let past = most.saturating_add(1);
        let (free, _unwatched) = watched(past);
        assert_eq!(
            held.open_count(name(past), count(), free),
            Err(OpenError::Closed),
            "a free identifier, with as many open as may be"
        );
    }

    #[test]
    fn one_view_too_many_is_refused_at_once() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let most = u64::try_from(VIEWS_OPEN_MOST).unwrap();
        let watches: Vec<_> = (1..=most)
            .map(|raw| world.count(raw, inbox, None))
            .collect();
        let past = most.saturating_add(1);
        let (sink, _refused) = watched(past);
        let definition = AggregateDefinition::MessageCount(MessageFilter::new(inbox, None));
        assert_eq!(
            world.views.open_count(name(past), definition, sink),
            Err(OpenError::TooManyViews),
            "the register is full"
        );
        world.views.close(watches[0].name);
        let opened = world.count(past, inbox, None);
        world.done();
        assert_eq!(opened.numbers(), [0], "a close makes room for one");
    }

    /// What ends a list of more rows than the lists may hold, under these options.
    const FEW: usize = 2;

    fn few() -> TestOptions {
        TestOptions {
            ids_most: Some(FEW),
            ..TestOptions::default()
        }
    }

    #[test]
    fn an_identifier_stays_taken_after_a_fault_until_it_is_closed() {
        let world = world_with(few());
        let [inbox, other] = world.mailboxes("m");
        let [a, b, c] = world.messages("x");
        let _: Seq = world.commit(vec![
            world.put(a, inbox, 1, &[]),
            world.put(b, inbox, 2, &[]),
            world.put(c, inbox, 3, &[]),
        ]);
        let doomed = world.plain(1, inbox);
        world.done();
        assert_eq!(
            doomed.faults(),
            [ViewFault::TooManyHeld { most: FEW }],
            "three rows are too many"
        );
        let (sink, _refused) = watched(1);
        assert_eq!(
            world
                .views
                .open_messages(name(1), rows_in(other, None, Direction::Ascending), sink),
            Err(OpenError::AlreadyOpen),
            "its owner has not closed it"
        );
        world.views.close(doomed.name);
        let again = world.plain(1, other);
        world.done();
        assert_eq!(again.list(), [], "it opens after the close");
        assert_eq!(
            doomed.arrived().len(),
            0,
            "nothing was sent before the fault"
        );
    }

    #[test]
    fn after_close_returns_at_most_one_item_arrives() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a] = world.messages("x");
        let _: Seq = world.commit(vec![world.put(a, inbox, 1, &[])]);
        let asked = IdList::new(vec![a]).unwrap();
        for raw in 1..=100 {
            let watch = world.plain(raw, inbox);
            for _ in 0_u8..5 {
                world.views.rows(watch.name, asked.clone()).unwrap();
            }
            // Some views are closed before they are read, and some in the middle of their answers.
            if raw.is_multiple_of(2) {
                drop(watch.next());
            }
            world.views.close(watch.name);
            watch.gate.closed.store(true, Ordering::SeqCst);
            world.done();
            let late = watch.gate.late.load(Ordering::SeqCst);
            assert!(late <= 1, "{late} offers after the close returned");
        }
    }

    #[test]
    fn rows_come_in_the_order_asked_and_skip_what_is_gone() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a, b, c] = world.messages("x");
        let _: Seq = world.commit(vec![
            world.sized(a, inbox, 1, &[], 10),
            world.sized(b, inbox, 2, &[], 20),
            world.sized(c, inbox, 3, &[], 30),
        ]);
        let watch = world.plain(1, inbox);
        world.settled(vec![Operation::DestroyMessage(b)]);
        drop(watch.arrived());
        let asked = IdList::new(vec![c, b, a, c]).unwrap();
        world.views.rows(watch.name, asked).unwrap();
        world.done();
        match watch.arrived().as_slice() {
            [ListSent::Rows(rows)] => {
                let shown: Vec<_> = rows
                    .iter()
                    .map(|(id, row)| (*id, row.as_ref().unwrap().size().get()))
                    .collect();
                assert_eq!(shown, [(c, 30), (a, 10), (c, 30)], "in the order asked");
            }
            sent => panic!("one answer: {sent:?}"),
        }
    }

    /// The thread waits with nothing to do, and the request alone wakes it. What was asked
    /// before may leave one wake unused, so the request is made more than once.
    #[test]
    fn a_request_for_rows_wakes_an_idle_thread() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a] = world.messages("x");
        let _: Seq = world.commit(vec![world.put(a, inbox, 1, &[])]);
        let watch = world.plain(1, inbox);
        world.done();
        assert_eq!(watch.list(), [a], "the first state");
        for _ in 0_u8..3 {
            let asked = IdList::new(vec![a]).unwrap();
            world.views.rows(watch.name, asked).unwrap();
            match watch.next() {
                ListSent::Rows(rows) => assert_eq!(rows.len(), 1, "the row of a"),
                ListSent::Diff(diff) => panic!("nothing changed: {diff:?}"),
            }
        }
    }

    /// As for a request for rows: a close alone wakes the thread, which drops the view's sink.
    #[test]
    fn a_close_wakes_an_idle_thread() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let watches = [1, 2, 3].map(|raw| world.count(raw, inbox, None));
        world.done();
        for watch in &watches {
            assert_eq!(watch.numbers(), [0], "the first state");
        }
        for watch in &watches {
            world.views.close(watch.name);
            assert_eq!(
                watch.items.recv_timeout(SOON),
                Err(mpsc::RecvTimeoutError::Disconnected),
                "the sink is dropped"
            );
        }
    }

    /// Readers until no place is left.
    fn every_reader(store: &Store) -> Vec<Reader> {
        iter::from_fn(|| store.reader().unwrap()).collect()
    }

    #[test]
    fn a_fifth_reader_is_refused_while_views_run() {
        let world = world();
        let readers = every_reader(&world.store);
        assert_eq!(Some(readers.len()), READERS_MOST.checked_sub(1), "the rest");
        assert!(
            world.store.reader().unwrap().is_none(),
            "the views hold one of the places"
        );
        assert!(world.store.views().is_ok(), "a second call takes no other");
        drop(readers);
    }

    #[test]
    fn views_fail_with_no_reader_free() {
        let (_directory, store) = crate::support::empty_store();
        let readers = every_reader(&store);
        assert_eq!(
            store.views().map(drop),
            Err(StoreError::NoReader),
            "every place is taken"
        );
        drop(readers);
        let seq = commit(&store.writer(), Vec::new());
        store.views().unwrap().settle(seq).unwrap();
        store.close().unwrap();
    }

    #[test]
    fn more_than_ten_thousand_mailboxes_end_the_list_with_a_fault() {
        let world = world();
        let ids: Vec<Id<Mailbox>> = assigned(
            &world.writer,
            world.account,
            "m",
            EAGER_ROWS_MOST.saturating_add(1),
        );
        for page in ids.chunks(ASSIGN_MOST) {
            let puts = page.iter().map(|&id| world.mailbox(id, "m", 0)).collect();
            let _: Seq = world.commit(puts);
        }
        let watch = world.mailbox_list(1);
        world.done();
        let fault = ViewFault::TooManyRows {
            most: EAGER_ROWS_MOST,
        };
        assert_eq!(watch.faults(), [fault], "one mailbox too many");
        world.settled(vec![Operation::DestroyMailbox(ids[0])]);
        assert_eq!(watch.faults(), [], "it is told once");
        assert_eq!(watch.arrived().len(), 0, "and sent nothing");
    }

    /// A hundred identifiers for all the lists together.
    fn hundred() -> TestOptions {
        TestOptions {
            ids_most: Some(100),
            ..TestOptions::default()
        }
    }

    #[test]
    fn lists_past_what_they_may_hold_together_end_with_a_fault_and_the_rest_go_on() {
        let world = world_with(hundred());
        let [inbox, other] = world.mailboxes("m");
        let first: [Id<Message>; 60] = world.messages("x");
        let second: [Id<Message>; 41] = world.messages("y");
        let puts = iter::empty()
            .chain(first.iter().map(|&id| world.put(id, inbox, 1, &[])))
            .chain(second.iter().map(|&id| world.put(id, other, 1, &[])))
            .collect();
        let _: Seq = world.commit(puts);

        let held = world.plain(1, inbox);
        let refused = world.plain(2, other);
        world.done();
        let fault = [ViewFault::TooManyHeld { most: 100 }];
        assert_eq!(refused.faults(), fault, "41 more than 60");
        let mut rows = Vec::new();
        drop(held.follow(&mut rows));
        assert_eq!(rows, first, "the first list goes on");
        world.views.close(refused.name);

        world.settled(vec![Operation::DestroyMessage(second[0])]);
        let fits = world.plain(3, other);
        let count = world.count(4, other, None);
        world.done();
        assert_eq!(fits.list(), second[1..], "40 fit");
        // Either list is now as long as the other lets it be, and one message more ends it.
        let [extra] = world.messages("z");
        world.settled(vec![world.put(extra, inbox, 1, &[])]);
        assert_eq!(held.faults(), fault, "a list that grows past what is left");
        assert_eq!(fits.faults(), [], "the other goes on");

        // What the ended list held is free again: a list of 60 opens beside the one of 40.
        world.settled(vec![Operation::DestroyMessage(extra)]);
        let again = world.plain(5, inbox);
        world.done();
        assert_eq!(
            again.list(),
            first,
            "the ended list gave its identifiers back"
        );
        // And so is what a closed one held.
        world.views.close(again.name);
        world.views.close(fits.name);
        assert_eq!(world.fresh(6, inbox), first, "as a closed one does");
        assert_eq!(count.numbers(), [40], "a count is not counted");
    }

    #[test]
    fn a_list_that_ends_leaves_room_for_the_next_in_the_same_change() {
        let world = world_with(hundred());
        let [inbox, other] = world.mailboxes("m");
        let first: [Id<Message>; 110] = world.messages("x");
        let second: [Id<Message>; 50] = world.messages("y");
        let put = |ids: &[Id<Message>], mailbox: Id<Mailbox>| -> Vec<Operation> {
            ids.iter()
                .map(|&id| world.put(id, mailbox, 1, &[]))
                .collect()
        };
        let _: Seq = world.commit([put(&first[..60], inbox), put(&second[..30], other)].concat());
        let ends = world.plain(1, inbox);
        let grows = world.plain(2, other);
        world.done();
        world.settled([put(&first[60..], inbox), put(&second[30..], other)].concat());
        assert_eq!(
            ends.faults(),
            [ViewFault::TooManyHeld { most: 100 }],
            "110 rows are too many whatever the other holds"
        );
        assert_eq!(grows.list(), second, "50 fit once the 60 are given back");
    }

    #[test]
    fn a_list_holding_the_whole_allowance_goes_on_at_the_same_length() {
        // The query is run again in the one, and the rows are placed in the other.
        for place_most in [Some(1), None] {
            stays_at_the_allowance(place_most);
        }
    }

    fn stays_at_the_allowance(place_most: Option<usize>) {
        let world = world_with(TestOptions {
            place_most,
            ..hundred()
        });
        let [inbox] = world.mailboxes("m");
        let ids: [Id<Message>; 101] = world.messages("x");
        let puts = ids[..100]
            .iter()
            .map(|&id| world.put(id, inbox, 1, &[]))
            .collect();
        let _: Seq = world.commit(puts);
        let watch = world.plain(1, inbox);
        world.done();
        let mut held = Vec::new();
        drop(watch.follow(&mut held));
        assert_eq!(held, ids[..100], "a hundred rows");
        world.settled(vec![
            world.sized(ids[3], inbox, 1, &[], 5),
            world.put(ids[0], inbox, 2, &[]),
        ]);
        drop(watch.follow(&mut held));
        let mut expected = ids[1..100].to_vec();
        expected.push(ids[0]);
        assert_eq!(held, expected, "two rows changed, one of them moved");
        world.settled(vec![
            Operation::DestroyMessage(ids[50]),
            world.put(ids[100], inbox, 3, &[]),
        ]);
        drop(watch.follow(&mut held));
        expected.retain(|id| *id != ids[50]);
        expected.push(ids[100]);
        assert_eq!(held, expected, "one left and one came");
    }

    /// Each commit writes its place in the series as the message's size, and the next one waits
    /// until the list's `Changed` for it is taken. So after the n-th `Changed` no answer may hold
    /// a lower number than n.
    fn rows_asked_over(last_change: u64) {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [message] = world.messages("x");
        let _: Seq = world.commit(vec![world.sized(message, inbox, 1, &[], 0)]);
        let watch = world.plain(1, inbox);
        assert!(
            matches!(watch.next(), ListSent::Diff(ListDiff::Reset(_))),
            "the first state"
        );
        let stop = Arc::new(AtomicBool::new(false));
        let asking = {
            let views = world.views.clone();
            let told = Arc::clone(&stop);
            let view = watch.name;
            thread::spawn(move || {
                while !told.load(Ordering::SeqCst) {
                    if views
                        .rows(view, IdList::new(vec![message]).unwrap())
                        .is_err()
                    {
                        thread::yield_now();
                    }
                }
            })
        };
        let mut newest = 0;
        // Takes items until a diff comes, and returns it.
        let mut until_a_diff = |changes: u64| loop {
            match watch.next() {
                ListSent::Diff(diff) => return diff,
                ListSent::Rows(rows) => {
                    let [(_, row)] = rows.as_slice() else {
                        // The message was destroyed, and the `Removed` is on its way.
                        assert_eq!(
                            changes, last_change,
                            "the row is there until the last commit"
                        );
                        continue;
                    };
                    let size = row.as_ref().unwrap().size().get();
                    assert!(size >= newest, "{size} after {newest}");
                    assert!(size >= changes, "{size} after the Changed of {changes}");
                    newest = size;
                }
            }
        };
        for number in 1..=last_change {
            let _: Seq = world.commit(vec![world.sized(message, inbox, 1, &[], number)]);
            let diff = until_a_diff(number.saturating_sub(1));
            assert!(matches!(diff, ListDiff::Changed(_)), "one change: {diff:?}");
        }
        let _: Seq = world.commit(vec![Operation::DestroyMessage(message)]);
        let removed = until_a_diff(last_change);
        assert!(matches!(removed, ListDiff::Removed(_)), "{removed:?}");
        for _ in 0_u8..20 {
            match watch.next() {
                ListSent::Rows(rows) => assert!(rows.is_empty(), "no row after its Removed"),
                ListSent::Diff(diff) => panic!("nothing more changed: {diff:?}"),
            }
        }
        stop.store(true, Ordering::SeqCst);
        // The thread that asks may be behind a full sink, so it is let go by closing the view.
        world.views.close(watch.name);
        asking.join().unwrap();
    }

    #[test]
    fn rows_asked_while_their_message_changes_are_never_older() {
        rows_asked_over(20);
    }

    mod slow {
        use super::rows_asked_over;

        /// A hundred times the changes of the fast group, as more of them meet more orders of the
        /// thread that asks, the writer and the views.
        #[test]
        fn rows_asked_over_many_changes_are_never_older() {
            rows_asked_over(2000);
        }
    }

    #[test]
    fn a_cursor_alone_between_two_mail_commits_leaves_views_correct() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a, b] = world.messages("x");
        let watch = world.plain(1, inbox);
        world.settled(vec![world.put(a, inbox, 1, &[])]);
        let key = CursorKey::new(
            world.account,
            Service::MailStore,
            CursorScope::from_bytes(b"mail").unwrap(),
        );
        let cursor = Cursor::from_bytes(b"c").unwrap();
        let alone = Batch::new(Vec::new(), vec![(key, cursor)]).unwrap();
        let committed = world.writer.commit(alone).unwrap();
        world.views.settle(committed.seq).unwrap();
        world.settled(vec![world.put(b, inbox, 2, &[])]);
        assert_eq!(watch.list(), [a, b], "both messages");
    }

    #[test]
    fn a_view_closed_while_changes_arrive_gets_nothing_more() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a] = world.messages("x");
        let closed = world.message(1, a);
        let open = world.message(2, a);
        world.done();
        let mut last = world.start;
        for size in 1..=100 {
            last = world.commit(vec![world.sized(a, inbox, 1, &[], size)]);
            if size == 50 {
                world.views.close(closed.name);
                closed.gate.closed.store(true, Ordering::SeqCst);
            }
        }
        world.views.settle(last).unwrap();
        assert!(
            closed.gate.late.load(Ordering::SeqCst) <= 1,
            "at most the item then on its way"
        );
        assert_eq!(closed.faults(), [], "a closed view is told no fault");
        let size = |stored: &Message| stored.size().get();
        let arrived = open.records(&mut Presence::Absent, size);
        assert_eq!(
            arrived.last().and_then(|(_, stored)| *stored),
            Some(100),
            "the other view ends at the last commit"
        );
    }

    /// How many more times each statement of `after` ran than in `before`.
    fn more(
        before: &BTreeMap<&'static str, u64>,
        after: &BTreeMap<&'static str, u64>,
        statement: &str,
    ) -> u64 {
        let of = |counts: &BTreeMap<&'static str, u64>| counts.get(statement).copied();
        of(after)
            .unwrap_or(0)
            .saturating_sub(of(before).unwrap_or(0))
    }

    /// How many more times a message list was listed in `after` than in `before`.
    fn listings(before: &BTreeMap<&'static str, u64>, after: &BTreeMap<&'static str, u64>) -> u64 {
        [
            "ListMessagesAscending",
            "ListMessagesDescending",
            "ListMessagesHavingAscending",
            "ListMessagesHavingDescending",
            "ListMessagesLackingAscending",
            "ListMessagesLackingDescending",
        ]
        .into_iter()
        .map(|statement| more(before, after, statement))
        .sum()
    }

    #[test]
    fn a_change_reads_only_the_changed_rows() {
        use KnownKeyword::Seen;
        let world = world();
        let [inbox] = world.mailboxes("m");
        let ids: [Id<Message>; 2000] = world.messages("x");
        // One message in a thousand is seen.
        let puts = (0_usize..)
            .zip(&ids)
            .map(|(index, &id)| {
                let seen: &[KnownKeyword] = if index % 1000 == 999 { &[Seen] } else { &[] };
                world.put(id, inbox, 1, seen)
            })
            .collect();
        let _: Seq = world.commit(puts);
        let plain = world.plain(1, inbox);
        let seen = world.list(2, inbox, Some(has(Seen)), Direction::Ascending);
        world.done();
        assert_eq!(plain.list(), ids, "every message");
        let mut held = Vec::new();
        drop(seen.follow(&mut held));
        assert_eq!(held, [ids[999], ids[1999]], "one in a thousand");

        let before = world.views.statements();
        world.settled(vec![world.put(ids[1500], inbox, 1, &[Seen])]);
        let after = world.views.statements();
        assert_eq!(listings(&before, &after), 0, "no list is listed again");
        assert_eq!(
            more(&before, &after, "MatchingMessagesAscending"),
            1,
            "the plain list asks once"
        );
        assert_eq!(
            more(&before, &after, "MatchingMessagesHavingAscending"),
            1,
            "and the other once"
        );
        let compared = more(&before, &after, "MessagePrecedesAscending");
        assert!(
            compared <= 13,
            "11 halvings of 1,999 rows and 2 of 2: {compared}"
        );
        drop(seen.follow(&mut held));
        assert_eq!(held, [ids[999], ids[1500], ids[1999]], "one more is seen");
    }

    /// A sync that fills one mailbox is no work for the list of another.
    #[test]
    fn many_messages_of_another_mailbox_list_nothing_again() {
        let world = world();
        let [inbox, other] = world.mailboxes("m");
        let ids: [Id<Message>; 300] = world.messages("x");
        let [own] = world.messages("y");
        let put = |which: &[Id<Message>], mailbox: Id<Mailbox>| -> Vec<Operation> {
            which
                .iter()
                .map(|&id| world.put(id, mailbox, 1, &[]))
                .collect()
        };
        let _: Seq = world.commit(put(&[own], inbox));
        let watch = world.plain(1, inbox);
        world.done();
        let mut held = Vec::new();
        drop(watch.follow(&mut held));

        let before = world.views.statements();
        world.settled(put(&ids, other));
        let after = world.views.statements();
        assert!(ids.len() > VIEW_PLACE_MOST, "more than a list places");
        assert_eq!(listings(&before, &after), 0, "the list is not run again");
        assert_eq!(
            more(&before, &after, "MatchingMessagesAscending"),
            1,
            "it asks once which of them are its own"
        );
        assert_eq!(
            more(&before, &after, "MessagePrecedesAscending"),
            0,
            "and places none"
        );
        assert_eq!(watch.follow(&mut held), [], "nothing is sent");

        // As many as a list places, then one more.
        let (most, _) = ids.split_at(VIEW_PLACE_MOST);
        world.settled(put(most, inbox));
        let placed = world.views.statements();
        assert_eq!(listings(&after, &placed), 0, "as many are placed");
        world.settled(put(&ids[..=VIEW_PLACE_MOST], other));
        let over = world.views.statements();
        assert_eq!(listings(&placed, &over), 0, "the last of them was not here");
        world.settled(put(&ids[..=VIEW_PLACE_MOST], inbox));
        let last = world.views.statements();
        assert_eq!(listings(&over, &last), 1, "one more runs the query once");
        drop(watch.follow(&mut held));
        assert_eq!(held.len(), VIEW_PLACE_MOST + 2, "all of them and the first");
    }

    /// Where a change puts a message.
    #[derive(Clone, Copy)]
    enum To {
        /// In the list's mailbox, received at this second.
        At(u8),
        /// In another mailbox.
        Elsewhere,
        /// Nowhere.
        Destroyed,
    }

    /// One change to a list of at most five messages, named by their position in the array.
    struct Case {
        what: &'static str,
        /// The messages filed before, each with its second.
        before: &'static [(usize, u8)],
        change: &'static [(usize, To)],
        after: &'static [usize],
        kinds: &'static [&'static str],
    }

    /// A row that stays is moved, never removed and inserted again.
    #[test]
    fn one_message_in_several_places() {
        use To::{At, Destroyed, Elsewhere};
        const FOUR: &[(usize, u8)] = &[(0, 10), (1, 20), (2, 30), (3, 40)];
        let cases = [
            Case {
                what: "one enters",
                before: FOUR,
                change: &[(4, At(25))],
                after: &[0, 1, 4, 2, 3],
                kinds: &["Inserted"],
            },
            Case {
                what: "one goes to another mailbox",
                before: FOUR,
                change: &[(1, Elsewhere)],
                after: &[0, 2, 3],
                kinds: &["Removed"],
            },
            Case {
                what: "one is destroyed",
                before: FOUR,
                change: &[(2, Destroyed)],
                after: &[0, 1, 3],
                kinds: &["Removed"],
            },
            Case {
                what: "one stays in place",
                before: FOUR,
                change: &[(1, At(21))],
                after: &[0, 1, 2, 3],
                kinds: &["Changed"],
            },
            Case {
                what: "one moves up",
                before: FOUR,
                change: &[(3, At(15))],
                after: &[0, 3, 1, 2],
                kinds: &["Moved", "Changed"],
            },
            Case {
                what: "one moves down",
                before: FOUR,
                change: &[(0, At(35))],
                after: &[1, 2, 0, 3],
                kinds: &["Moved", "Changed"],
            },
            Case {
                what: "two enter one gap",
                before: &[(0, 10), (3, 40)],
                change: &[(1, At(30)), (2, At(20))],
                after: &[0, 2, 1, 3],
                kinds: &["Inserted"],
            },
            Case {
                what: "two exchange places in one gap",
                before: FOUR,
                change: &[(1, At(30)), (2, At(20))],
                after: &[0, 2, 1, 3],
                kinds: &["Moved", "Changed"],
            },
            Case {
                what: "three rotate in one gap",
                before: &[(0, 10), (1, 20), (2, 30), (3, 40), (4, 50)],
                change: &[(1, At(21)), (2, At(31)), (3, At(15))],
                after: &[0, 3, 1, 2, 4],
                kinds: &["Moved", "Changed"],
            },
            Case {
                what: "every row changes",
                before: FOUR,
                change: &[(0, At(30)), (1, At(40)), (2, At(10)), (3, At(20))],
                after: &[2, 3, 0, 1],
                kinds: &["Moved", "Changed"],
            },
            Case {
                what: "one enters, one leaves and two exchange places",
                before: FOUR,
                change: &[(0, Elsewhere), (1, At(30)), (2, At(20)), (4, At(50))],
                after: &[2, 1, 3, 4],
                kinds: &["Removed", "Moved", "Inserted", "Changed"],
            },
            Case {
                what: "the last goes first",
                before: FOUR,
                change: &[(3, At(1))],
                after: &[3, 0, 1, 2],
                kinds: &["Moved", "Changed"],
            },
            Case {
                what: "the first goes last",
                before: FOUR,
                change: &[(0, At(59))],
                after: &[1, 2, 3, 0],
                kinds: &["Moved", "Changed"],
            },
        ];
        let world = world();
        for (raw, case) in (1..).zip(&cases) {
            let what = case.what;
            let [inbox, other] = world.mailboxes(&format!("m{raw}-"));
            let ids: [Id<Message>; 5] = world.messages(&format!("x{raw}-"));
            let puts = case
                .before
                .iter()
                .map(|&(which, second)| world.put(ids[which], inbox, second, &[]))
                .collect();
            let _: Seq = world.commit(puts);
            let watch = world.plain(raw, inbox);
            world.done();
            let mut held = Vec::new();
            drop(watch.follow(&mut held));
            let change = case
                .change
                .iter()
                .map(|&(which, to)| match to {
                    At(second) => world.put(ids[which], inbox, second, &[]),
                    Elsewhere => world.put(ids[which], other, 1, &[]),
                    Destroyed => Operation::DestroyMessage(ids[which]),
                })
                .collect();
            world.settled(change);
            let diffs = watch.follow(&mut held);
            let kinds: Vec<&str> = diffs
                .iter()
                .map(|diff| match diff {
                    ListDiff::Removed(_) => "Removed",
                    ListDiff::Moved(_) => "Moved",
                    ListDiff::Inserted(_) => "Inserted",
                    ListDiff::Changed(_) => "Changed",
                    ListDiff::Reset(_) => "Reset",
                })
                .collect();
            let after: Vec<Id<Message>> = case.after.iter().map(|&which| ids[which]).collect();
            assert_eq!(held, after, "{what}: {diffs:?}");
            assert_eq!(kinds, case.kinds, "{what}: {diffs:?}");
        }
    }

    #[test]
    fn a_stalled_thread_takes_one_coalesced_change() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let ids: [Id<Message>; 50] = world.messages("x");
        let watch = world.plain(1, inbox);
        world.done();
        let before = world.views.statements();
        let stalled = world.views.stall();
        let mut last = world.start;
        for id in ids {
            last = world.commit(vec![world.put(id, inbox, 1, &[])]);
        }
        drop(stalled);
        world.views.settle(last).unwrap();
        let after = world.views.statements();
        assert_eq!(watch.list(), ids, "every message");
        assert_eq!(more(&before, &after, "BeginRead"), 1, "one snapshot");
        assert_eq!(
            more(&before, &after, "MatchingMessagesAscending"),
            1,
            "and one question about the fifty"
        );
        assert_eq!(listings(&before, &after), 0, "and no listing");
    }

    #[test]
    fn with_no_view_open_a_commit_reads_nothing() {
        let world = world();
        let [inbox] = world.mailboxes("m");
        let [a] = world.messages("x");
        let watch = world.plain(1, inbox);
        world.views.close(watch.name);
        world.done();
        let before = world.views.statements();
        let mut last = world.start;
        for size in 1..=100 {
            last = world.commit(vec![world.sized(a, inbox, 1, &[], size)]);
        }
        world.views.settle(last).unwrap();
        assert_eq!(world.views.statements(), before, "no statement ran");
    }

    /// With every value a reset, nobody knows which rows changed: every row that stays is named.
    #[test]
    fn a_reset_of_the_slot_names_every_row_that_stays() {
        let world = world_with(TestOptions {
            publish_resets: true,
            ..TestOptions::default()
        });
        let [inbox] = world.mailboxes("m");
        let [a, b, c] = world.messages("x");
        let _: Seq = world.commit(vec![
            world.put(a, inbox, 1, &[]),
            world.put(b, inbox, 2, &[]),
        ]);
        let watch = world.plain(1, inbox);
        world.done();
        let mut held = Vec::new();
        drop(watch.follow(&mut held));
        world.settled(vec![world.put(c, inbox, 3, &[])]);
        let diffs = watch.follow(&mut held);
        match diffs.as_slice() {
            [ListDiff::Inserted(_), ListDiff::Changed(run)] => {
                assert_eq!((run.at().get(), run.count().get()), (0, 2), "a and b");
            }
            _ => panic!("one insertion, then the rows that stay: {diffs:?}"),
        }
        assert_eq!(held, [a, b, c], "the list");
    }
}
