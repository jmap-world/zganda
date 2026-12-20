// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Properties of local identifiers.

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::id::Id;
    use zganda_testkit::generators::id::id;

    proptest! {
        #[test]
        fn printing_then_parsing_gives_the_same_identifier(identifier in id::<()>()) {
            prop_assert_eq!(identifier.to_string().parse::<Id<()>>(), Ok(identifier));
        }

        #[test]
        fn ordering_agrees_with_the_number(first in id::<()>(), second in id::<()>()) {
            prop_assert_eq!(first.cmp(&second), first.get().cmp(&second.get()));
        }
    }
}
