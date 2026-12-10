// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Properties of the domain that draw their inputs from the shared generators. They live here and
//! not in the crate's unit tests: the testkit depends on this crate, and a unit-test build would
//! hold two copies of it, whose types are not the same type.

#[path = "integration/address.rs"]
mod address;
#[path = "integration/domain_name.rs"]
mod domain_name;
#[path = "integration/id.rs"]
mod id;
#[path = "integration/number.rs"]
mod number;
#[path = "integration/registry.rs"]
mod registry;
#[path = "integration/text.rs"]
mod text;

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::PlaceholderCount;
    use zganda_testkit::generators::placeholder_count;

    proptest! {
        #[test]
        fn printing_then_parsing_gives_the_same_count(count in placeholder_count()) {
            prop_assert_eq!(PlaceholderCount::parse(&count.to_string()), Ok(count));
        }
    }
}
