// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! E-mail addresses: the laws that hold the printer to the two readers.

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::address::{AddressError, EmailAddress};
    use zganda_domain::parsed::Parsed;
    use zganda_testkit::generators::address::{address_bytes, address_text_strict, email_address};

    proptest! {
        #[test]
        fn printing_then_reading_gives_the_same_address(address in email_address()) {
            let text = address.to_text();
            prop_assert_eq!(EmailAddress::typed(&text), Ok(address.clone()));
            let received = EmailAddress::received(text.as_bytes());
            prop_assert_eq!(received.as_ref().map(Parsed::value), Ok(&address));
            prop_assert_eq!(received.map(|parsed| parsed.tolerances().len()), Ok(0));
        }

        #[test]
        fn whatever_typed_accepts_received_accepts_without_tolerance(
            text in address_text_strict(),
        ) {
            let typed = EmailAddress::typed(&text);
            prop_assert!(typed.is_ok(), "the strict text is typed");
            let received = EmailAddress::received(text.as_bytes());
            prop_assert_eq!(received.as_ref().map(Parsed::value), typed.as_ref());
            prop_assert_eq!(received.map(|parsed| parsed.tolerances().len()), Ok(0));
        }

        #[test]
        fn received_twice_changes_nothing_more(bytes in address_bytes()) {
            if let Ok(first) = EmailAddress::received(&bytes) {
                let text = first.value().to_text();
                let second = EmailAddress::received(text.as_bytes());
                prop_assert_eq!(second.as_ref().map(Parsed::value), Ok(first.value()));
                prop_assert_eq!(
                    second.map(|parsed| {
                        parsed.tolerances().iter().any(|tolerated| {
                            tolerated.tolerance().changes_text()
                        })
                    }),
                    Ok(false),
                );
            }
        }

        #[test]
        fn received_never_panics_on_any_bytes(
            bytes in prop_oneof![address_bytes(), proptest::collection::vec(any::<u8>(), 0..=1_100)],
        ) {
            // Whatever the bytes, every offset reported lies within them.
            match EmailAddress::received(&bytes) {
                Ok(parsed) => {
                    for tolerated in parsed.tolerances() {
                        prop_assert!(tolerated.offset().get() < bytes.len());
                    }
                }
                Err(problems) => {
                    for error in problems.iter() {
                        if let AddressError::NotUtf8 { offset } | AddressError::Syntax { offset } =
                            error
                        {
                            prop_assert!(offset.get() <= bytes.len());
                        }
                    }
                }
            }
        }
    }
}
