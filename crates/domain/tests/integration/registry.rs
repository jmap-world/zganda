// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Properties of keywords, mailbox roles and mailbox rights.

#[cfg(test)]
mod props {
    use core::str::FromStr as _;

    use proptest::prelude::*;
    use zganda_domain::keyword::{Keyword, KnownKeyword};
    use zganda_domain::mailbox_right::MailboxRight;
    use zganda_domain::mailbox_role::{KnownRole, MailboxRole};
    use zganda_domain::parsed::{Parsed, Tolerance};
    use zganda_testkit::generators::registry::{
        keyword, keyword_text, mailbox_rights, mailbox_role,
    };

    proptest! {
        #[test]
        fn keyword_text_reads_back(
            keyword in keyword(),
            role in mailbox_role(),
            rights in mailbox_rights(),
        ) {
            prop_assert_eq!(Keyword::typed(keyword.as_str()), Ok(keyword));
            prop_assert_eq!(MailboxRole::typed(role.as_str()), Ok(role));
            for right in rights {
                prop_assert_eq!(right.to_string().parse::<MailboxRight>(), Ok(right));
            }
        }

        #[test]
        fn a_known_name_is_never_other(text in keyword_text()) {
            let keywords = [
                Keyword::typed(&text).ok(),
                Keyword::received(&text).ok().map(Parsed::into_value),
            ];
            for keyword in keywords.into_iter().flatten() {
                prop_assert_eq!(
                    KnownKeyword::from_str(keyword.as_str()).is_ok(),
                    matches!(keyword, Keyword::Known(_)),
                );
            }
            let roles = [
                MailboxRole::typed(&text).ok(),
                MailboxRole::received(&text).ok().map(Parsed::into_value),
            ];
            for role in roles.into_iter().flatten() {
                prop_assert_eq!(
                    KnownRole::from_str(role.as_str()).is_ok(),
                    matches!(role, MailboxRole::Known(_)),
                );
            }
        }

        #[test]
        fn received_twice_changes_nothing_more(text in keyword_text()) {
            if let Ok(typed) = Keyword::typed(&text) {
                let received = Keyword::received(&text).expect("typed text is received too");
                prop_assert_eq!(received.value(), &typed);
                prop_assert!(received.tolerances().is_empty());
            }
            if let Ok(first) = Keyword::received(&text) {
                for tolerated in first.tolerances() {
                    prop_assert_eq!(tolerated.tolerance(), Tolerance::Lowered);
                    prop_assert_eq!(tolerated.offset().get(), 0);
                }
                let second = Keyword::received(first.value().as_str())
                    .expect("a received keyword's text is received again");
                prop_assert_eq!(second.value(), first.value());
                prop_assert!(second.tolerances().is_empty());
            }
            if let Ok(first) = MailboxRole::received(&text) {
                prop_assert!(first.tolerances().is_empty(), "a role is never repaired");
                let second = MailboxRole::received(first.value().as_str())
                    .expect("a received role's text is received again");
                prop_assert_eq!(second.value(), first.value());
            }
        }
    }
}
