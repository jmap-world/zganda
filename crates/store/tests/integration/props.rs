// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Properties of the store over generated scripts of assignments, batches and reopenings,
//! checked against the oracle, which reads the store only through its readers.

#[cfg(test)]
mod props {
    use std::collections::{BTreeMap, BTreeSet};

    use proptest::prelude::*;
    use zganda_domain::change::ChangeSet;
    use zganda_domain::cursor::{Cursor, CursorKey};
    use zganda_domain::entity::{Account, Identity, Mailbox, MessageMailboxes, Thread};
    use zganda_domain::id::Id;
    use zganda_domain::kind::Kind;
    use zganda_domain::server_ref::ServerRef;
    use zganda_store::{
        AssignList, Batch, Committed, Operation, Published, StoreError, Synced, Writer,
        counts_check,
    };
    use zganda_testkit::generators::batch::{
        Session, Step, account_with, identity_with, mailbox_with, message_with, script, thread_with,
    };
    use zganda_testkit::generators::entity::{account, identity, mailbox, message};
    use zganda_testkit::store_oracle::{State, difference};

    /// The longest script a property runs.
    const STEPS: usize = 40;

    /// The cases each property that reads every entity after each batch runs in the fast group.
    ///
    /// A case runs up to forty steps of a debug build of SQLite and reads every entity after each
    /// batch, which costs as much again. With a store that skips its flushes 256 cases take
    /// about 4 s on the host alone and twice that beside the store's other tests, past the fast
    /// group's limit per test; 32 keep a property under about a second on an idle host, leaving
    /// room for a loaded host or a slower CI runner. Without the `testing` feature, as in the
    /// mutation runs, every commit and close waits for the disk, and a case takes about 45 ms
    /// alone and several times as long beside other tests.
    const READING_CASES: u32 = cfg_select! {
        feature = "testing" => 32,
        _ => 4,
    };

    /// The cases each other property runs in the fast group.
    ///
    /// With a store that skips its flushes 256 cases take about 2 s on the host alone and twice
    /// that beside the store's other tests; 64 keep a property under about a second on an idle
    /// host, leaving room for a loaded host or a slower CI runner. Without the `testing` feature
    /// every commit and close waits for the disk, and a case takes 25 to 45 ms alone and several
    /// times as long beside other tests.
    const OTHER_CASES: u32 = cfg_select! {
        feature = "testing" => 64,
        _ => 16,
    };

    /// What one step did.
    enum Done {
        Assigned,
        Committed(Box<Commit>),
        Reopened,
    }

    /// A batch, the states before and after it where they were read, and the store's answer.
    struct Commit {
        batch: Batch,
        states: Option<(State, State)>,
        answer: Result<Committed, StoreError>,
    }

    impl Commit {
        /// The states before and after the batch.
        fn states(&self) -> &(State, State) {
            self.states
                .as_ref()
                .expect("the property asked for the states around each batch")
        }
    }

    /// Whether a run reads the whole state before and after each batch.
    #[derive(Clone, Copy)]
    enum Read {
        AroundEachBatch,
        Nothing,
    }

    impl Done {
        /// The commit, when the step was one the store accepted.
        fn accepted(&self) -> Option<(&Commit, &Committed)> {
            match self {
                Self::Committed(commit) => {
                    commit.answer.as_ref().ok().map(|done| (&**commit, done))
                }
                Self::Assigned | Self::Reopened => None,
            }
        }
    }

    /// Runs `step` on `session`, committing a batch between two reads of the state when `read`
    /// asks for them. The state after the last batch, when given as `previous`, stands for the
    /// state before this one: neither an assignment nor a reopening changes an entity or a
    /// cursor, and a property that compares the two states fails if one did.
    fn perform(session: &mut Session, step: &Step, read: Read, previous: Option<State>) -> Done {
        match step {
            Step::Assign {
                kind,
                account,
                slots,
            } => {
                drop(session.assign(*kind, *account, slots).unwrap());
                Done::Assigned
            }
            Step::Commit(intents, cursors) => {
                let batch = session.batch(intents, cursors);
                let before = match read {
                    Read::AroundEachBatch => Some(previous.unwrap_or_else(|| session.read())),
                    Read::Nothing => None,
                };
                let answer = session.store().writer().commit(batch.clone());
                let states = before.map(|earlier| (earlier, session.read()));
                Done::Committed(Box::new(Commit {
                    batch,
                    states,
                    answer,
                }))
            }
            Step::Reopen => {
                session.reopen();
                Done::Reopened
            }
        }
    }

    /// A session on a new store that never waits for the disk: the properties check what is
    /// stored, not what survives a power failure.
    fn session() -> Session {
        Session::opened_with(tempfile::tempdir().unwrap(), Box::new(crate::support::open))
    }

    /// Runs `script` on a new session, reading what `read` asks for, and calling `check` after
    /// each step.
    fn run(
        script: &[Step],
        read: Read,
        mut check: impl FnMut(&mut Session, &Done) -> Result<(), TestCaseError>,
    ) -> Result<(), TestCaseError> {
        let mut session = session();
        let mut previous = None;
        for step in script {
            let given = if matches!(step, Step::Commit(_, _)) {
                previous.take()
            } else {
                None
            };
            let done = perform(&mut session, step, read, given);
            check(&mut session, &done)?;
            if let Done::Committed(commit) = done {
                previous = commit.states.map(|(_, after)| after);
            }
        }
        Ok(())
    }

    /// The kind and number of the identifier each destroy of `batch` names.
    fn destroys(batch: &Batch) -> Vec<(Kind, u64)> {
        batch
            .operations()
            .iter()
            .filter(|operation| match operation {
                Operation::DestroyAccount(_)
                | Operation::DestroyMailbox(_)
                | Operation::DestroyThread(_)
                | Operation::DestroyMessage(_)
                | Operation::DestroyIdentity(_) => true,
                Operation::PutAccount(_)
                | Operation::PutMailbox(_)
                | Operation::PutThread(_)
                | Operation::PutMessage(_)
                | Operation::PutIdentity(_) => false,
            })
            .map(Operation::names)
            .collect()
    }

    /// Whether `mailbox` is among its own ancestors in `mailboxes`.
    fn own_ancestor(mailboxes: &BTreeMap<Id<Mailbox>, Mailbox>, mailbox: &Mailbox) -> bool {
        let mut seen = BTreeSet::new();
        let mut next = mailbox.parent();
        while let Some(parent) = next {
            if parent == mailbox.id() {
                return true;
            }
            if !seen.insert(parent) {
                // A cycle above the mailbox that does not pass through it.
                return false;
            }
            next = mailboxes.get(&parent).and_then(Mailbox::parent);
        }
        false
    }

    /// The identifiers assigned and not destroyed since, each with the account it was
    /// assigned in, kept from a session's record of assignments and the batches committed.
    #[derive(Default)]
    struct Live {
        ids: BTreeMap<(Kind, u64), Id<Account>>,
        /// How many of the session's assignments are counted.
        counted: usize,
    }

    impl Live {
        /// Counts the assignments the session made since the last call.
        fn count(&mut self, session: &Session) {
            for assigned in &session.assigned()[self.counted..] {
                let _: Option<Id<Account>> = self
                    .ids
                    .insert((assigned.kind, assigned.id), assigned.account);
            }
            self.counted = session.assigned().len();
        }

        /// Asserts that `id` of `kind` is assigned in `account`.
        fn holds(&self, kind: Kind, id: u64, account: Id<Account>) -> Result<(), TestCaseError> {
            prop_assert_eq!(
                self.ids.get(&(kind, id)),
                Some(&account),
                "{} {} is assigned in account {} and not destroyed",
                kind,
                id,
                account.get()
            );
            Ok(())
        }
    }

    fn number<K>(id: Id<K>) -> u64 {
        id.get().get()
    }

    /// Asserts the invariants of `state` against the identifiers `live`.
    fn invariants(state: &State, live: &Live) -> Result<(), TestCaseError> {
        for id in state.accounts.keys() {
            live.holds(Kind::Account, number(*id), *id)?;
        }
        for mailbox in state.mailboxes.values() {
            let account = mailbox.account();
            live.holds(Kind::Account, number(account), account)?;
            live.holds(Kind::Mailbox, number(mailbox.id()), account)?;
            if let Some(parent) = mailbox.parent() {
                live.holds(Kind::Mailbox, number(parent), account)?;
            }
            prop_assert!(
                !own_ancestor(&state.mailboxes, mailbox),
                "mailbox {} is its own ancestor",
                mailbox.id().get()
            );
        }
        for (thread, _) in state.threads.values() {
            let account = thread.account();
            live.holds(Kind::Account, number(account), account)?;
            live.holds(Kind::Thread, number(thread.id()), account)?;
        }
        for message in state.messages.values() {
            let account = message.account();
            live.holds(Kind::Account, number(account), account)?;
            live.holds(Kind::Message, number(message.id()), account)?;
            live.holds(Kind::Thread, number(message.thread()), account)?;
            for mailbox in message.mailboxes() {
                live.holds(Kind::Mailbox, number(*mailbox), account)?;
            }
        }
        for identity in state.identities.values() {
            let account = identity.account();
            live.holds(Kind::Account, number(account), account)?;
            live.holds(Kind::Identity, number(identity.id()), account)?;
        }
        Ok(())
    }

    /// `earlier` followed by `later`, which must combine.
    fn then(earlier: &ChangeSet, later: &ChangeSet) -> Result<ChangeSet, TestCaseError> {
        earlier
            .then(later)
            .map_err(|problems| TestCaseError::fail(format!("{problems:?}")))
    }

    /// The identifier of `name` in `account`.
    fn assigned<K: Synced>(writer: &Writer, account: Id<Account>, name: &[u8]) -> Id<K> {
        let list = AssignList::new(vec![ServerRef::from_bytes(name).unwrap()]).unwrap();
        writer.assign(account, &list).unwrap()[0]
    }

    proptest! {
        // The slow group's count replaces this one.
        #![proptest_config(ProptestConfig::with_cases(READING_CASES))]

        /// After every step the kept counts of mailboxes and keywords are the counts of the
        /// message rows: none differs, none is missing and no row is kept for nothing. A kept
        /// row below one cannot exist, since the table refuses it.
        #[test]
        fn the_counts_are_real(script in script(STEPS)) {
            run(&script, Read::Nothing, |session, _| {
                let reader = session.store().reader().unwrap().unwrap();
                prop_assert_eq!(
                    counts_check(&reader),
                    Vec::<(i64, i64, i64, i64)>::new(),
                    "(mailbox, keyword, kept, real)"
                );
                Ok(())
            })?;
        }

        #[test]
        fn the_change_set_is_the_difference(script in script(STEPS)) {
            run(&script, Read::AroundEachBatch, |_, done| {
                if let Some((commit, committed)) = done.accepted() {
                    let (before, after) = commit.states();
                    prop_assert_eq!(after.seq, committed.seq, "the state read is the commit's");
                    prop_assert_eq!(&committed.changes, &difference(before, after));
                }
                Ok(())
            })?;
        }

        #[test]
        fn a_refused_batch_changes_nothing(script in script(STEPS)) {
            run(&script, Read::AroundEachBatch, |_, done| {
                if let Done::Committed(commit) = done
                    && let Err(error) = &commit.answer
                {
                    prop_assert!(
                        matches!(error, StoreError::BatchRefused { index: _, reason: _ }),
                        "only a refusal: {}",
                        error
                    );
                    let (before, after) = commit.states();
                    prop_assert_eq!(before, after);
                }
                Ok(())
            })?;
        }

        #[test]
        fn invariants_hold_after_any_script(script in script(STEPS)) {
            let mut live = Live::default();
            run(&script, Read::Nothing, |session, done| {
                live.count(session);
                if let Some((commit, _)) = done.accepted() {
                    for destroyed in destroys(&commit.batch) {
                        let _: Option<Id<Account>> = live.ids.remove(&destroyed);
                    }
                }
                // Only an accepted batch changes what is stored; a reopening must not.
                if done.accepted().is_some() || matches!(done, Done::Reopened) {
                    invariants(&session.read(), &live)?;
                }
                Ok(())
            })?;
        }

    }

    proptest! {
        // The slow group's count replaces this one.
        #![proptest_config(ProptestConfig::with_cases(OTHER_CASES))]

        #[test]
        fn published_ranges_are_contiguous_and_combine(script in script(STEPS)) {
            let mut scripted = session();
            let mut latest = scripted.read().seq;
            // The last commit the subscriber was told of, or the store's number when it opened.
            let mut told = latest;
            let mut committed_total = ChangeSet::default();
            let mut taken_total = ChangeSet::default();
            for step in &script {
                let done = perform(&mut scripted, step, Read::Nothing, None);
                if let Some((_, committed)) = done.accepted() {
                    prop_assert_eq!(Some(committed.seq), latest.next(), "one more");
                    committed_total = then(&committed_total, &committed.changes)?;
                    latest = committed.seq;
                }
                if matches!(done, Done::Reopened) {
                    told = latest;
                }
                match scripted.store().subscribe().take() {
                    None => {}
                    Some(Published::Changes { from, to, changes }) => {
                        prop_assert_eq!(Some(from), told.next(), "no gap");
                        prop_assert_eq!(to, latest, "up to the last commit");
                        taken_total = then(&taken_total, &changes)?;
                        told = to;
                    }
                    // A script's change sets name a few identifiers, far below the bound past
                    // which the store publishes a reset.
                    Some(Published::Reset { at }) => {
                        return Err(TestCaseError::fail(format!("a reset at {at}")));
                    }
                }
                prop_assert_eq!(&taken_total, &committed_total, "what was taken combines");
            }
        }

        #[test]
        fn a_cursor_reads_back_the_last_committed_one(script in script(STEPS)) {
            let mut written: BTreeMap<CursorKey, Cursor> = BTreeMap::new();
            run(&script, Read::Nothing, |session, done| {
                if let Some((commit, _)) = done.accepted() {
                    for (key, value) in commit.batch.cursors() {
                        drop(written.insert(key.clone(), value.clone()));
                    }
                }
                prop_assert_eq!(&session.cursors(), &written);
                Ok(())
            })?;
        }

        #[test]
        fn assign_is_stable_and_never_reuses(script in script(STEPS)) {
            let mut owners: BTreeMap<(Kind, u64), (Id<Account>, Vec<u8>)> = BTreeMap::new();
            let mut ids: BTreeMap<(Kind, Id<Account>, Vec<u8>), u64> = BTreeMap::new();
            let mut destroyed: BTreeSet<(Kind, u64)> = BTreeSet::new();
            let mut counted = 0;
            run(&script, Read::Nothing, |session, done| {
                for assigned in &session.assigned()[counted..] {
                    let key = (assigned.kind, assigned.id);
                    let owner = (assigned.account, assigned.reference.clone());
                    // An account has no reference, so each account identifier is returned once.
                    let fresh = assigned.kind == Kind::Account;
                    match owners.get(&key) {
                        Some(_) if fresh => {
                            prop_assert!(false, "account {} is returned again", assigned.id);
                        }
                        Some(earlier) => {
                            prop_assert_eq!(earlier, &owner, "{} {} has one owner", key.0, key.1);
                        }
                        None => {}
                    }
                    let reference = (assigned.kind, assigned.account, assigned.reference.clone());
                    if let Some(earlier) = ids.get(&reference) {
                        if destroyed.contains(&(assigned.kind, *earlier)) {
                            prop_assert_ne!(*earlier, assigned.id, "a destroyed identifier");
                        } else {
                            prop_assert_eq!(*earlier, assigned.id, "the same identifier");
                        }
                    }
                    drop(owners.insert(key, owner));
                    let _: Option<u64> = ids.insert(reference, assigned.id);
                }
                counted = session.assigned().len();
                if let Some((commit, _)) = done.accepted() {
                    destroyed.extend(destroys(&commit.batch));
                }
                Ok(())
            })?;
        }

        #[test]
        fn put_then_get_is_the_value(
            any_account in account(),
            any_mailbox in mailbox(),
            any_message in message(),
            any_identity in identity(),
        ) {
            let fresh = session();
            let writer = fresh.store().writer();
            let account_id = writer.assign_account().unwrap();
            let account = account_with(&any_account, account_id);
            let parent = any_mailbox
                .parent()
                .map(|_| assigned::<Mailbox>(&writer, account_id, b"parent"));
            let mailbox = mailbox_with(
                &any_mailbox,
                assigned(&writer, account_id, b"mailbox"),
                account_id,
                parent,
            );
            let thread = thread_with(assigned(&writer, account_id, b"thread"), account_id);
            let filed: BTreeSet<Id<Mailbox>> = (0..any_message.mailboxes().len().get())
                .map(|index| assigned(&writer, account_id, format!("filed {index}").as_bytes()))
                .collect();
            let message = message_with(
                &any_message,
                assigned(&writer, account_id, b"message"),
                account_id,
                thread.id(),
                MessageMailboxes::try_from_set(filed).unwrap(),
            );
            let identity = identity_with(
                &any_identity,
                assigned(&writer, account_id, b"identity"),
                account_id,
            );
            let batch = Batch::new(
                vec![
                    Operation::PutAccount(account.clone()),
                    Operation::PutMailbox(mailbox.clone()),
                    Operation::PutThread(thread.clone()),
                    Operation::PutMessage(Box::new(message.clone())),
                    Operation::PutIdentity(identity.clone()),
                ],
                Vec::new(),
            )
            .unwrap();
            drop(writer.commit(batch).unwrap());

            let mut reader = fresh.store().reader().unwrap().unwrap();
            let snapshot = reader.snapshot().unwrap();
            prop_assert_eq!(snapshot.get(account.id()).unwrap(), Some(account));
            prop_assert_eq!(snapshot.get(mailbox.id()).unwrap(), Some(mailbox));
            prop_assert_eq!(snapshot.get::<Thread>(thread.id()).unwrap(), Some(thread));
            prop_assert_eq!(snapshot.get(message.id()).unwrap(), Some(message));
            prop_assert_eq!(snapshot.get::<Identity>(identity.id()).unwrap(), Some(identity));
        }
    }
}
