// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the shared generators promise of the values they make. The domain's properties draw on
//! them too, but a change to a generator is judged by this crate's own tests, so each promise a
//! generator's documentation makes is checked here as well.

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::address::EmailAddress;
    use zganda_domain::command::Action;
    use zganda_domain::diff::apply;
    use zganda_testkit::generators::address::address_text_strict;
    use zganda_testkit::generators::command::command;
    use zganda_testkit::generators::diff::{
        ids_unique, list_and_fitting_diffs, long_list_and_fitting_diffs,
    };

    /// Many times the longest run of 64 rows, so that runs land away from both ends; short
    /// enough that ten thousand cases, each sorting the list after every diff, stay quick.
    const LONG: u32 = 1_024;

    proptest! {
        #[test]
        fn every_strict_address_text_is_accepted_by_typed(text in address_text_strict()) {
            prop_assert!(
                EmailAddress::typed(&text).is_ok(),
                "the text meets the grammar and the limits"
            );
        }

        #[test]
        fn each_fitting_diff_fits_the_list_the_diffs_before_it_leave(
            (start, diffs) in list_and_fitting_diffs(),
        ) {
            let mut list = start;
            for diff in &diffs {
                prop_assert_eq!(apply(&mut list, diff), Ok(()), "{:?} fits", diff);
            }
        }

        #[test]
        fn a_generated_move_names_two_mailboxes(command in command()) {
            if let Action::Move(moved) = command.action() {
                prop_assert_ne!(moved.from(), moved.to(), "a move goes to another mailbox");
            }
        }
    }

    proptest! {
        // Each case sorts a list of up to a thousand identifiers after every diff, so the fast
        // group runs half the usual cases. The environment's count replaces this one.
        #![proptest_config(ProptestConfig::with_cases(128))]

        #[test]
        fn long_diffs_fit_and_keep_identifiers_unique(
            (start, diffs) in long_list_and_fitting_diffs(LONG),
        ) {
            prop_assert!(
                u32::try_from(start.len()).is_ok_and(|len| len <= LONG),
                "the starting list is at most the most rows",
            );
            prop_assert!(ids_unique(&start), "the starting list repeats no identifier");
            let mut list = start;
            for diff in &diffs {
                prop_assert_eq!(apply(&mut list, diff), Ok(()), "{:?} fits", diff);
                prop_assert!(ids_unique(&list), "{:?} repeats no identifier", diff);
            }
        }
    }
}

#[cfg(test)]
mod checks {
    use zganda_domain::id::Id;
    use zganda_testkit::generators::diff::ids_unique;

    #[test]
    fn ids_unique_finds_a_repeat() {
        let ids: Vec<Id<()>> = [1, 2, 1]
            .into_iter()
            .map(|raw| Id::from_raw(raw).expect("a test identifier is not zero"))
            .collect();
        assert!(!ids_unique(&ids), "1 is listed twice");
        assert!(
            ids_unique(ids.get(..2).unwrap_or_default()),
            "1 and 2 differ"
        );
    }
}

/// A generator's cost, checked where the slow group does not rerun it at ten thousand cases.
#[cfg(test)]
mod cost {
    use proptest::prelude::*;
    use zganda_domain::diff::apply;
    use zganda_testkit::generators::diff::long_list_and_fitting_diffs;

    proptest! {
        // Six cases: each builds a list of up to a million identifiers, which is what is
        // being checked, and more cases would add time and nothing else. The module is not named
        // `props`, so the slow group, whose case count would replace this one, leaves it out.
        // That identifiers stay unique is checked on shorter lists in `props`: the numbering does
        // not depend on the length, and sorting a million identifiers in a build without
        // optimisation takes a fifth of a second.
        #![proptest_config(ProptestConfig::with_cases(6))]

        #[test]
        fn a_list_of_a_million_is_drawn_without_drawing_each_row(
            (start, diffs) in long_list_and_fitting_diffs(1_000_000),
        ) {
            prop_assert!(start.len() <= 1_000_000, "the starting list is at most the most rows");
            let mut list = start;
            for diff in &diffs {
                prop_assert_eq!(apply(&mut list, diff), Ok(()), "{:?} fits", diff);
            }
        }
    }
}

/// The cursor generators reach both ends of their length range, which a uniform draw over
/// thousands of lengths would almost never do.
#[cfg(test)]
mod cursor_ends {
    use proptest::strategy::{Strategy, ValueTree as _};
    use proptest::test_runner::TestRunner;
    use zganda_domain::cursor::{CURSOR_MAX_OCTETS, CURSOR_SCOPE_MAX_OCTETS};
    use zganda_testkit::generators::cursor::{cursor, cursor_scope};

    /// The shortest and the longest length among 256 draws of `strategy`.
    fn ends<S: Strategy>(strategy: &S, length: impl Fn(&S::Value) -> usize) -> (usize, usize) {
        let mut runner = TestRunner::deterministic();
        let lengths: Vec<usize> = std::iter::repeat_with(|| {
            let tree = strategy.new_tree(&mut runner).expect("a draw succeeds");
            length(&tree.current())
        })
        .take(256)
        .collect();
        (
            lengths.iter().copied().min().unwrap_or_default(),
            lengths.iter().copied().max().unwrap_or_default(),
        )
    }

    #[test]
    fn cursors_reach_the_shortest_and_the_longest_length() {
        assert_eq!(
            ends(&cursor(), |cursor| cursor.as_bytes().len()),
            (1, CURSOR_MAX_OCTETS),
        );
    }

    #[test]
    fn cursor_scopes_reach_the_shortest_and_the_longest_length() {
        assert_eq!(
            ends(&cursor_scope(), |scope| scope.as_bytes().len()),
            (1, CURSOR_SCOPE_MAX_OCTETS),
        );
    }
}
