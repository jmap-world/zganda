// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Reading committed states through readers and their snapshots.

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;
    use std::sync::{Arc, Barrier, BarrierWaitResult};
    use std::thread;

    use tempfile::TempDir;
    use zganda_domain::address::EmailAddress;
    use zganda_domain::cursor::{Cursor, CursorKey, CursorScope};
    use zganda_domain::entity::{
        Account, AccountParts, Attachments, Correspondents, Envelope, EnvelopeParts, Header,
        Identity, IdentityParts, Mailbox, MailboxParts, Message, MessageMailboxes, MessageParts,
        Removal, Subscription, Thread, ThreadParts,
    };
    use zganda_domain::id::Id;
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::{MessageSize, SortOrder};
    use zganda_domain::server_ref::ServerRef;
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::{AccountName, MailboxName, Preview};
    use zganda_store::bounds::{JOURNAL_SIZE_LIMIT, READ_MOST, READERS_MOST};
    use zganda_store::{
        AssignList, Batch, DatabaseClass, IdList, Operation, Reader, Seq, Store, StoreError,
        Synced, Writer,
    };

    /// A new store in a temporary directory, with an account put, and the account.
    struct Fixture {
        directory: TempDir,
        store: Store,
        writer: Writer,
        account: Id<Account>,
    }

    fn fixture() -> Fixture {
        let (directory, store) = crate::support::empty_store();
        let writer = store.writer();
        let account = writer.assign_account().unwrap();
        let _: Seq = commit(
            &writer,
            vec![Operation::PutAccount(account_of(account, "a"))],
        );
        Fixture {
            directory,
            store,
            writer,
            account,
        }
    }

    impl Fixture {
        /// The identifiers of `names` in the fixture's account.
        fn ids<K: Synced>(&self, names: &[&str]) -> Vec<Id<K>> {
            let references = names.iter().map(|name| reference(name)).collect();
            self.writer
                .assign(self.account, &AssignList::new(references).unwrap())
                .unwrap()
        }

        fn id<K: Synced>(&self, name: &str) -> Id<K> {
            self.ids(&[name]).pop().unwrap()
        }

        fn reader(&self) -> Reader {
            self.store.reader().unwrap().unwrap()
        }

        fn commit(&self, operations: Vec<Operation>) -> Seq {
            commit(&self.writer, operations)
        }
    }

    /// Commits `operations`, which must be accepted, and returns the commit's number.
    fn commit(writer: &Writer, operations: Vec<Operation>) -> Seq {
        writer
            .commit(Batch::new(operations, Vec::new()).unwrap())
            .unwrap()
            .seq
    }

    fn reference<K>(name: &str) -> ServerRef<K> {
        ServerRef::from_bytes(name.as_bytes()).unwrap()
    }

    fn account_of(id: Id<Account>, name: &str) -> Account {
        Account::new(AccountParts {
            id,
            name: AccountName::typed(name).unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap()
    }

    fn mailbox_of(id: Id<Mailbox>, account: Id<Account>, name: &str) -> Mailbox {
        Mailbox::new(MailboxParts {
            id,
            account,
            parent: None,
            name: MailboxName::typed(name).unwrap(),
            role: None,
            sort_order: SortOrder::new(0),
            rights: MailboxRights::empty(),
            subscription: Subscription::Unsubscribed,
        })
        .unwrap()
    }

    fn message_of(
        id: Id<Message>,
        account: Id<Account>,
        thread: Id<Thread>,
        mailbox: Id<Mailbox>,
    ) -> Message {
        Message::new(MessageParts {
            id,
            account,
            thread,
            mailboxes: MessageMailboxes::new(mailbox),
            keywords: BTreeSet::new(),
            size: MessageSize::new(u64::MAX),
            received_at: "2026-01-02T03:04:05.000000006Z".parse().unwrap(),
            attachments: Attachments::Absent,
            preview: Preview::typed("").unwrap(),
            envelope: Envelope::new(EnvelopeParts {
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
            }),
        })
        .unwrap()
    }

    fn identity_of(id: Id<Identity>, account: Id<Account>) -> Identity {
        Identity::new(IdentityParts {
            id,
            account,
            name: None,
            address: EmailAddress::typed("me@example.com").unwrap(),
            reply_to: Correspondents::new(Vec::new()).unwrap(),
            bcc: Correspondents::new(Vec::new()).unwrap(),
            removal: Removal::Refused,
        })
    }

    /// The largest identifier, which SQLite cannot hold.
    fn largest<K>() -> Id<K> {
        Id::from_raw(u64::MAX).unwrap()
    }

    fn key(account: Id<Account>, scope: &str) -> CursorKey {
        CursorKey::new(
            account,
            Service::MailStore,
            CursorScope::from_bytes(scope.as_bytes()).unwrap(),
        )
    }

    #[test]
    fn a_snapshot_names_the_commits_it_holds() {
        let fixture = fixture();
        let mailbox = fixture.id("m");
        let account = fixture.account;
        let first = fixture.commit(vec![Operation::PutMailbox(mailbox_of(
            mailbox, account, "one",
        ))]);
        let mut reader = fixture.reader();
        assert_eq!(reader.snapshot().unwrap().seq(), first, "before");

        let held = reader.snapshot().unwrap();
        let second = fixture.commit(vec![Operation::PutMailbox(mailbox_of(
            mailbox, account, "two",
        ))]);
        assert_eq!(held.seq(), first, "a snapshot keeps its number");
        assert_eq!(
            held.get(mailbox),
            Ok(Some(mailbox_of(mailbox, account, "one"))),
            "and its state"
        );
        drop(held);

        let after = reader.snapshot().unwrap();
        assert_eq!(after.seq(), second, "after");
        assert_eq!(
            after.get(mailbox),
            Ok(Some(mailbox_of(mailbox, account, "two"))),
            "the new state"
        );
    }

    #[test]
    fn every_kind_reads_back_what_was_put() {
        let fixture = fixture();
        let account = fixture.account;
        let mailbox = mailbox_of(fixture.id("m"), account, "Inbox");
        let thread = Thread::new(ThreadParts {
            id: fixture.id("t"),
            account,
        });
        let message = message_of(fixture.id("e"), account, thread.id(), mailbox.id());
        let identity = identity_of(fixture.id("i"), account);
        let _: Seq = fixture.commit(vec![
            Operation::PutMailbox(mailbox.clone()),
            Operation::PutThread(thread.clone()),
            Operation::PutMessage(Box::new(message.clone())),
            Operation::PutIdentity(identity.clone()),
        ]);

        let mut reader = fixture.reader();
        let snapshot = reader.snapshot().unwrap();
        assert_eq!(
            snapshot.get(account),
            Ok(Some(account_of(account, "a"))),
            "account"
        );
        assert_eq!(snapshot.get(mailbox.id()), Ok(Some(mailbox)), "mailbox");
        assert_eq!(snapshot.get(thread.id()), Ok(Some(thread)), "thread");
        assert_eq!(snapshot.get(message.id()), Ok(Some(message)), "message");
        assert_eq!(snapshot.get(identity.id()), Ok(Some(identity)), "identity");
    }

    #[test]
    fn an_absent_identifier_is_none() {
        let fixture = fixture();
        let never: Id<Mailbox> = fixture.id("never put");
        let mut reader = fixture.reader();
        let snapshot = reader.snapshot().unwrap();
        assert_eq!(snapshot.get(never), Ok(None), "assigned, never put");
        assert_eq!(
            snapshot.get(Id::<Message>::from_raw(999_999).unwrap()),
            Ok(None),
            "never assigned"
        );
        assert_eq!(snapshot.get::<Account>(largest()), Ok(None), "account");
        assert_eq!(snapshot.get::<Mailbox>(largest()), Ok(None), "mailbox");
        assert_eq!(snapshot.get::<Thread>(largest()), Ok(None), "thread");
        assert_eq!(snapshot.get::<Message>(largest()), Ok(None), "message");
        assert_eq!(snapshot.get::<Identity>(largest()), Ok(None), "identity");
        assert_eq!(
            snapshot.get_many(&IdList::<Mailbox>::new(vec![largest()]).unwrap()),
            Ok(vec![Ok(None)]),
            "in a list"
        );
        assert_eq!(
            snapshot.server_ref_of::<Mailbox>(largest()),
            Ok(None),
            "no reference"
        );
        assert_eq!(
            snapshot.ids::<Mailbox>(Some(largest()), 10),
            Ok(Vec::new()),
            "no page"
        );
    }

    #[test]
    fn many_are_answered_in_order() {
        let fixture = fixture();
        let account = fixture.account;
        let names: Vec<String> = (0..READ_MOST).map(|n| format!("m{n}")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let ids: Vec<Id<Mailbox>> = fixture.ids(&refs);
        let absent = ids[200];
        let mailboxes: Vec<Mailbox> = ids
            .iter()
            .zip(&names)
            .map(|(&id, name)| mailbox_of(id, account, name))
            .collect();
        let _: Seq = fixture.commit(
            mailboxes
                .iter()
                .filter(|mailbox| mailbox.id() != absent)
                .cloned()
                .map(Operation::PutMailbox)
                .collect(),
        );

        // Asked in reverse, so that the order of the answers is the order asked and not the
        // order of the identifiers.
        let asked: Vec<Id<Mailbox>> = ids.iter().rev().copied().collect();
        let expected: Vec<Result<Option<Mailbox>, StoreError>> = mailboxes
            .iter()
            .rev()
            .map(|mailbox| Ok((mailbox.id() != absent).then(|| mailbox.clone())))
            .collect();
        let mut reader = fixture.reader();
        let snapshot = reader.snapshot().unwrap();
        let answers = snapshot.get_many(&IdList::new(asked).unwrap()).unwrap();
        assert_eq!(answers.len(), READ_MOST, "one answer for each");
        assert_eq!(answers, expected, "in the order asked");
    }

    #[test]
    fn a_repeated_identifier_is_answered_at_each_place() {
        let fixture = fixture();
        let account = fixture.account;
        let ids: Vec<Id<Mailbox>> = fixture.ids(&["x", "y"]);
        let (present, absent) = (ids[0], ids[1]);
        let _: Seq = fixture.commit(vec![Operation::PutMailbox(mailbox_of(
            present, account, "x",
        ))]);
        let mut reader = fixture.reader();
        let snapshot = reader.snapshot().unwrap();
        let answers = snapshot
            .get_many(&IdList::new(vec![present, absent, present, absent]).unwrap())
            .unwrap();
        let found = Ok(Some(mailbox_of(present, account, "x")));
        assert_eq!(
            answers,
            vec![found.clone(), Ok(None), found, Ok(None)],
            "each place has its answer"
        );
    }

    #[test]
    fn a_reference_finds_its_identifier_and_back() {
        let fixture = fixture();
        let message: Id<Message> = fixture.id("e-1");
        let mut reader = fixture.reader();
        let snapshot = reader.snapshot().unwrap();
        assert_eq!(
            snapshot.id_of(fixture.account, &reference::<Message>("e-1")),
            Ok(Some(message)),
            "the identifier"
        );
        assert_eq!(
            snapshot.server_ref_of(message),
            Ok(Some(reference("e-1"))),
            "the reference"
        );
    }

    #[test]
    fn a_reference_never_seen_is_none() {
        let fixture = fixture();
        let _: Id<Thread> = fixture.id("t-1");
        let other = fixture.writer.assign_account().unwrap();
        let mut reader = fixture.reader();
        let snapshot = reader.snapshot().unwrap();
        assert_eq!(
            snapshot.id_of(fixture.account, &reference::<Thread>("t-2")),
            Ok(None),
            "another reference"
        );
        assert_eq!(
            snapshot.id_of(other, &reference::<Thread>("t-1")),
            Ok(None),
            "another account"
        );
        assert_eq!(
            snapshot.id_of(fixture.account, &reference::<Mailbox>("t-1")),
            Ok(None),
            "another kind"
        );
        assert_eq!(
            snapshot.id_of(largest(), &reference::<Thread>("t-1")),
            Ok(None),
            "an account SQLite cannot hold"
        );
        assert_eq!(
            snapshot.server_ref_of(Id::<Thread>::from_raw(999_999).unwrap()),
            Ok(None),
            "an identifier never assigned"
        );
    }

    #[test]
    fn a_cursor_reads_back_the_last_committed() {
        let fixture = fixture();
        let email = key(fixture.account, "Email");
        let mut reader = fixture.reader();
        assert_eq!(
            reader.snapshot().unwrap().cursor(&email),
            Ok(None),
            "none yet"
        );
        for state in ["s1", "s2"] {
            let cursor = Cursor::from_bytes(state.as_bytes()).unwrap();
            let batch = Batch::new(Vec::new(), vec![(email.clone(), cursor.clone())]).unwrap();
            drop(fixture.writer.commit(batch).unwrap());
            assert_eq!(
                reader.snapshot().unwrap().cursor(&email),
                Ok(Some(cursor)),
                "{state}"
            );
        }
        let snapshot = reader.snapshot().unwrap();
        assert_eq!(
            snapshot.cursor(&key(fixture.account, "Mailbox")),
            Ok(None),
            "another scope"
        );
        assert_eq!(
            snapshot.cursor(&key(largest(), "Email")),
            Ok(None),
            "an account SQLite cannot hold"
        );
    }

    #[test]
    fn identifiers_come_in_pages() {
        let fixture = fixture();
        let names: Vec<String> = (0..10_u32).map(|n| format!("t{n}")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let ids: Vec<Id<Thread>> = fixture.ids(&refs);
        let account = fixture.account;
        let _: Seq = fixture.commit(
            ids.iter()
                .map(|&id| Operation::PutThread(Thread::new(ThreadParts { id, account })))
                .collect(),
        );
        // Assigned and never put: not listed.
        let _: Id<Thread> = fixture.id("unlisted");

        let mut reader = fixture.reader();
        let snapshot = reader.snapshot().unwrap();
        let mut pages = Vec::new();
        let mut after = None;
        loop {
            let page = snapshot.ids::<Thread>(after, 4).unwrap();
            pages.push(page.len());
            let Some(&last) = page.last() else {
                break;
            };
            after = Some(last);
        }
        assert_eq!(pages, [4, 4, 2, 0], "the pages");
        assert_eq!(
            snapshot.ids::<Thread>(None, u16::MAX),
            Ok(ids),
            "every one, ascending"
        );
        assert_eq!(
            snapshot.ids::<Thread>(None, 0),
            Ok(Vec::new()),
            "none asked"
        );
        assert_eq!(
            snapshot.ids::<Mailbox>(None, 4),
            Ok(Vec::new()),
            "another kind"
        );
    }

    #[test]
    fn the_fifth_reader_is_none_until_one_is_dropped() {
        let fixture = fixture();
        let mut readers: Vec<Reader> = core::iter::repeat_with(|| fixture.reader())
            .take(READERS_MOST)
            .collect();
        assert!(
            fixture.store.reader().unwrap().is_none(),
            "every place is taken"
        );
        drop(readers.pop());
        let mut fifth = fixture.store.reader().unwrap().unwrap();
        assert_eq!(
            fifth.snapshot().unwrap().get(fixture.account),
            Ok(Some(account_of(fixture.account, "a"))),
            "the freed place reads"
        );
    }

    #[test]
    fn a_reader_holds_no_transaction_between_calls() {
        let Fixture {
            directory,
            store,
            writer,
            account,
        } = fixture();
        let mailbox: Id<Mailbox> = writer
            .assign(account, &AssignList::new(vec![reference("m")]).unwrap())
            .unwrap()
            .pop()
            .unwrap();
        let mut reader = store.reader().unwrap().unwrap();
        drop(reader.snapshot().unwrap());
        for n in 0..2000_u32 {
            let name = if n % 2 == 0 { "even" } else { "odd" };
            let _: Seq = commit(
                &writer,
                vec![Operation::PutMailbox(mailbox_of(mailbox, account, name))],
            );
        }
        // This check is the real one: `close` tidies the log with a checkpoint, which reports
        // Busy when the log was not copied whole, and the log's length below says little alone.
        assert_eq!(store.close(), Ok(()), "the log is copied whole");
        let log = log_length(directory.path());
        assert!(
            log <= u64::try_from(JOURNAL_SIZE_LIMIT).unwrap(),
            "the log holds {log} bytes"
        );
        assert_eq!(
            reader.snapshot().unwrap().get(mailbox),
            Ok(Some(mailbox_of(mailbox, account, "odd"))),
            "the reader still reads after the store is closed"
        );
    }

    /// The length of the database's log file, 0 when there is none.
    fn log_length(directory: &Path) -> u64 {
        fs::metadata(directory.join("zganda.sqlite3-wal")).map_or(0, |metadata| metadata.len())
    }

    /// Opens a store on `directory` as soon as the other thread does, then puts an account and
    /// `batches` mailboxes, one batch each, and returns every entity committed. Every call
    /// answers a value or a typed error; an error is not a failure of the test.
    fn race(directory: &Path, side: &str, batches: u32, start: &Barrier) -> Vec<Operation> {
        let _: BarrierWaitResult = start.wait();
        let attempt = Store::open(directory);
        // No store sweeps the other's identifiers once both have opened. A side that was refused
        // still waits, so that the other is not left at the barrier.
        let _: BarrierWaitResult = start.wait();
        let (store, _opened) = match attempt {
            Ok(pair) => pair,
            Err(StoreError::Database {
                class: DatabaseClass::Busy,
                code: _,
            }) => return Vec::new(),
            Err(error) => panic!("neither side may fail but for Busy: {error:?}"),
        };
        let writer = store.writer();
        let mut committed = Vec::new();
        let Ok(account) = writer.assign_account() else {
            return committed;
        };
        let put_account = Operation::PutAccount(account_of(account, side));
        if writer
            .commit(Batch::new(vec![put_account.clone()], Vec::new()).unwrap())
            .is_err()
        {
            return committed;
        }
        committed.push(put_account);
        for n in 0..batches {
            let name = format!("{side}-{n}");
            let list = AssignList::new(vec![reference(&name)]).unwrap();
            let Ok(Some(mailbox)) = writer.assign(account, &list).map(|mut ids| ids.pop()) else {
                continue;
            };
            let put = Operation::PutMailbox(mailbox_of(mailbox, account, &name));
            if writer
                .commit(Batch::new(vec![put.clone()], Vec::new()).unwrap())
                .is_ok()
            {
                committed.push(put);
            }
        }
        drop(store.close());
        committed
    }

    #[test]
    fn two_stores_on_one_directory_stay_consistent() {
        let directory = tempfile::tempdir().unwrap();
        let start = Arc::new(Barrier::new(2));
        let spawn = |side: &'static str| {
            let path = directory.path().to_owned();
            let barrier = Arc::clone(&start);
            thread::spawn(move || race(&path, side, 200, &barrier))
        };
        // Both threads run before either is joined: each waits for the other at the barrier.
        let one = spawn("one");
        let two = spawn("two");
        let mut committed = one.join().unwrap();
        committed.extend(two.join().unwrap());
        assert!(!committed.is_empty(), "something committed");

        let (store, opened) = Store::open(directory.path()).unwrap();
        assert!(!opened.created, "one database");
        let mut reader = store.reader().unwrap().unwrap();
        let snapshot = reader.snapshot().unwrap();
        for operation in committed {
            match operation {
                Operation::PutAccount(account) => {
                    assert_eq!(snapshot.get(account.id()), Ok(Some(account)), "an account");
                }
                Operation::PutMailbox(mailbox) => {
                    assert_eq!(snapshot.get(mailbox.id()), Ok(Some(mailbox)), "a mailbox");
                }
                Operation::PutThread(_)
                | Operation::PutMessage(_)
                | Operation::PutIdentity(_)
                | Operation::DestroyAccount(_)
                | Operation::DestroyMailbox(_)
                | Operation::DestroyThread(_)
                | Operation::DestroyMessage(_)
                | Operation::DestroyIdentity(_) => unreachable!("only accounts and mailboxes"),
            }
        }
    }
}
