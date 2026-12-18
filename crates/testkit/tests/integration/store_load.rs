// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The loader: what it writes into a store, that it writes the same thing every time, and what a
//! subscriber hears of it.

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;
    use std::thread;

    use zganda_domain::change::ChangeSet;
    use zganda_domain::cursor::{CursorKey, CursorScope};
    use zganda_domain::entity::{Account, CorrespondentAddress, Header, Mailbox, Message};
    use zganda_domain::id::Id;
    use zganda_domain::server_ref::ServerRef;
    use zganda_domain::service::Service;
    use zganda_domain::text::DisplayName;
    use zganda_mailgen::{Corpus, Mix, thread as chain};
    use zganda_store::{Published, Snapshot, Store, StoreError, Stored};
    use zganda_testkit::generators::batch::write_empty_store;
    use zganda_testkit::store_load::{CURSOR_SCOPE, load};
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
    fn ten_thousand_messages_load() {
        let (directory, store) = empty_store();
        let mix = Mix::default();
        let report = load(&store, directory.path(), SEED, &mix, 10_000).unwrap();
        assert_eq!(report.messages, 10_000, "the messages put");
        assert_eq!(report.batches, 10, "one batch for each thousand");
        assert!(
            report.database_octets > 0,
            "the database file is found and measured"
        );

        let mut reader = store.reader().unwrap().unwrap();
        let snapshot = reader.snapshot().unwrap();
        assert_eq!(
            every_id::<Message>(&snapshot).len(),
            10_000,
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
            9_999_u64.to_be_bytes(),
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
        for index in 0..10_000 {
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
        let report = load(&store, directory.path(), SEED, &Mix::default(), messages).unwrap();
        assert!(
            report.database_octets > 0,
            "the database file is found and measured"
        );
        let mut reader = store.reader().unwrap().unwrap();
        let key = cursor_key(&reader.snapshot().unwrap());
        state(&mut reader, &[key])
    }

    #[test]
    fn loading_is_deterministic() {
        let first = loaded(2_000);
        assert_eq!(first.messages.len(), 2_000, "the messages stored");
        assert_eq!(first.cursors.len(), 1, "the cursor stored");
        assert!(first == loaded(2_000), "a second load stores the same");
    }

    #[test]
    fn the_published_sets_name_every_message() {
        let (directory, store) = empty_store();
        let subscription = store.subscribe();
        let subscriber = thread::spawn(move || {
            let mut taken = Vec::new();
            loop {
                match subscription.wait() {
                    Ok(published) => taken.push(published),
                    Err(StoreError::Closed) => return taken,
                    Err(other) => panic!("the subscription failed: {other}"),
                }
            }
        });
        let _report = load(&store, directory.path(), SEED, &Mix::default(), 10_000).unwrap();
        store.close().unwrap();
        let taken = subscriber.join().unwrap();

        let mut combined: Option<ChangeSet> = None;
        for published in taken {
            match published {
                Published::Changes {
                    from: _,
                    to: _,
                    changes,
                } => {
                    combined = Some(combined.map_or_else(
                        || (*changes).clone(),
                        |before| before.then(&changes).unwrap(),
                    ));
                }
                Published::Reset { at: _ } => return,
            }
        }
        let created: &BTreeSet<Id<Message>> = combined.as_ref().unwrap().messages().created();
        assert_eq!(created.len(), 10_000, "every message is named as created");
    }
}
