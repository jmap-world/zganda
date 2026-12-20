// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Properties of changes and change sets.

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::change::{ChangeSet, Changes};
    use zganda_domain::entity::{Mailbox, Message};
    use zganda_testkit::generators::change::{change_set, changes};

    proptest! {
        #[test]
        fn where_both_groupings_succeed_they_are_equal(
            first in changes::<Mailbox>(),
            second in changes::<Mailbox>(),
            third in changes::<Mailbox>(),
        ) {
            let grouped_left = first.then(&second).and_then(|joined| joined.then(&third));
            let grouped_right = second.then(&third).and_then(|joined| first.then(&joined));
            if let (Ok(left), Ok(right)) = (grouped_left, grouped_right) {
                prop_assert_eq!(left, right);
            }
        }

        #[test]
        fn empty_is_an_identity(set in change_set()) {
            prop_assert_eq!(ChangeSet::default().then(&set), Ok(set.clone()));
            prop_assert_eq!(set.then(&ChangeSet::default()), Ok(set));
        }

        #[test]
        fn a_successful_then_keeps_the_sets_disjoint(
            earlier in changes::<Message>(),
            later in changes::<Message>(),
        ) {
            if let Ok(combined) = earlier.then(&later) {
                let rebuilt = Changes::new(
                    combined.created().clone(),
                    combined.updated().clone(),
                    combined.destroyed().clone(),
                );
                prop_assert_eq!(rebuilt, Ok(combined));
            }
        }
    }
}
