// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The display order of names: the root collation of Unicode Technical Standard #10, as CLDR
//! gives it, the same for every user, so that an index built in it does not change when the
//! user's language does.

use std::cmp::Ordering;
use std::sync::LazyLock;

use icu_collator::options::{CollatorOptions, Strength};
use icu_collator::{CollatorBorrowed, CollatorPreferences};

/// The name the schema gives the display order.
pub(crate) const COLLATION_NAME: &str = "zganda_root";

/// Names the order `compare` gives. The database stores the stamp its indexes were built with,
/// and the store rebuilds them when the stamp differs from this one. A new version of
/// `icu_collator` whose data orders text differently fails this module's test until the stamp
/// is raised.
pub(crate) const COLLATION_STAMP: &str = "root-1";

/// The collator of the root locale at tertiary strength: base letters, then accents, then case.
static COLLATOR: LazyLock<CollatorBorrowed<'static>> = LazyLock::new(|| {
    let mut options = CollatorOptions::default();
    options.strength = Some(Strength::Tertiary);
    CollatorBorrowed::try_new(CollatorPreferences::default(), options)
        .expect("the root collation's data is compiled into the program")
});

/// Compares two names in the display order. The collator's comparison is total over all text,
/// so this never panics.
pub fn compare(a: &str, b: &str) -> Ordering {
    COLLATOR.compare(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Text in many scripts, in the order the root collation gives it.
    const ORDERED: &[&str] = &[
        "", "_", "-", ",", "!", "?", ".", "'", "(", "@", "&", "#", "%", "+", "<", "=", "$", "0",
        "1", "10", "2", "9", "a", "A", "á", "Á", "ä", "ab", "b", "c", "ç", "cote", "coté", "côte",
        "côté", "e", "é", "è", "ê", "ss", "ß", "st", "z", "Z", "α", "Α", "β", "ω", "а", "б", "е",
        "ё", "ж", "я", "א", "ב", "ת", "ا", "ب", "ي", "क", "ख", "ह", "가", "나", "힣", "あ", "ア",
        "か", "一", "中", "字",
    ];

    #[test]
    fn the_collation_matches_its_stamp() {
        let mut sorted = ORDERED.to_vec();
        sorted.reverse();
        sorted.sort_by(|a, b| compare(a, b));
        assert!(ORDERED.len() >= 40, "the list holds at least forty strings");
        assert_eq!(
            sorted, ORDERED,
            "the collator orders text differently from the order stamped {COLLATION_STAMP}: \
             if the new order is right, write it here and raise COLLATION_STAMP, so that every \
             database rebuilds its indexes in it"
        );
    }
}

#[cfg(test)]
mod props {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn compare_is_a_total_order(a in any::<String>(), b in any::<String>(), c in any::<String>()) {
            prop_assert_eq!(compare(&a, &a), Ordering::Equal, "every text equals itself");
            prop_assert_eq!(
                compare(&a, &b),
                compare(&b, &a).reverse(),
                "the order is antisymmetric"
            );
            let orders = [[&a, &b, &c], [&a, &c, &b], [&b, &a, &c], [&b, &c, &a], [&c, &a, &b], [&c, &b, &a]];
            for [x, y, z] in orders {
                if compare(x, y) != Ordering::Greater && compare(y, z) != Ordering::Greater {
                    prop_assert_ne!(compare(x, z), Ordering::Greater, "the order is transitive");
                }
            }
            if compare(&a, &b) == Ordering::Equal {
                prop_assert_eq!(
                    compare(&a, &c),
                    compare(&b, &c),
                    "texts that compare equal compare alike with every other"
                );
            }
        }
    }
}
