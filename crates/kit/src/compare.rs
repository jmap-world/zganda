// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Telling what differs between two view models.

use std::collections::{BTreeMap, BTreeSet};

use crate::plain::Plain;

/// A view model that tells what differs between two of its values.
pub trait Compare: Plain {
    /// One thing that differs, with its new value.
    type Change: Plain;

    /// What differs in `newer`, in the order the view model declares its fields.
    fn changes(&self, newer: &Self) -> Vec<Self::Change>;
}

/// Compares one field: pushes `change(newer.clone())` when the two differ.
pub fn field<T: Plain, C>(older: &T, newer: &T, change: impl FnOnce(T) -> C, into: &mut Vec<C>) {
    if older != newer {
        into.push(change(newer.clone()));
    }
}

/// Compares a keyed map, in the order of the keys.
///
/// A key only `older` has gives `closed`, a key only `newer` has gives `opened` with its value,
/// and a key both have gives `inner` for each change of its value.
pub fn keyed<K, V, C>(
    older: &BTreeMap<K, V>,
    newer: &BTreeMap<K, V>,
    opened: impl Fn(K, V) -> C,
    closed: impl Fn(K) -> C,
    inner: impl Fn(K, V::Change) -> C,
    into: &mut Vec<C>,
) where
    K: Ord + Clone,
    V: Compare,
{
    // One walk over the keys of both maps, so that closed, changed and opened keys come out
    // together in key order and not one kind after another.
    let keys: BTreeSet<&K> = older.keys().chain(newer.keys()).collect();
    for key in keys {
        match (older.get(key), newer.get(key)) {
            (Some(before), Some(after)) => into.extend(
                before
                    .changes(after)
                    .into_iter()
                    .map(|change| inner(key.clone(), change)),
            ),
            (Some(_), None) => into.push(closed(key.clone())),
            (None, Some(after)) => into.push(opened(key.clone(), after.clone())),
            (None, None) => unreachable!("a key of either map is in one of them"),
        }
    }
}

/// A view model of the tests, with a field of its own and a keyed map, and the function that
/// applies its changes, which a shell does to its own state.
#[cfg(test)]
mod shelf {
    use std::collections::BTreeMap;

    use super::{Compare, field, keyed};

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct Slot {
        pub(super) size: u8,
        pub(super) tag: u8,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) enum SlotChange {
        Size(u8),
        Tag(u8),
    }

    impl Compare for Slot {
        type Change = SlotChange;

        fn changes(&self, newer: &Self) -> Vec<SlotChange> {
            let Self { size, tag } = self;
            let Self {
                size: newer_size,
                tag: newer_tag,
            } = newer;
            let mut changes = Vec::new();
            field(size, newer_size, SlotChange::Size, &mut changes);
            field(tag, newer_tag, SlotChange::Tag, &mut changes);
            changes
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct Shelf {
        pub(super) label: u8,
        pub(super) slots: BTreeMap<u8, Slot>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) enum ShelfChange {
        Label(u8),
        Opened(u8, Slot),
        Closed(u8),
        Inner(u8, SlotChange),
    }

    impl Compare for Shelf {
        type Change = ShelfChange;

        fn changes(&self, newer: &Self) -> Vec<ShelfChange> {
            let Self { label, slots } = self;
            let Self {
                label: newer_label,
                slots: newer_slots,
            } = newer;
            let mut changes = Vec::new();
            field(label, newer_label, ShelfChange::Label, &mut changes);
            keyed(
                slots,
                newer_slots,
                ShelfChange::Opened,
                ShelfChange::Closed,
                ShelfChange::Inner,
                &mut changes,
            );
            changes
        }
    }

    pub(super) fn apply(shelf: &mut Shelf, change: ShelfChange) {
        match change {
            ShelfChange::Label(label) => shelf.label = label,
            ShelfChange::Opened(key, slot) => {
                let _: Option<Slot> = shelf.slots.insert(key, slot);
            }
            ShelfChange::Closed(key) => {
                let _: Option<Slot> = shelf.slots.remove(&key);
            }
            ShelfChange::Inner(key, inner) => {
                let slot = shelf
                    .slots
                    .get_mut(&key)
                    .expect("an inner change names a slot that is there");
                match inner {
                    SlotChange::Size(size) => slot.size = size,
                    SlotChange::Tag(tag) => slot.tag = tag,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::Compare as _;
    use super::shelf::{Shelf, ShelfChange, Slot, SlotChange};

    const fn slot(size: u8, tag: u8) -> Slot {
        Slot { size, tag }
    }

    fn shelf<const N: usize>(slots: [(u8, Slot); N]) -> Shelf {
        Shelf {
            label: 0,
            slots: BTreeMap::from(slots),
        }
    }

    #[test]
    fn a_key_in_both_maps_gives_only_its_inner_changes() {
        let older = shelf([(1, slot(1, 1))]);
        let newer = shelf([(1, slot(2, 3))]);
        assert_eq!(
            older.changes(&newer),
            [
                ShelfChange::Inner(1, SlotChange::Size(2)),
                ShelfChange::Inner(1, SlotChange::Tag(3)),
            ]
        );
    }

    #[test]
    fn a_closed_and_an_opened_key_in_one_comparison() {
        let older = shelf([(1, slot(1, 1)), (2, slot(2, 2))]);
        let newer = shelf([(2, slot(2, 5)), (3, slot(3, 3))]);
        assert_eq!(
            older.changes(&newer),
            [
                ShelfChange::Closed(1),
                ShelfChange::Inner(2, SlotChange::Tag(5)),
                ShelfChange::Opened(3, slot(3, 3)),
            ]
        );
    }

    #[test]
    fn an_empty_map_against_a_full_one() {
        let empty = shelf([]);
        let full = shelf([(1, slot(1, 1)), (2, slot(2, 2))]);
        assert_eq!(
            empty.changes(&full),
            [
                ShelfChange::Opened(1, slot(1, 1)),
                ShelfChange::Opened(2, slot(2, 2)),
            ]
        );
        assert_eq!(
            full.changes(&empty),
            [ShelfChange::Closed(1), ShelfChange::Closed(2)]
        );
    }
}

#[cfg(test)]
mod props {
    use proptest::collection::btree_map;
    use proptest::prelude::*;

    use super::Compare as _;
    use super::shelf::{Shelf, ShelfChange, Slot, apply};

    // Few keys and values, so that two shelves often share a key or a whole field.
    fn shelves() -> impl Strategy<Value = Shelf> {
        let slot = (0..4_u8, 0..4_u8).prop_map(|(size, tag)| Slot { size, tag });
        (0..4_u8, btree_map(0..8_u8, slot, 0..6)).prop_map(|(label, slots)| Shelf { label, slots })
    }

    proptest! {
        #[test]
        fn the_older_value_with_the_changes_applied_is_the_newer(
            older in shelves(),
            newer in shelves(),
        ) {
            let mut applied = older.clone();
            for change in older.changes(&newer) {
                apply(&mut applied, change);
            }
            prop_assert_eq!(applied, newer);
        }

        #[test]
        fn equal_values_give_no_change(shelf in shelves()) {
            prop_assert_eq!(shelf.changes(&shelf.clone()), []);
        }

        #[test]
        fn each_change_alone_alters_the_older_value(older in shelves(), newer in shelves()) {
            for change in older.changes(&newer) {
                let mut applied = older.clone();
                apply(&mut applied, change);
                prop_assert_ne!(&applied, &older);
            }
        }

        #[test]
        fn changes_come_in_declared_and_key_order(older in shelves(), newer in shelves()) {
            let keys: Vec<Option<u8>> = older
                .changes(&newer)
                .iter()
                .map(|change| match change {
                    ShelfChange::Label(_) => None,
                    ShelfChange::Opened(key, _)
                    | ShelfChange::Closed(key)
                    | ShelfChange::Inner(key, _) => Some(*key),
                })
                .collect();
            // The label's change has no key, and `None` sorts before every key.
            prop_assert!(keys.is_sorted(), "{keys:?}");
            prop_assert!(keys.iter().filter(|key| key.is_none()).count() <= 1);
        }
    }
}
