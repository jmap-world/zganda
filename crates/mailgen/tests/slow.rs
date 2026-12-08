// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The slow group's test of the generator: a million messages, made in memory, each passing our
//! own checks, with no `Message-ID` repeated.

#![forbid(unsafe_code)]

// Public because a private module fails two lints at once: `unreachable_pub` refuses `pub` on its
// function and `redundant_pub_crate` refuses `pub(crate)` inside a private module.
#[cfg(test)]
#[path = "support/checks.rs"]
pub mod checks;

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
        let capacity = usize::try_from(COUNT).unwrap();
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
        assert_eq!(seen.len(), capacity);
    }
}
