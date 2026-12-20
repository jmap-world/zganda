// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Spoofing checks: skeletons follow equality, and plain addresses raise no warning.

#[cfg(test)]
mod props {
    use icu_normalizer::DecomposingNormalizerBorrowed;
    use proptest::prelude::*;
    use zganda_domain::address::EmailAddress;
    use zganda_domain::domain_name::DomainName;
    use zganda_domain::text::DisplayName;
    use zganda_testkit::generators::address::{ascii_dot_string, email_address};
    use zganda_testkit::generators::domain_name::domain_name;
    use zganda_testkit::generators::text::display_name;

    proptest! {
        #[test]
        fn equal_values_have_equal_skeletons(
            name in domain_name(),
            address in email_address(),
            display in display_name(),
        ) {
            let from_unicode = DomainName::typed(&name.to_unicode()).unwrap();
            prop_assert_eq!(from_unicode.skeleton(), name.skeleton(), "a domain name");

            let again = EmailAddress::typed(&address.to_text()).unwrap();
            prop_assert_eq!(
                again.local_part().skeleton(),
                address.local_part().skeleton(),
                "a local part"
            );

            let decomposed = DecomposingNormalizerBorrowed::new_nfd().normalize(display.as_str());
            let from_nfd = DisplayName::typed(&decomposed).unwrap();
            prop_assert_eq!(from_nfd.skeleton(), display.skeleton(), "a display name");
        }

        #[test]
        fn an_ascii_dot_atom_local_part_has_no_warning(local in ascii_dot_string()) {
            let address = EmailAddress::typed(&format!("{local}@example.com")).unwrap();
            prop_assert!(address.local_part().spoof_warnings().is_empty());
        }
    }
}
