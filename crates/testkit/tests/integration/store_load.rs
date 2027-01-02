// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The loader: what it writes into a store, that it writes the same thing every time, and what the
//! views show of it.

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::mpsc;
    use std::time::Duration;

    use zganda_domain::cursor::{CursorKey, CursorScope};
    use zganda_domain::diff::AggregateDiff;
    use zganda_domain::entity::{Account, CorrespondentAddress, Header, Mailbox, Message};
    use zganda_domain::id::Id;
    use zganda_domain::number::Count;
    use zganda_domain::server_ref::ServerRef;
    use zganda_domain::service::Service;
    use zganda_domain::text::DisplayName;
    use zganda_domain::view::{AggregateDefinition, MessageFilter};
    use zganda_mailgen::{Corpus, Mix, thread as chain};
    use zganda_store::{Sink, Snapshot, Store, Stored, ViewFault};
    use zganda_testkit::generators::batch::write_empty_store;
    use zganda_testkit::store_load::{CURSOR_SCOPE, Filing, load};
    use zganda_testkit::store_oracle::{State, state};

    const SEED: u64 = 0x5EED_0021;

    /// The store in `path`, opened so that nothing it writes waits for the disk: these tests
    /// check what is loaded, not what survives a power failure.
    #[cfg(feature = "testing")]
    fn open(path: &Path) -> Store {
        let options = zganda_store::TestOptions {
            skip_flush: true,
            ..zganda_store::TestOptions::default()
        };
        Store::open_observed(path, options).unwrap().0
    }

    /// The store in `path`. Without the `testing` feature the store has no way to skip its
    /// flushes, so the tests are slower.
    #[cfg(not(feature = "testing"))]
    fn open(path: &Path) -> Store {
        Store::open(path).unwrap().0
    }

    /// A new, empty store in a temporary directory.
    fn empty_store() -> (tempfile::TempDir, Store) {
        let directory = tempfile::tempdir().unwrap();
        write_empty_store(directory.path());
        let store = open(directory.path());
        (directory, store)
    }

    /// Every identifier of kind `K` in `snapshot`.
    fn every_id<K: Stored>(snapshot: &Snapshot<'_>) -> Vec<Id<K>> {
        let mut ids = Vec::new();
        loop {
            let page = snapshot.ids::<K>(ids.last().copied(), 4_096).unwrap();
            if page.is_empty() {
                return ids;
            }
            ids.extend(page);
        }
    }

    /// The cursor key the loader writes, of the one account in `snapshot`.
    fn cursor_key(snapshot: &Snapshot<'_>) -> CursorKey {
        let accounts = every_id::<Account>(snapshot);
        assert_eq!(accounts.len(), 1, "one account");
        CursorKey::new(
            accounts[0],
            Service::MailStore,
            CursorScope::from_bytes(CURSOR_SCOPE).unwrap(),
        )
    }

    /// The identifier of message `index` of the corpus in `account`.
    fn message_id(snapshot: &Snapshot<'_>, account: Id<Account>, index: u64) -> Id<Message> {
        let reference = ServerRef::from_bytes(&index.to_be_bytes()).unwrap();
        snapshot.id_of(account, &reference).unwrap().unwrap()
    }

    #[test]
    fn messages_load_in_a_full_batch_and_a_part_of_one() {
        let (directory, store) = empty_store();
        let mix = Mix::default();
        let report = load(
            &store,
            directory.path(),
            SEED,
            &mix,
            Filing::AsGenerated,
            1_100,
        )
        .unwrap();
        assert_eq!(report.messages, 1_100, "the messages put");
        assert_eq!(report.batches, 2, "one batch for each thousand begun");
        assert!(
            report.database_octets > 0,
            "the database file is found and measured"
        );

        let mut reader = store.reader().unwrap().unwrap();
        let snapshot = reader.snapshot().unwrap();
        assert_eq!(
            every_id::<Message>(&snapshot).len(),
            1_100,
            "the messages stored"
        );
        assert_eq!(
            every_id::<Mailbox>(&snapshot).len(),
            6,
            "a mailbox for each role"
        );
        let key = cursor_key(&snapshot);
        assert_eq!(
            snapshot.cursor(&key).unwrap().unwrap().as_bytes(),
            1_099_u64.to_be_bytes(),
            "the cursor names the last message"
        );

        let account = key.account();
        let record = Corpus::new(SEED, mix.clone()).message(0).record;
        let first = snapshot
            .get(message_id(&snapshot, account, 0))
            .unwrap()
            .unwrap();
        let Header::Present(subject) = first.envelope().subject() else {
            panic!("message 0 has a subject");
        };
        assert_eq!(subject.as_str(), record.subject, "the subject");
        let Header::Present(from) = first.envelope().from() else {
            panic!("message 0 has a sender");
        };
        let sender = from.iter().next().unwrap();
        assert_eq!(
            sender.name().map(DisplayName::as_str),
            Some(record.from.name.as_str()),
            "the sender's name"
        );
        let CorrespondentAddress::Valid(address) = sender.address() else {
            panic!("the sender's address is valid");
        };
        assert_eq!(address.to_text(), record.from.email, "the sender's address");

        let mut replies = 0_u32;
        for index in 0..1_100 {
            let Some(&root) = chain::chain(SEED, &mix, index).last() else {
                continue;
            };
            replies += 1;
            let thread_of = |at| {
                snapshot
                    .get(message_id(&snapshot, account, at))
                    .unwrap()
                    .unwrap()
                    .thread()
            };
            assert_eq!(
                thread_of(index),
                thread_of(root),
                "message {index}'s thread"
            );
        }
        assert!(replies > 0, "some messages are replies");
    }

    /// Everything a reader sees of a store into which `messages` messages were loaded.
    fn loaded(messages: u64) -> State {
        let (directory, store) = empty_store();
        let report = load(
            &store,
            directory.path(),
            SEED,
            &Mix::default(),
            Filing::AsGenerated,
            messages,
        )
        .unwrap();
        assert!(
            report.database_octets > 0,
            "the database file is found and measured"
        );
        let mut reader = store.reader().unwrap().unwrap();
        let key = cursor_key(&reader.snapshot().unwrap());
        state(&mut reader, &[key])
    }

    /// Loads `messages` messages into each of two stores, which must then hold the same.
    fn two_loads_store_the_same(messages: u64) {
        let first = loaded(messages);
        assert_eq!(
            u64::try_from(first.messages.len()),
            Ok(messages),
            "the messages stored"
        );
        assert_eq!(first.cursors.len(), 1, "the cursor stored");
        assert!(first == loaded(messages), "a second load stores the same");
    }

    #[test]
    fn loading_is_deterministic() {
        two_loads_store_the_same(400);
    }

    mod slow {
        use super::two_loads_store_the_same;

        /// More than one batch, so that what the loader carries from a batch to the next is
        /// compared too. Two such loads, each read back in full, are too slow for the fast group.
        #[test]
        fn loading_several_batches_is_deterministic() {
            two_loads_store_the_same(2_500);
        }
    }

    /// The number a count shows, sent on as it changes. The channel has room for every commit of
    /// a load, so nothing is ever refused.
    struct Numbers(mpsc::SyncSender<Count>);

    impl Sink<AggregateDiff> for Numbers {
        fn offer(&mut self, item: AggregateDiff) -> Result<(), AggregateDiff> {
            let AggregateDiff::Reset(number) = item;
            self.0
                .try_send(number)
                .map_err(|_full| AggregateDiff::Reset(number))
        }

        fn ended(&mut self, fault: ViewFault) {
            panic!("a count ended: {fault:?}");
        }
    }

    /// The number of messages stored in each mailbox numbered 1 to `most`.
    fn counts(store: &Store, most: u64) -> Vec<Count> {
        let mut reader = store.reader().unwrap().unwrap();
        let snapshot = reader.snapshot().unwrap();
        let filed: Vec<Id<Mailbox>> = every_id::<Message>(&snapshot)
            .into_iter()
            .flat_map(|message| {
                let stored = snapshot.get(message).unwrap().unwrap();
                stored.mailboxes().iter().copied().collect::<Vec<_>>()
            })
            .collect();
        (1..=most)
            .map(|raw| {
                let here = filed.iter().filter(|mailbox| mailbox.get().get() == raw);
                Count::new(u64::try_from(here.count()).unwrap())
            })
            .collect()
    }

    #[test]
    fn one_mailbox_files_every_message_in_the_first() {
        let (directory, store) = empty_store();
        let report = load(
            &store,
            directory.path(),
            SEED,
            &Mix::default(),
            Filing::OneMailbox,
            300,
        )
        .unwrap();
        assert_eq!(
            report.largest_mailbox, 300,
            "the report names the one mailbox"
        );
        let stored = counts(&store, 6);
        assert_eq!(
            stored[0],
            Count::new(300),
            "the first mailbox holds them all"
        );
        assert!(
            stored[1..].iter().all(|number| number.get() == 0),
            "the others are empty: {stored:?}"
        );
    }

    #[test]
    fn as_generated_spreads_the_messages_over_the_mailboxes() {
        let (directory, store) = empty_store();
        let report = load(
            &store,
            directory.path(),
            SEED,
            &Mix::default(),
            Filing::AsGenerated,
            300,
        )
        .unwrap();
        let stored = counts(&store, 6);
        let largest = stored.iter().map(|number| number.get()).max().unwrap();
        assert_eq!(report.largest_mailbox, largest, "the largest mailbox");
        assert!(largest < 300, "more than one mailbox is filled: {stored:?}");
    }

    #[test]
    fn the_flag_is_refused_when_misspelt() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("store");
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_fixture-db"))
            .args(["300", path.to_str().unwrap(), "--one-mailbx"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2_i32), "a refused command line");
        let usage = String::from_utf8(output.stderr).unwrap();
        assert!(
            usage.contains("--one-mailbox"),
            "the usage names the flag: {usage}"
        );
        assert!(!path.exists(), "nothing is made");
    }

    /// A subscriber that hears every commit of a load ends at what the load stored. The loader
    /// assigns the first identifiers of a new store to its mailboxes, so their counts can be
    /// opened before it runs.
    #[test]
    fn counts_open_during_a_load_end_at_what_it_stored() {
        const MAILBOXES: u64 = 8;
        let (directory, store) = empty_store();
        let views = store.views().unwrap();
        let mut shown = Vec::new();
        for raw in 1..=MAILBOXES {
            let (numbers, arriving) = mpsc::sync_channel(1_000);
            let definition = AggregateDefinition::MessageCount(MessageFilter::new(
                Id::from_raw(raw).unwrap(),
                None,
            ));
            views
                .open_count(
                    Id::from_raw(raw).unwrap(),
                    definition,
                    Box::new(Numbers(numbers)),
                )
                .unwrap();
            shown.push(arriving);
        }
        let _report = load(
            &store,
            directory.path(),
            SEED,
            &Mix::default(),
            Filing::AsGenerated,
            1_100,
        )
        .unwrap();
        let stored = counts(&store, MAILBOXES);
        assert!(
            stored.iter().filter(|number| number.get() > 0).count() > 1,
            "the load fills more than one of the mailboxes counted: {stored:?}"
        );
        for (arriving, expected) in shown.iter().zip(stored) {
            // A load only adds messages, so the number grows to the last one.
            let mut last = arriving.recv().unwrap();
            while last != expected {
                last = arriving.recv_timeout(Duration::from_secs(4)).unwrap();
            }
        }
        store.close().unwrap();
    }
}
