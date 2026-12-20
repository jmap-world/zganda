// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The slow group's test of the generator: a million messages, made in memory, each passing our
//! own checks, with no `Message-ID` repeated.

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/checks.rs"]
mod checks;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use zganda_mailgen::{Corpus, Mix};

    use crate::checks::problems;

    /// How many messages are made.
    const COUNT: u64 = 1_000_000;

    #[test]
    fn a_million_messages_pass_our_checks_and_have_unique_message_ids() {
        let corpus = Corpus::new(7, Mix::default());
        // Only the identifiers are kept: each message is dropped once it is checked, so the
        // memory used is that of a million short strings and not of a million messages.
        let count = usize::try_from(COUNT).unwrap();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for index in 0..COUNT {
            let message = corpus.message(index);
            let found = problems(&message.bytes);
            assert!(found.is_empty(), "message {index}: {}", found.join("; "));
            let id = message.record.message_id;
            assert!(
                seen.insert(id.clone()),
                "message {index}: the Message-ID {id} was used before"
            );
        }
        assert_eq!(seen.len(), count);
    }
}
