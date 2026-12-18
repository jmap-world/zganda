// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Committing a batch: what each operation records, what the store refuses, and what a batch may
//! do in any order.

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::BTreeSet;

    use tempfile::TempDir;
    use zganda_domain::address::EmailAddress;
    use zganda_domain::change::{ChangeSet, ChangeSetParts, Changes};
    use zganda_domain::entity::Correspondents;
    use zganda_domain::entity::{
        Account, AccountParts, Attachments, Envelope, EnvelopeParts, Header, Identity,
        IdentityParts, Mailbox, MailboxParts, Message, MessageMailboxes, MessageParts, Removal,
        Subscription as MailboxSubscription, Thread, ThreadParts,
    };
    use zganda_domain::id::Id;
    use zganda_domain::kind::Entity;
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::{MessageSize, SortOrder};
    use zganda_domain::server_ref::ServerRef;
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::{AccountName, DisplayName, MailboxName, Preview};
    use zganda_store::{
        AssignList, Batch, Committed, Operation, Published, Refusal, Seq, Store, StoreError,
        Subscription, Synced, Writer,
    };

    /// A store with one account put, its writer and its subscription, with nothing left to
    /// take.
    struct Fixture {
        _directory: TempDir,
        store: Store,
        writer: Writer,
        subscription: Subscription,
        account: Id<Account>,
        /// The number of the last commit the subscriber was told of.
        taken: Cell<Option<Seq>>,
    }

    fn fixture() -> Fixture {
        let directory = tempfile::tempdir().unwrap();
        let (store, _opened) = Store::open(directory.path()).unwrap();
        let writer = store.writer();
        let subscription = store.subscribe();
        let account = writer.assign_account().unwrap();
        let fixture = Fixture {
            _directory: directory,
            store,
            writer,
            subscription,
            account,
            taken: Cell::new(None),
        };
        drop(fixture.commit(vec![Operation::PutAccount(account_of(account, "a"))]));
        fixture.drain();
        fixture
    }

    impl Fixture {
        /// What the subscriber takes, noting the last commit it covers.
        fn take(&self) -> Option<Published> {
            let published = self.subscription.take();
            if let Some(
                Published::Changes {
                    from: _,
                    to,
                    changes: _,
                }
                | Published::Reset { at: to },
            ) = &published
            {
                self.taken.set(Some(*to));
            }
            published
        }

        /// Takes whatever the subscriber has not taken yet.
        fn drain(&self) {
            drop(self.take());
        }

        /// The identifiers of `names` in the fixture's account.
        fn ids<K: Synced>(&self, names: &[&str]) -> Vec<Id<K>> {
            self.ids_in(self.account, names)
        }

        /// The identifiers of `names` in `account`.
        fn ids_in<K: Synced>(&self, account: Id<Account>, names: &[&str]) -> Vec<Id<K>> {
            let references = names
                .iter()
                .map(|name| ServerRef::from_bytes(name.as_bytes()).unwrap())
                .collect();
            self.writer
                .assign(account, &AssignList::new(references).unwrap())
                .unwrap()
        }

        /// The identifier of `name` in the fixture's account.
        fn id<K: Synced>(&self, name: &str) -> Id<K> {
            self.ids(&[name]).pop().unwrap()
        }

        /// Commits `operations`, which must be accepted.
        fn commit(&self, operations: Vec<Operation>) -> Committed {
            self.try_commit(operations).unwrap()
        }

        fn try_commit(&self, operations: Vec<Operation>) -> Result<Committed, StoreError> {
            self.writer.commit(batch_of(operations))
        }

        /// Commits `operations` and asserts that the commit changed `expected`, and that the
        /// subscriber is told so, or told nothing when nothing changed.
        fn commit_changes(&self, operations: Vec<Operation>, expected: &ChangeSet) -> Committed {
            let committed = self.commit(operations);
            assert_eq!(committed.changes, *expected, "the commit's change set");
            let from = self.taken.get().and_then(Seq::next).unwrap();
            let published = self.take();
            if *expected == ChangeSet::default() {
                assert_eq!(published, None, "nothing is published");
            } else {
                assert_eq!(
                    published,
                    Some(Published::Changes {
                        from,
                        to: committed.seq,
                        changes: Box::new(expected.clone()),
                    }),
                    "what the subscriber takes"
                );
            }
            committed
        }

        /// Commits `operations`, asserts that they are refused with `index` and `reason`, and
        /// that nothing was published.
        fn refused(&self, operations: Vec<Operation>, index: Option<u16>, reason: Refusal) {
            assert_eq!(
                self.try_commit(operations),
                Err(StoreError::BatchRefused { index, reason }),
                "the refusal"
            );
            assert_eq!(self.take(), None, "nothing is published");
        }

        /// Asserts that putting `operations` again changes nothing and publishes nothing.
        fn unchanged(&self, operations: Vec<Operation>) {
            drop(self.commit_changes(operations, &ChangeSet::default()));
        }

        /// Asserts that every entity `puts` holds is stored with that value.
        fn holds(&self, puts: Vec<Operation>) {
            let mut reader = self.store.reader().unwrap().unwrap();
            let snapshot = reader.snapshot().unwrap();
            for put in puts {
                match put {
                    Operation::PutAccount(account) => {
                        assert_eq!(snapshot.get(account.id()), Ok(Some(account)), "an account");
                    }
                    Operation::PutMailbox(mailbox) => {
                        assert_eq!(snapshot.get(mailbox.id()), Ok(Some(mailbox)), "a mailbox");
                    }
                    Operation::PutThread(thread) => {
                        assert_eq!(snapshot.get(thread.id()), Ok(Some(thread)), "a thread");
                    }
                    Operation::PutMessage(message) => {
                        assert_eq!(snapshot.get(message.id()), Ok(Some(*message)), "a message");
                    }
                    Operation::PutIdentity(identity) => {
                        assert_eq!(
                            snapshot.get(identity.id()),
                            Ok(Some(identity)),
                            "an identity"
                        );
                    }
                    Operation::DestroyAccount(_)
                    | Operation::DestroyMailbox(_)
                    | Operation::DestroyThread(_)
                    | Operation::DestroyMessage(_)
                    | Operation::DestroyIdentity(_) => unreachable!("only puts are read back"),
                }
            }
        }
    }

    /// The batch of `operations`, with no cursor.
    fn batch_of(operations: Vec<Operation>) -> Batch {
        Batch::new(operations, Vec::new()).unwrap()
    }

    fn account_of(id: Id<Account>, name: &str) -> Account {
        Account::new(AccountParts {
            id,
            name: AccountName::typed(name).unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap()
    }

    fn mailbox_of(
        id: Id<Mailbox>,
        account: Id<Account>,
        parent: Option<Id<Mailbox>>,
        name: &str,
    ) -> Mailbox {
        Mailbox::new(MailboxParts {
            id,
            account,
            parent,
            name: MailboxName::typed(name).unwrap(),
            role: None,
            sort_order: SortOrder::new(0),
            rights: MailboxRights::empty(),
            subscription: MailboxSubscription::Unsubscribed,
        })
        .unwrap()
    }

    fn thread_of(id: Id<Thread>, account: Id<Account>) -> Thread {
        Thread::new(ThreadParts { id, account })
    }

    fn message_of(
        id: Id<Message>,
        account: Id<Account>,
        thread: Id<Thread>,
        mailboxes: &[Id<Mailbox>],
        size: u64,
    ) -> Message {
        let (first, rest) = mailboxes.split_first().unwrap();
        let mut filed = MessageMailboxes::new(*first);
        for mailbox in rest {
            let _: bool = filed.insert(*mailbox);
        }
        Message::new(MessageParts {
            id,
            account,
            thread,
            mailboxes: filed,
            keywords: BTreeSet::new(),
            size: MessageSize::new(size),
            received_at: "1970-01-01T00:00:00Z".parse().unwrap(),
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

    fn identity_of(id: Id<Identity>, account: Id<Account>, name: Option<&str>) -> Identity {
        Identity::new(IdentityParts {
            id,
            account,
            name: name.map(|text| DisplayName::typed(text).unwrap()),
            address: EmailAddress::typed("me@example.com").unwrap(),
            reply_to: Correspondents::new(Vec::new()).unwrap(),
            bcc: Correspondents::new(Vec::new()).unwrap(),
            removal: Removal::Refused,
        })
    }

    fn put_mailbox(mailbox: Mailbox) -> Operation {
        Operation::PutMailbox(mailbox)
    }

    fn put_message(message: Message) -> Operation {
        Operation::PutMessage(Box::new(message))
    }

    /// The changes of one kind.
    fn changes<K: Entity>(created: &[Id<K>], updated: &[Id<K>], destroyed: &[Id<K>]) -> Changes<K> {
        let set = |ids: &[Id<K>]| ids.iter().copied().collect();
        Changes::new(set(created), set(updated), set(destroyed)).unwrap()
    }

    fn change_set(parts: ChangeSetParts) -> ChangeSet {
        ChangeSet::new(parts)
    }

    /// An identifier the store has not assigned.
    fn unassigned<K>() -> Id<K> {
        Id::from_raw(999_999).unwrap()
    }

    mod account {
        use super::*;

        #[test]
        fn created() {
            let fixture = fixture();
            let other = fixture.writer.assign_account().unwrap();
            drop(fixture.commit_changes(
                vec![Operation::PutAccount(account_of(other, "b"))],
                &change_set(ChangeSetParts {
                    accounts: changes(&[other], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn updated() {
            let fixture = fixture();
            drop(fixture.commit_changes(
                vec![Operation::PutAccount(account_of(
                    fixture.account,
                    "renamed",
                ))],
                &change_set(ChangeSetParts {
                    accounts: changes(&[], &[fixture.account], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn unchanged_is_not_published() {
            let fixture = fixture();
            fixture.unchanged(vec![Operation::PutAccount(account_of(
                fixture.account,
                "a",
            ))]);
        }

        #[test]
        fn destroyed() {
            let fixture = fixture();
            let other = fixture.writer.assign_account().unwrap();
            drop(fixture.commit(vec![Operation::PutAccount(account_of(other, "b"))]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![Operation::DestroyAccount(other)],
                &change_set(ChangeSetParts {
                    accounts: changes(&[], &[], &[other]),
                    ..ChangeSetParts::default()
                }),
            ));
        }
    }

    mod mailbox {
        use super::*;

        #[test]
        fn created() {
            let fixture = fixture();
            let id = fixture.id("m");
            drop(fixture.commit_changes(
                vec![put_mailbox(mailbox_of(id, fixture.account, None, "m"))],
                &change_set(ChangeSetParts {
                    mailboxes: changes(&[id], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn updated() {
            let fixture = fixture();
            let id = fixture.id("m");
            drop(fixture.commit(vec![put_mailbox(mailbox_of(
                id,
                fixture.account,
                None,
                "m",
            ))]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![put_mailbox(mailbox_of(
                    id,
                    fixture.account,
                    None,
                    "renamed",
                ))],
                &change_set(ChangeSetParts {
                    mailboxes: changes(&[], &[id], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn unchanged_is_not_published() {
            let fixture = fixture();
            let id = fixture.id("m");
            drop(fixture.commit(vec![put_mailbox(mailbox_of(
                id,
                fixture.account,
                None,
                "m",
            ))]));
            fixture.drain();
            fixture.unchanged(vec![put_mailbox(mailbox_of(
                id,
                fixture.account,
                None,
                "m",
            ))]);
        }

        #[test]
        fn destroyed() {
            let fixture = fixture();
            let id = fixture.id("m");
            drop(fixture.commit(vec![put_mailbox(mailbox_of(
                id,
                fixture.account,
                None,
                "m",
            ))]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![Operation::DestroyMailbox(id)],
                &change_set(ChangeSetParts {
                    mailboxes: changes(&[], &[], &[id]),
                    ..ChangeSetParts::default()
                }),
            ));
        }
    }

    mod thread {
        use super::*;

        #[test]
        fn created() {
            let fixture = fixture();
            let id = fixture.id("t");
            drop(fixture.commit_changes(
                vec![Operation::PutThread(thread_of(id, fixture.account))],
                &change_set(ChangeSetParts {
                    threads: changes(&[id], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        // A thread holds no field that could change, so a thread is updated only when a
        // message joins or leaves it.
        #[test]
        fn updated() {
            let fixture = fixture();
            let thread = fixture.id("t");
            let mailbox = fixture.id("m");
            let message = fixture.id("e");
            drop(fixture.commit(vec![
                Operation::PutThread(thread_of(thread, fixture.account)),
                put_mailbox(mailbox_of(mailbox, fixture.account, None, "m")),
            ]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![put_message(message_of(
                    message,
                    fixture.account,
                    thread,
                    &[mailbox],
                    0,
                ))],
                &change_set(ChangeSetParts {
                    messages: changes(&[message], &[], &[]),
                    threads: changes(&[], &[thread], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn unchanged_is_not_published() {
            let fixture = fixture();
            let id = fixture.id("t");
            drop(fixture.commit(vec![Operation::PutThread(thread_of(id, fixture.account))]));
            fixture.drain();
            fixture.unchanged(vec![Operation::PutThread(thread_of(id, fixture.account))]);
        }

        #[test]
        fn destroyed() {
            let fixture = fixture();
            let id = fixture.id("t");
            drop(fixture.commit(vec![Operation::PutThread(thread_of(id, fixture.account))]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![Operation::DestroyThread(id)],
                &change_set(ChangeSetParts {
                    threads: changes(&[], &[], &[id]),
                    ..ChangeSetParts::default()
                }),
            ));
        }
    }

    mod message {
        use super::*;

        /// A fixture with a thread and a mailbox put, and the identifiers of the thread, the
        /// mailbox and a message not yet put.
        fn with_places() -> (Fixture, Id<Thread>, Id<Mailbox>, Id<Message>) {
            let fixture = fixture();
            let thread = fixture.id("t");
            let mailbox = fixture.id("m");
            let message = fixture.id("e");
            drop(fixture.commit(vec![
                Operation::PutThread(thread_of(thread, fixture.account)),
                put_mailbox(mailbox_of(mailbox, fixture.account, None, "m")),
            ]));
            fixture.drain();
            (fixture, thread, mailbox, message)
        }

        #[test]
        fn created() {
            let (fixture, thread, mailbox, message) = with_places();
            drop(fixture.commit_changes(
                vec![put_message(message_of(
                    message,
                    fixture.account,
                    thread,
                    &[mailbox],
                    0,
                ))],
                &change_set(ChangeSetParts {
                    messages: changes(&[message], &[], &[]),
                    threads: changes(&[], &[thread], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn updated() {
            let (fixture, thread, mailbox, message) = with_places();
            drop(fixture.commit(vec![put_message(message_of(
                message,
                fixture.account,
                thread,
                &[mailbox],
                0,
            ))]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![put_message(message_of(
                    message,
                    fixture.account,
                    thread,
                    &[mailbox],
                    1,
                ))],
                &change_set(ChangeSetParts {
                    messages: changes(&[], &[message], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn unchanged_is_not_published() {
            let (fixture, thread, mailbox, message) = with_places();
            let put = || put_message(message_of(message, fixture.account, thread, &[mailbox], 0));
            drop(fixture.commit(vec![put()]));
            fixture.drain();
            fixture.unchanged(vec![put()]);
        }

        #[test]
        fn destroyed() {
            let (fixture, thread, mailbox, message) = with_places();
            drop(fixture.commit(vec![put_message(message_of(
                message,
                fixture.account,
                thread,
                &[mailbox],
                0,
            ))]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![Operation::DestroyMessage(message)],
                &change_set(ChangeSetParts {
                    messages: changes(&[], &[], &[message]),
                    threads: changes(&[], &[thread], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }
    }

    mod identity {
        use super::*;

        #[test]
        fn created() {
            let fixture = fixture();
            let id = fixture.id("i");
            drop(fixture.commit_changes(
                vec![Operation::PutIdentity(identity_of(
                    id,
                    fixture.account,
                    None,
                ))],
                &change_set(ChangeSetParts {
                    identities: changes(&[id], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn updated() {
            let fixture = fixture();
            let id = fixture.id("i");
            drop(fixture.commit(vec![Operation::PutIdentity(identity_of(
                id,
                fixture.account,
                None,
            ))]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![Operation::PutIdentity(identity_of(
                    id,
                    fixture.account,
                    Some("me"),
                ))],
                &change_set(ChangeSetParts {
                    identities: changes(&[], &[id], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn unchanged_is_not_published() {
            let fixture = fixture();
            let id = fixture.id("i");
            drop(fixture.commit(vec![Operation::PutIdentity(identity_of(
                id,
                fixture.account,
                None,
            ))]));
            fixture.drain();
            fixture.unchanged(vec![Operation::PutIdentity(identity_of(
                id,
                fixture.account,
                None,
            ))]);
        }

        #[test]
        fn destroyed() {
            let fixture = fixture();
            let id = fixture.id("i");
            drop(fixture.commit(vec![Operation::PutIdentity(identity_of(
                id,
                fixture.account,
                None,
            ))]));
            fixture.drain();
            drop(fixture.commit_changes(
                vec![Operation::DestroyIdentity(id)],
                &change_set(ChangeSetParts {
                    identities: changes(&[], &[], &[id]),
                    ..ChangeSetParts::default()
                }),
            ));
        }
    }

    #[test]
    fn the_commit_number_grows_by_one() {
        let fixture = fixture();
        let mailbox = fixture.id("m");
        let first = fixture.commit(vec![put_mailbox(mailbox_of(
            mailbox,
            fixture.account,
            None,
            "m",
        ))]);
        fixture.drain();
        let empty = fixture.commit(Vec::new());
        assert_eq!(first.seq.next(), Some(empty.seq), "an empty batch");
        fixture.refused(
            vec![put_mailbox(mailbox_of(
                unassigned(),
                fixture.account,
                None,
                "x",
            ))],
            Some(0),
            Refusal::NeverAssigned,
        );
        let after = fixture.commit(Vec::new());
        assert_eq!(
            empty.seq.next(),
            Some(after.seq),
            "a refused batch took no number"
        );
    }

    #[test]
    fn a_thread_is_updated_when_a_message_joins_leaves_or_moves() {
        let fixture = fixture();
        let [one, two]: [Id<Thread>; 2] = fixture.ids(&["t1", "t2"]).try_into().unwrap();
        let mailbox = fixture.id("m");
        let message = fixture.id("e");
        let account = fixture.account;
        drop(fixture.commit(vec![
            Operation::PutThread(thread_of(one, account)),
            Operation::PutThread(thread_of(two, account)),
            put_mailbox(mailbox_of(mailbox, account, None, "m")),
        ]));
        fixture.drain();

        drop(fixture.commit_changes(
            vec![put_message(message_of(
                message,
                account,
                one,
                &[mailbox],
                0,
            ))],
            &change_set(ChangeSetParts {
                messages: changes(&[message], &[], &[]),
                threads: changes(&[], &[one], &[]),
                ..ChangeSetParts::default()
            }),
        ));
        drop(fixture.commit_changes(
            vec![put_message(message_of(
                message,
                account,
                two,
                &[mailbox],
                0,
            ))],
            &change_set(ChangeSetParts {
                messages: changes(&[], &[message], &[]),
                threads: changes(&[], &[one, two], &[]),
                ..ChangeSetParts::default()
            }),
        ));
        drop(fixture.commit_changes(
            vec![put_message(message_of(
                message,
                account,
                two,
                &[mailbox],
                1,
            ))],
            &change_set(ChangeSetParts {
                messages: changes(&[], &[message], &[]),
                ..ChangeSetParts::default()
            }),
        ));
        drop(fixture.commit_changes(
            vec![Operation::DestroyMessage(message)],
            &change_set(ChangeSetParts {
                messages: changes(&[], &[], &[message]),
                threads: changes(&[], &[two], &[]),
                ..ChangeSetParts::default()
            }),
        ));
    }

    #[test]
    fn a_thread_without_a_row_is_not_recorded() {
        let fixture = fixture();
        let thread = fixture.id("t");
        let mailbox = fixture.id("m");
        let message = fixture.id("e");
        let account = fixture.account;
        drop(fixture.commit_changes(
            vec![
                put_mailbox(mailbox_of(mailbox, account, None, "m")),
                put_message(message_of(message, account, thread, &[mailbox], 0)),
            ],
            &change_set(ChangeSetParts {
                mailboxes: changes(&[mailbox], &[], &[]),
                messages: changes(&[message], &[], &[]),
                ..ChangeSetParts::default()
            }),
        ));
    }

    #[test]
    fn a_thread_created_with_its_message_is_only_created() {
        let fixture = fixture();
        let thread = fixture.id("t");
        let mailbox = fixture.id("m");
        let message = fixture.id("e");
        let account = fixture.account;
        drop(fixture.commit_changes(
            vec![
                put_message(message_of(message, account, thread, &[mailbox], 0)),
                Operation::PutThread(thread_of(thread, account)),
                put_mailbox(mailbox_of(mailbox, account, None, "m")),
            ],
            &change_set(ChangeSetParts {
                mailboxes: changes(&[mailbox], &[], &[]),
                messages: changes(&[message], &[], &[]),
                threads: changes(&[thread], &[], &[]),
                ..ChangeSetParts::default()
            }),
        ));
    }

    mod refused {
        use super::*;

        #[test]
        fn a_put_of_an_identifier_never_assigned() {
            let fixture = fixture();
            let mailbox = fixture.id("m");
            let account = fixture.account;
            let before = fixture.commit(vec![put_mailbox(mailbox_of(mailbox, account, None, "m"))]);
            fixture.drain();
            for never in [unassigned(), Id::from_raw(u64::MAX).unwrap()] {
                fixture.refused(
                    vec![
                        put_mailbox(mailbox_of(mailbox, account, None, "renamed")),
                        put_mailbox(mailbox_of(never, account, None, "x")),
                    ],
                    Some(1),
                    Refusal::NeverAssigned,
                );
            }
            fixture.refused(
                vec![Operation::PutAccount(account_of(unassigned(), "x"))],
                Some(0),
                Refusal::NeverAssigned,
            );
            fixture.refused(
                vec![Operation::PutThread(thread_of(
                    Id::from_raw(u64::MAX).unwrap(),
                    account,
                ))],
                Some(0),
                Refusal::NeverAssigned,
            );
            let after = fixture.commit(vec![put_mailbox(mailbox_of(mailbox, account, None, "m"))]);
            assert_eq!(
                after.changes,
                ChangeSet::default(),
                "the mailbox is as it was"
            );
            assert_eq!(before.seq.next(), Some(after.seq), "no number was taken");
        }

        #[test]
        fn of_a_destroyed_one() {
            let fixture = fixture();
            let mailbox = fixture.id("m");
            let account = fixture.account;
            drop(fixture.commit(vec![put_mailbox(mailbox_of(mailbox, account, None, "m"))]));
            drop(fixture.commit(vec![Operation::DestroyMailbox(mailbox)]));
            fixture.drain();
            fixture.refused(
                vec![put_mailbox(mailbox_of(mailbox, account, None, "m"))],
                Some(0),
                Refusal::NeverAssigned,
            );
        }

        #[test]
        fn of_another_accounts() {
            let fixture = fixture();
            let other = fixture.writer.assign_account().unwrap();
            drop(fixture.commit(vec![Operation::PutAccount(account_of(other, "b"))]));
            let theirs: Id<Mailbox> = fixture.ids_in(other, &["m"]).pop().unwrap();
            let ours: Id<Mailbox> = fixture.id("m");
            fixture.drain();
            fixture.refused(
                vec![
                    put_mailbox(mailbox_of(ours, fixture.account, None, "m")),
                    put_mailbox(mailbox_of(theirs, fixture.account, None, "m")),
                ],
                Some(1),
                Refusal::OtherAccount,
            );
            fixture.refused(
                vec![Operation::PutThread(thread_of(fixture.id("t"), other))],
                Some(0),
                Refusal::OtherAccount,
            );
            drop(fixture.commit_changes(
                vec![put_mailbox(mailbox_of(ours, fixture.account, None, "m"))],
                &change_set(ChangeSetParts {
                    mailboxes: changes(&[ours], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn a_message_in_another_accounts_mailbox() {
            let fixture = fixture();
            let other = fixture.writer.assign_account().unwrap();
            drop(fixture.commit(vec![Operation::PutAccount(account_of(other, "b"))]));
            let theirs: Id<Mailbox> = fixture.ids_in(other, &["m"]).pop().unwrap();
            drop(fixture.commit(vec![put_mailbox(mailbox_of(theirs, other, None, "m"))]));
            let thread = fixture.id("t");
            let message = fixture.id("e");
            fixture.drain();
            fixture.refused(
                vec![put_message(message_of(
                    message,
                    fixture.account,
                    thread,
                    &[theirs],
                    0,
                ))],
                None,
                Refusal::NamesUnassigned,
            );
        }

        #[test]
        fn a_parent_never_assigned() {
            let fixture = fixture();
            let mailbox = fixture.id("m");
            fixture.refused(
                vec![put_mailbox(mailbox_of(
                    mailbox,
                    fixture.account,
                    Some(unassigned()),
                    "m",
                ))],
                None,
                Refusal::NamesUnassigned,
            );
            drop(fixture.commit_changes(
                vec![put_mailbox(mailbox_of(mailbox, fixture.account, None, "m"))],
                &change_set(ChangeSetParts {
                    mailboxes: changes(&[mailbox], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn a_mailbox_still_holding_a_message() {
            let fixture = fixture();
            let mailbox = fixture.id("m");
            let thread = fixture.id("t");
            let message = fixture.id("e");
            let account = fixture.account;
            let puts = || {
                vec![
                    put_mailbox(mailbox_of(mailbox, account, None, "m")),
                    put_message(message_of(message, account, thread, &[mailbox], 0)),
                ]
            };
            drop(fixture.commit(puts()));
            fixture.drain();
            fixture.refused(
                vec![
                    Operation::PutThread(thread_of(thread, account)),
                    Operation::DestroyMailbox(mailbox),
                ],
                Some(1),
                Refusal::StillNamed,
            );
            fixture.holds(puts());
        }

        #[test]
        fn a_mailbox_with_a_child() {
            let fixture = fixture();
            let [parent, child]: [Id<Mailbox>; 2] = fixture.ids(&["p", "c"]).try_into().unwrap();
            let account = fixture.account;
            let puts = || {
                vec![
                    put_mailbox(mailbox_of(parent, account, None, "p")),
                    put_mailbox(mailbox_of(child, account, Some(parent), "c")),
                ]
            };
            drop(fixture.commit(puts()));
            fixture.drain();
            fixture.refused(
                vec![Operation::DestroyMailbox(parent)],
                Some(0),
                Refusal::StillNamed,
            );
            fixture.holds(puts());
        }

        #[test]
        fn a_thread_with_a_message() {
            let fixture = fixture();
            let mailbox = fixture.id("m");
            let thread = fixture.id("t");
            let message = fixture.id("e");
            let account = fixture.account;
            let puts = || {
                vec![
                    Operation::PutThread(thread_of(thread, account)),
                    put_mailbox(mailbox_of(mailbox, account, None, "m")),
                    put_message(message_of(message, account, thread, &[mailbox], 0)),
                ]
            };
            drop(fixture.commit(puts()));
            fixture.drain();
            fixture.refused(
                vec![Operation::DestroyThread(thread)],
                Some(0),
                Refusal::StillNamed,
            );
            fixture.holds(puts());
        }

        #[test]
        fn an_account_with_a_mailbox() {
            let fixture = fixture();
            let mailbox = fixture.id("m");
            let account = fixture.account;
            let puts = || {
                vec![
                    Operation::PutAccount(account_of(account, "a")),
                    put_mailbox(mailbox_of(mailbox, account, None, "m")),
                ]
            };
            drop(fixture.commit(puts()));
            fixture.drain();
            fixture.refused(
                vec![Operation::DestroyAccount(account)],
                Some(0),
                Refusal::StillNamed,
            );
            fixture.holds(puts());
        }

        #[test]
        fn a_mailbox_that_is_its_own_grandparent() {
            let fixture = fixture();
            let [one, two, three, four]: [Id<Mailbox>; 4] =
                fixture.ids(&["1", "2", "3", "4"]).try_into().unwrap();
            let account = fixture.account;
            let puts = || {
                vec![
                    put_mailbox(mailbox_of(one, account, None, "1")),
                    put_mailbox(mailbox_of(two, account, Some(one), "2")),
                ]
            };
            drop(fixture.commit(puts()));
            fixture.drain();

            // Across two batches: the second closes the cycle.
            fixture.refused(
                vec![
                    put_mailbox(mailbox_of(three, account, None, "3")),
                    put_mailbox(mailbox_of(one, account, Some(two), "1")),
                ],
                Some(1),
                Refusal::ParentCycle,
            );
            fixture.holds(puts());

            // Within one batch.
            fixture.refused(
                vec![
                    put_mailbox(mailbox_of(three, account, Some(four), "3")),
                    put_mailbox(mailbox_of(four, account, Some(three), "4")),
                ],
                Some(0),
                Refusal::ParentCycle,
            );
            drop(fixture.commit_changes(
                vec![
                    put_mailbox(mailbox_of(three, account, Some(four), "3")),
                    put_mailbox(mailbox_of(four, account, None, "4")),
                ],
                &change_set(ChangeSetParts {
                    mailboxes: changes(&[three, four], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }
    }

    mod allowed {
        use super::*;

        #[test]
        fn a_child_before_its_parent() {
            let fixture = fixture();
            let [parent, child]: [Id<Mailbox>; 2] = fixture.ids(&["p", "c"]).try_into().unwrap();
            let account = fixture.account;
            drop(fixture.commit_changes(
                vec![
                    put_mailbox(mailbox_of(child, account, Some(parent), "c")),
                    put_mailbox(mailbox_of(parent, account, None, "p")),
                ],
                &change_set(ChangeSetParts {
                    mailboxes: changes(&[parent, child], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn a_parent_that_never_arrives() {
            let fixture = fixture();
            let [parent, child]: [Id<Mailbox>; 2] = fixture.ids(&["p", "c"]).try_into().unwrap();
            drop(fixture.commit_changes(
                vec![put_mailbox(mailbox_of(
                    child,
                    fixture.account,
                    Some(parent),
                    "c",
                ))],
                &change_set(ChangeSetParts {
                    mailboxes: changes(&[child], &[], &[]),
                    ..ChangeSetParts::default()
                }),
            ));
        }

        #[test]
        fn a_message_moved_and_its_old_mailbox_destroyed_in_either_order() {
            for move_first in [true, false] {
                let fixture = fixture();
                let [old, new]: [Id<Mailbox>; 2] = fixture.ids(&["old", "new"]).try_into().unwrap();
                let thread = fixture.id("t");
                let message = fixture.id("e");
                let account = fixture.account;
                drop(fixture.commit(vec![
                    put_mailbox(mailbox_of(old, account, None, "old")),
                    put_mailbox(mailbox_of(new, account, None, "new")),
                    put_message(message_of(message, account, thread, &[old], 0)),
                ]));
                fixture.drain();
                let moved = put_message(message_of(message, account, thread, &[new], 0));
                let destroyed = Operation::DestroyMailbox(old);
                let operations = if move_first {
                    vec![moved, destroyed]
                } else {
                    vec![destroyed, moved]
                };
                drop(fixture.commit_changes(
                    operations,
                    &change_set(ChangeSetParts {
                        mailboxes: changes(&[], &[], &[old]),
                        messages: changes(&[], &[message], &[]),
                        ..ChangeSetParts::default()
                    }),
                ));
            }
        }

        #[test]
        fn destroying_what_was_assigned_and_never_put_records_nothing() {
            let fixture = fixture();
            let other = fixture.writer.assign_account().unwrap();
            fixture.unchanged(vec![
                Operation::DestroyMailbox(fixture.id("m")),
                Operation::DestroyThread(fixture.id("t")),
                Operation::DestroyMessage(fixture.id("e")),
                Operation::DestroyIdentity(fixture.id("i")),
                Operation::DestroyAccount(other),
            ]);
        }

        #[test]
        fn destroying_what_is_gone_does_nothing() {
            let fixture = fixture();
            let mailbox = fixture.id("m");
            drop(fixture.commit(vec![put_mailbox(mailbox_of(
                mailbox,
                fixture.account,
                None,
                "m",
            ))]));
            drop(fixture.commit(vec![Operation::DestroyMailbox(mailbox)]));
            fixture.drain();
            fixture.unchanged(vec![
                Operation::DestroyMailbox(mailbox),
                Operation::DestroyMessage(unassigned()),
                Operation::DestroyThread(Id::from_raw(u64::MAX).unwrap()),
                Operation::DestroyAccount(unassigned()),
                Operation::DestroyIdentity(unassigned()),
            ]);
        }
    }
}
