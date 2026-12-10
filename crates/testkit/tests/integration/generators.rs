// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
    use zganda_testkit::generators::diff::list_and_fitting_diffs;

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
}
