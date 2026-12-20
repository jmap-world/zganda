// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Assigning identifiers: one per server reference in an account and kind, never one twice.

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use tempfile::TempDir;
    use zganda_domain::entity::{Account, Identity, Mailbox, Message, Thread};
    use zganda_domain::id::Id;
    use zganda_domain::server_ref::ServerRef;
    use zganda_store::bounds::ASSIGN_MOST;
    use zganda_store::{AssignList, Batch, BatchError, Refusal, Store, StoreError, Synced, Writer};

    /// A new store in a temporary directory, with the directory, which must outlive it.
    fn store() -> (TempDir, Store) {
        let directory = tempfile::tempdir().unwrap();
        let (store, opened) = Store::open(directory.path()).unwrap();
        assert!(opened.created, "a new database");
        (directory, store)
    }

    /// The list of the references made of `names`.
    fn list<K>(names: &[&str]) -> AssignList<K> {
        AssignList::new(
            names
                .iter()
                .map(|name| ServerRef::from_bytes(name.as_bytes()).unwrap())
                .collect(),
        )
        .unwrap()
    }

    /// The identifiers of `names` in `account`.
    fn assign<K: Synced>(writer: &Writer, account: Id<Account>, names: &[&str]) -> Vec<Id<K>> {
        writer.assign(account, &list(names)).unwrap()
    }

    /// The numbers of `ids`, to compare identifiers of several kinds.
    fn numbers<K>(ids: &[Id<K>]) -> BTreeSet<u64> {
        ids.iter().map(|id| id.get().get()).collect()
    }

    #[test]
    fn the_same_reference_gets_the_same_identifier() {
        let (_directory, store) = store();
        let writer = store.writer();
        let account = writer.assign_account().unwrap();

        let first: Vec<Id<Mailbox>> = assign(&writer, account, &["a", "b", "a"]);
        assert_eq!(first.len(), 3, "one answer for each reference asked");
        assert_eq!(
            first.first(),
            first.get(2),
            "a reference given twice in one call"
        );
        assert_ne!(
            first.first(),
            first.get(1),
            "two references, two identifiers"
        );

        let second: Vec<Id<Mailbox>> = assign(&writer, account, &["b", "c", "a"]);
        assert_eq!(second.first(), first.get(1), "b again, in a second call");
        assert_eq!(second.get(2), first.first(), "a again, in a second call");
        assert!(
            !numbers(&first).contains(&second[1].get().get()),
            "c is new"
        );
        store.close().unwrap();
    }

    #[test]
    fn the_same_reference_in_two_accounts_gets_two_identifiers() {
        let (_directory, store) = store();
        let writer = store.writer();
        let one = writer.assign_account().unwrap();
        let two = writer.assign_account().unwrap();
        assert_ne!(one, two, "two accounts");

        let in_one: Vec<Id<Mailbox>> = assign(&writer, one, &["a"]);
        let in_two: Vec<Id<Mailbox>> = assign(&writer, two, &["a"]);
        assert_ne!(in_one, in_two, "one reference in two accounts");
        store.close().unwrap();
    }

    #[test]
    fn the_same_reference_in_two_kinds_gets_two_identifiers() {
        let (_directory, store) = store();
        let writer = store.writer();
        let account = writer.assign_account().unwrap();

        // Two mailbox references first, so that the mailbox table's numbers run ahead of the
        // other tables'.
        let mailboxes: Vec<Id<Mailbox>> = assign(&writer, account, &["x", "a"]);
        let threads: Vec<Id<Thread>> = assign(&writer, account, &["a"]);
        let messages: Vec<Id<Message>> = assign(&writer, account, &["a"]);
        let identities: Vec<Id<Identity>> = assign(&writer, account, &["a"]);
        let mailbox = numbers(&mailboxes[1..]);
        for (kind, ids) in [
            ("thread", numbers(&threads)),
            ("message", numbers(&messages)),
            ("identity", numbers(&identities)),
        ] {
            assert_eq!(ids.len(), 1, "one {kind} identifier");
            assert_ne!(
                ids, mailbox,
                "the {kind} is not the mailbox of the same reference"
            );
        }
        let again: Vec<Id<Thread>> = assign(&writer, account, &["a"]);
        assert_eq!(again, threads, "each kind keeps its own");
        store.close().unwrap();
    }

    #[test]
    fn identifiers_are_never_given_twice() {
        let directory = tempfile::tempdir().unwrap();
        let (first, _opened) = Store::open(directory.path()).unwrap();
        let before = first.writer();
        let kept = before.assign_account().unwrap();
        let unused = before.assign_account().unwrap();
        let earlier: Vec<Id<Mailbox>> = assign(&before, kept, &["a", "b"]);
        first.close().unwrap();

        let (second, opened) = Store::open(directory.path()).unwrap();
        assert!(!opened.created, "the same database");
        assert_eq!(
            opened.swept, 1,
            "the account nothing names is swept, the mailboxes with a reference stay"
        );
        let after = second.writer();
        let same: Vec<Id<Mailbox>> = assign(&after, kept, &["a", "b"]);
        assert_eq!(same, earlier, "a reference kept across the reopening");

        let later: Vec<Id<Mailbox>> = assign(&after, kept, &["c", "d"]);
        assert!(
            numbers(&later).is_disjoint(&numbers(&earlier)),
            "new references, new identifiers: {later:?} and {earlier:?}"
        );
        let account = after.assign_account().unwrap();
        assert!(
            account != kept && account != unused,
            "the swept account's number is not given again"
        );
        second.close().unwrap();
    }

    #[test]
    fn an_account_never_assigned_is_refused() {
        let (_directory, store) = store();
        let writer = store.writer();
        let refused = StoreError::BatchRefused {
            index: None,
            reason: Refusal::NamesUnassigned,
        };
        for raw in [1, 99, u64::MAX] {
            let account = Id::from_raw(raw).unwrap();
            assert_eq!(
                writer.assign::<Mailbox>(account, &list(&["a"])),
                Err(refused.clone()),
                "account {raw}"
            );
        }
        let account = writer.assign_account().unwrap();
        let ids: Vec<Id<Mailbox>> = assign(&writer, account, &["a"]);
        assert_eq!(ids.len(), 1, "a refused call leaves the store working");
        store.close().unwrap();
    }

    #[test]
    fn assigning_is_not_a_commit() {
        let (_directory, store) = store();
        let writer = store.writer();
        let nothing = || Batch::new(Vec::new(), Vec::new()).unwrap();
        let before = writer.commit(nothing()).unwrap().seq;
        let account = writer.assign_account().unwrap();
        let assigned: Vec<Id<Message>> = assign(&writer, account, &["a", "b"]);
        assert_eq!(assigned.len(), 2, "two identifiers");
        let after = writer.commit(nothing()).unwrap().seq;
        assert_eq!(Some(after), before.next(), "no number was taken between");
        store.close().unwrap();
    }

    #[test]
    fn a_closed_store_answers_closed() {
        let (_directory, store) = store();
        let writer = store.writer();
        let account = writer.assign_account().unwrap();
        store.close().unwrap();
        assert_eq!(
            writer.assign_account(),
            Err(StoreError::Closed),
            "an account"
        );
        assert_eq!(
            writer.assign::<Mailbox>(account, &list(&["a"])),
            Err(StoreError::Closed),
            "references"
        );
    }

    #[test]
    fn a_dropped_store_ends_its_writer() {
        let (_directory, store) = store();
        let writer = store.writer();
        drop(store);
        assert_eq!(
            writer.assign_account(),
            Err(StoreError::Closed),
            "an account"
        );
    }

    #[test]
    fn more_than_the_bound_is_refused_by_the_list() {
        let references = |count: usize| -> Vec<ServerRef<Mailbox>> {
            (0..count)
                .map(|number| ServerRef::from_bytes(number.to_string().as_bytes()).unwrap())
                .collect()
        };
        assert_eq!(
            AssignList::new(references(ASSIGN_MOST)).err(),
            None,
            "the bound itself"
        );
        assert_eq!(
            AssignList::new(references(ASSIGN_MOST + 1)),
            Err(BatchError::TooManyReferences),
            "one more"
        );
    }
}
