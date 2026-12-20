// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Change sets: for each kind of entity, the identifiers created, updated and destroyed by one
//! commit to the store.
//!
//! Two change sets combine in time order with `then`. An identifier is never used again once
//! created, so a combination that would create an identifier a second time, or change one after
//! it was destroyed, is refused: it shows a bug in the code that built the change sets.

use core::fmt;
use std::collections::BTreeSet;

use crate::entity::{Account, Identity, Mailbox, Message, Thread};
use crate::id::Id;
use crate::kind::{Entity, Kind};
use crate::problems::Problems;

/// The identifiers of one kind that were created, updated and destroyed. No identifier is in
/// more than one of the three sets.
///
/// Its traits are written by hand, as [`Id`]'s are, so that none of them asks anything of `K`.
pub struct Changes<K> {
    created: BTreeSet<Id<K>>,
    updated: BTreeSet<Id<K>>,
    destroyed: BTreeSet<Id<K>>,
}

/// Why sets of identifiers are not changes, or why two changes do not combine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum ChangeError {
    /// An identifier is in more than one of the created, updated and destroyed sets.
    #[error("an identifier of a {kind} is in more than one of created, updated and destroyed")]
    Overlap {
        /// The kind of the identifier.
        kind: Kind,
    },
    /// An identifier is created after it already existed, or changed after it was destroyed.
    #[error("an identifier of a {kind} is used again after it was created or destroyed")]
    Reused {
        /// The kind of the identifier.
        kind: Kind,
    },
}

impl<K: Entity> Changes<K> {
    /// The changes with the identifiers `created`, `updated` and `destroyed`.
    ///
    /// # Errors
    ///
    /// [`ChangeError::Overlap`] when an identifier is in more than one of the three sets.
    pub fn new(
        created: BTreeSet<Id<K>>,
        updated: BTreeSet<Id<K>>,
        destroyed: BTreeSet<Id<K>>,
    ) -> Result<Self, Problems<ChangeError>> {
        let overlap = !created.is_disjoint(&updated)
            || !created.is_disjoint(&destroyed)
            || !updated.is_disjoint(&destroyed);
        if overlap {
            return Err(Problems::from(ChangeError::Overlap { kind: K::KIND }));
        }
        Ok(Self {
            created,
            updated,
            destroyed,
        })
    }

    /// These changes followed by `later`.
    ///
    /// An identifier created and then updated is created; created and then destroyed leaves no
    /// trace; updated and then destroyed is destroyed. An identifier on one side only keeps its
    /// state.
    ///
    /// # Errors
    ///
    /// [`ChangeError::Reused`] when `later` creates an identifier these changes hold, or updates
    /// or destroys one these changes destroyed.
    pub fn then(&self, later: &Self) -> Result<Self, Problems<ChangeError>> {
        let (combined, error) = self.combine(later);
        error.map(Problems::from).map_or(Ok(combined), Err)
    }

    /// These changes followed by `later`, and the error, if any, that `then` reports.
    ///
    /// The combination is made in full even when an identifier is reused, so that a change set
    /// can combine every kind and report each kind that fails.
    fn combine(&self, later: &Self) -> (Self, Option<ChangeError>) {
        let mut created = self.created.clone();
        let mut updated = self.updated.clone();
        let mut destroyed = self.destroyed.clone();
        let mut reused = false;

        for id in &later.created {
            if self.created.contains(id) || self.updated.contains(id) || self.destroyed.contains(id)
            {
                reused = true;
            } else {
                let _: bool = created.insert(*id);
            }
        }
        for id in &later.updated {
            if self.destroyed.contains(id) {
                reused = true;
                continue;
            }
            // An identifier created earlier stays only created: whoever reads the result has not
            // seen it yet, so its update is part of its creation.
            if !self.created.contains(id) {
                let _: bool = updated.insert(*id);
            }
        }
        for id in &later.destroyed {
            if self.destroyed.contains(id) {
                reused = true;
                continue;
            }
            // An identifier created and destroyed within the combined span was never seen, so it
            // leaves no trace.
            if !created.remove(id) {
                let _: bool = updated.remove(id);
                let _: bool = destroyed.insert(*id);
            }
        }

        let combined = Self {
            created,
            updated,
            destroyed,
        };
        (
            combined,
            reused.then_some(ChangeError::Reused { kind: K::KIND }),
        )
    }
}

impl<K> Changes<K> {
    /// The identifiers created.
    #[must_use]
    pub const fn created(&self) -> &BTreeSet<Id<K>> {
        &self.created
    }

    /// The identifiers updated.
    #[must_use]
    pub const fn updated(&self) -> &BTreeSet<Id<K>> {
        &self.updated
    }

    /// The identifiers destroyed.
    #[must_use]
    pub const fn destroyed(&self) -> &BTreeSet<Id<K>> {
        &self.destroyed
    }

    /// Whether no identifier was created, updated or destroyed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.created.is_empty() && self.updated.is_empty() && self.destroyed.is_empty()
    }
}

impl<K> Default for Changes<K> {
    /// No changes, which leave any changes they combine with as they are.
    fn default() -> Self {
        Self {
            created: BTreeSet::new(),
            updated: BTreeSet::new(),
            destroyed: BTreeSet::new(),
        }
    }
}

impl<K> Clone for Changes<K> {
    fn clone(&self) -> Self {
        Self {
            created: self.created.clone(),
            updated: self.updated.clone(),
            destroyed: self.destroyed.clone(),
        }
    }
}

impl<K> PartialEq for Changes<K> {
    fn eq(&self, other: &Self) -> bool {
        self.created == other.created
            && self.updated == other.updated
            && self.destroyed == other.destroyed
    }
}

impl<K> Eq for Changes<K> {}

impl<K> fmt::Debug for Changes<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Changes")
            .field("created", &self.created)
            .field("updated", &self.updated)
            .field("destroyed", &self.destroyed)
            .finish()
    }
}

/// The changes of one commit, for every kind of entity.
///
/// It has one field for each [`Kind`], and its own code names every field, so that a new kind
/// stops the build wherever change sets are built or combined.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeSet {
    accounts: Changes<Account>,
    mailboxes: Changes<Mailbox>,
    messages: Changes<Message>,
    threads: Changes<Thread>,
    identities: Changes<Identity>,
}

/// The parts a [`ChangeSet`] is built from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeSetParts {
    /// The changes to accounts.
    pub accounts: Changes<Account>,
    /// The changes to mailboxes.
    pub mailboxes: Changes<Mailbox>,
    /// The changes to messages.
    pub messages: Changes<Message>,
    /// The changes to threads.
    pub threads: Changes<Thread>,
    /// The changes to identities.
    pub identities: Changes<Identity>,
}

impl ChangeSet {
    /// The change set made of `parts`, which any changes of each kind are.
    #[must_use]
    pub fn new(parts: ChangeSetParts) -> Self {
        let ChangeSetParts {
            accounts,
            mailboxes,
            messages,
            threads,
            identities,
        } = parts;
        Self {
            accounts,
            mailboxes,
            messages,
            threads,
            identities,
        }
    }

    /// The changes to accounts.
    #[must_use]
    pub const fn accounts(&self) -> &Changes<Account> {
        &self.accounts
    }

    /// The changes to mailboxes.
    #[must_use]
    pub const fn mailboxes(&self) -> &Changes<Mailbox> {
        &self.mailboxes
    }

    /// The changes to messages.
    #[must_use]
    pub const fn messages(&self) -> &Changes<Message> {
        &self.messages
    }

    /// The changes to threads.
    #[must_use]
    pub const fn threads(&self) -> &Changes<Thread> {
        &self.threads
    }

    /// The changes to identities.
    #[must_use]
    pub const fn identities(&self) -> &Changes<Identity> {
        &self.identities
    }

    /// This change set followed by `later`, combined kind by kind as [`Changes::then`] does.
    ///
    /// # Errors
    ///
    /// [`ChangeError::Reused`] for each kind whose changes do not combine, in the order of the
    /// fields.
    pub fn then(&self, later: &Self) -> Result<Self, Problems<ChangeError>> {
        let Self {
            accounts: earlier_accounts,
            mailboxes: earlier_mailboxes,
            messages: earlier_messages,
            threads: earlier_threads,
            identities: earlier_identities,
        } = self;
        let Self {
            accounts: later_accounts,
            mailboxes: later_mailboxes,
            messages: later_messages,
            threads: later_threads,
            identities: later_identities,
        } = later;
        let (accounts, accounts_error) = earlier_accounts.combine(later_accounts);
        let (mailboxes, mailboxes_error) = earlier_mailboxes.combine(later_mailboxes);
        let (messages, messages_error) = earlier_messages.combine(later_messages);
        let (threads, threads_error) = earlier_threads.combine(later_threads);
        let (identities, identities_error) = earlier_identities.combine(later_identities);
        let errors = [
            accounts_error,
            mailboxes_error,
            messages_error,
            threads_error,
            identities_error,
        ]
        .into_iter()
        .flatten()
        .collect();
        let combined = Self {
            accounts,
            mailboxes,
            messages,
            threads,
            identities,
        };
        Problems::from_vec(errors).map_or(Ok(combined), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(raw: &[u64]) -> BTreeSet<Id<Mailbox>> {
        raw.iter()
            .map(|&number| Id::from_raw(number).unwrap())
            .collect()
    }

    fn changes(created: &[u64], updated: &[u64], destroyed: &[u64]) -> Changes<Mailbox> {
        Changes::new(ids(created), ids(updated), ids(destroyed)).unwrap()
    }

    fn reused() -> Problems<ChangeError> {
        Problems::from(ChangeError::Reused {
            kind: Kind::Mailbox,
        })
    }

    #[test]
    fn created_then_updated_is_created() {
        assert_eq!(
            changes(&[1], &[], &[]).then(&changes(&[], &[1], &[])),
            Ok(changes(&[1], &[], &[])),
            "an update to an identifier just created is part of its creation",
        );
    }

    #[test]
    fn created_then_destroyed_is_nothing() {
        assert_eq!(
            changes(&[1], &[], &[]).then(&changes(&[], &[], &[1])),
            Ok(changes(&[], &[], &[])),
            "an identifier created and destroyed leaves no trace",
        );
    }

    #[test]
    fn updated_then_updated_is_updated() {
        assert_eq!(
            changes(&[], &[1], &[]).then(&changes(&[], &[1], &[])),
            Ok(changes(&[], &[1], &[])),
            "two updates are one",
        );
    }

    #[test]
    fn updated_then_destroyed_is_destroyed() {
        assert_eq!(
            changes(&[], &[1], &[]).then(&changes(&[], &[], &[1])),
            Ok(changes(&[], &[], &[1])),
            "an identifier updated and then destroyed is destroyed",
        );
    }

    #[test]
    fn created_then_created_is_reused() {
        assert_eq!(
            changes(&[1], &[], &[]).then(&changes(&[1], &[], &[])),
            Err(reused()),
            "an identifier is created once",
        );
    }

    #[test]
    fn updated_then_created_is_reused() {
        assert_eq!(
            changes(&[], &[1], &[]).then(&changes(&[1], &[], &[])),
            Err(reused()),
            "an identifier that existed is not created again",
        );
    }

    #[test]
    fn destroyed_then_created_is_reused() {
        assert_eq!(
            changes(&[], &[], &[1]).then(&changes(&[1], &[], &[])),
            Err(reused()),
            "a destroyed identifier is not created again",
        );
    }

    #[test]
    fn destroyed_then_updated_is_reused() {
        assert_eq!(
            changes(&[], &[], &[1]).then(&changes(&[], &[1], &[])),
            Err(reused()),
            "a destroyed identifier is not updated",
        );
    }

    #[test]
    fn destroyed_then_destroyed_is_reused() {
        assert_eq!(
            changes(&[], &[], &[1]).then(&changes(&[], &[], &[1])),
            Err(reused()),
            "an identifier is destroyed once",
        );
    }

    #[test]
    fn an_identifier_only_in_the_earlier_changes_keeps_its_state() {
        assert_eq!(
            changes(&[1], &[2], &[3]).then(&changes(&[], &[], &[])),
            Ok(changes(&[1], &[2], &[3])),
            "the later changes do not name the identifiers",
        );
    }

    #[test]
    fn an_identifier_only_in_the_later_changes_keeps_its_state() {
        assert_eq!(
            changes(&[], &[], &[]).then(&changes(&[1], &[2], &[3])),
            Ok(changes(&[1], &[2], &[3])),
            "the earlier changes do not name the identifiers",
        );
    }

    #[test]
    fn overlapping_sets_are_refused() {
        let overlap = Err(Problems::from(ChangeError::Overlap {
            kind: Kind::Mailbox,
        }));
        assert_eq!(
            Changes::new(ids(&[1]), ids(&[1]), ids(&[])),
            overlap,
            "created and updated"
        );
        assert_eq!(
            Changes::new(ids(&[1]), ids(&[]), ids(&[1])),
            overlap,
            "created and destroyed"
        );
        assert_eq!(
            Changes::new(ids(&[]), ids(&[1]), ids(&[1])),
            overlap,
            "updated and destroyed"
        );
        assert_eq!(
            Changes::new(ids(&[1, 2]), ids(&[1, 2]), ids(&[1, 2])),
            overlap,
            "every pair, reported once for the kind",
        );
    }

    #[test]
    fn empty_is_the_identity_on_both_sides() {
        let some = changes(&[1, 2], &[3], &[4, 5]);
        assert!(
            Changes::<Mailbox>::default().is_empty(),
            "the default is empty"
        );
        assert!(!some.is_empty(), "changes with an identifier are not empty");
        assert_eq!(
            Changes::default().then(&some),
            Ok(some.clone()),
            "empty on the left"
        );
        assert_eq!(
            some.then(&Changes::default()),
            Ok(some),
            "empty on the right"
        );
    }

    #[test]
    fn a_change_set_reports_every_kind_that_does_not_combine() {
        let message = Id::<Message>::from_raw(1).unwrap();
        let earlier = ChangeSet::new(ChangeSetParts {
            mailboxes: changes(&[], &[], &[1]),
            messages: Changes::new(BTreeSet::from([message]), BTreeSet::new(), BTreeSet::new())
                .unwrap(),
            ..ChangeSetParts::default()
        });
        assert_eq!(
            earlier.then(&earlier),
            Err(Problems::from_vec(vec![
                ChangeError::Reused {
                    kind: Kind::Mailbox
                },
                ChangeError::Reused {
                    kind: Kind::Message
                },
            ])
            .unwrap()),
            "each kind that fails is reported, in the order of the fields",
        );
        assert_eq!(
            earlier.then(&ChangeSet::default()),
            Ok(earlier.clone()),
            "the empty change set leaves a change set as it is",
        );
        assert_eq!(
            earlier.messages().created(),
            &BTreeSet::from([message]),
            "each kind's changes are reached by their field's name",
        );
    }

    #[test]
    fn a_change_error_names_its_kind() {
        assert_eq!(
            ChangeError::Reused {
                kind: Kind::Message
            }
            .to_string(),
            "an identifier of a message is used again after it was created or destroyed",
            "the kind is written in lower case",
        );
    }

    #[test]
    fn changes_differ_when_any_of_their_sets_differ() {
        let base = changes(&[1], &[2], &[3]);
        assert_eq!(base, changes(&[1], &[2], &[3]), "the same three sets");
        assert_ne!(base, changes(&[4], &[2], &[3]), "another created set");
        assert_ne!(base, changes(&[1], &[4], &[3]), "another updated set");
        assert_ne!(base, changes(&[1], &[2], &[4]), "another destroyed set");
    }

    #[test]
    fn changes_of_one_kind_alone_are_not_empty() {
        assert!(!changes(&[1], &[], &[]).is_empty(), "created only");
        assert!(!changes(&[], &[1], &[]).is_empty(), "updated only");
        assert!(!changes(&[], &[], &[1]).is_empty(), "destroyed only");
    }

    #[test]
    fn debug_writes_the_three_sets() {
        assert_eq!(
            format!("{:?}", changes(&[1], &[2], &[3])),
            "Changes { created: {Id(1)}, updated: {Id(2)}, destroyed: {Id(3)} }",
            "each set with its identifiers",
        );
    }
}
