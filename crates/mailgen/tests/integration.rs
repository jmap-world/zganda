// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The generator's tests: the bytes it writes pass our own checks, the same seed gives the same
//! bytes, and the record describes the bytes.

#![forbid(unsafe_code)]

// Public because a private module fails two lints at once: `unreachable_pub` refuses `pub` on its
// function and `redundant_pub_crate` refuses `pub(crate)` inside a private module.
#[cfg(test)]
#[path = "support/checks.rs"]
pub mod checks;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use zganda_mailgen::{Corpus, Encoding, Mix, Multipart, Part, Record, Script};

    use crate::checks::problems;

    /// The indices the checks run over: the first messages, some from the middle of a large
    /// corpus, and the last indices there are.
    fn checked_indices() -> impl Iterator<Item = u64> {
        (0..300)
            .chain(1_000_000..1_000_050)
            .chain(u64::MAX - 5..=u64::MAX)
    }

    /// The script a text is written in, read from the characters it holds. The words of each
    /// script are chosen so that this reading is unambiguous.
    fn script_of(text: &str) -> Script {
        let has = |low: char, high: char| text.chars().any(|c| (low..=high).contains(&c));
        if has('\u{3040}', '\u{30FF}') {
            Script::Japanese
        } else if has('\u{4E00}', '\u{9FFF}') {
            Script::Chinese
        } else if has('\u{0600}', '\u{06FF}') {
            Script::Arabic
        } else if has('\u{0590}', '\u{05FF}') {
            Script::Hebrew
        } else if has('\u{0400}', '\u{04FF}') {
            Script::Cyrillic
        } else if has('\u{00C0}', '\u{024F}') {
            Script::LatinDiacritics
        } else {
            Script::Latin
        }
    }

    /// Whether a domain is one RFC 2606 reserves: a reserved top-level name, or one of the three
    /// second-level example names.
    fn is_reserved(domain: &str) -> bool {
        [".example", ".test", ".invalid"]
            .iter()
            .any(|top| domain.ends_with(top))
            || ["example.com", "example.net", "example.org"].contains(&domain)
    }

    fn domain_of(address: &str) -> &str {
        address.rsplit_once('@').map_or("", |(_, domain)| domain)
    }

    fn leaf_encodings(part: &Part, into: &mut BTreeSet<&'static str>) {
        match part {
            Part::Leaf(leaf) => {
                let _: bool = into.insert(leaf.encoding.as_str());
            }
            Part::Multipart {
                subtype: Multipart::Alternative | Multipart::Mixed,
                parts,
            } => {
                for child in parts {
                    leaf_encodings(child, into);
                }
            }
        }
    }

    fn addresses(record: &Record) -> impl Iterator<Item = &str> {
        std::iter::once(&record.from)
            .chain(&record.to)
            .chain(&record.cc)
            .map(|address| address.email.as_str())
    }

    #[test]
    fn every_message_passes_our_checks() {
        let corpus = Corpus::new(7, Mix::default());
        for index in checked_indices() {
            let found = problems(&corpus.message(index).bytes);
            assert!(found.is_empty(), "message {index}: {}", found.join("; "));
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_bytes() {
        let first = Corpus::new(7, Mix::default());
        let second = Corpus::new(7, Mix::default());
        for index in 0..100 {
            assert!(
                first.message(index).bytes == second.message(index).bytes,
                "message {index} differs between two corpora of seed 7"
            );
        }
    }

    #[test]
    fn another_seed_gives_other_bytes() {
        let seven = Corpus::new(7, Mix::default()).message(0);
        let eight = Corpus::new(8, Mix::default()).message(0);
        assert!(
            seven.bytes != eight.bytes,
            "seeds 7 and 8 give the same message 0"
        );
    }

    #[test]
    fn the_record_size_is_the_length_of_the_bytes() {
        let corpus = Corpus::new(7, Mix::default());
        for index in 0..100 {
            let message = corpus.message(index);
            assert_eq!(
                Some(message.record.size),
                u64::try_from(message.bytes.len()).ok(),
                "message {index}"
            );
        }
    }

    #[test]
    fn every_address_is_under_a_reserved_domain() {
        let corpus = Corpus::new(7, Mix::default());
        for index in checked_indices() {
            let record = corpus.message(index).record;
            for address in addresses(&record) {
                assert!(
                    is_reserved(domain_of(address)),
                    "message {index}: {address} is not under a reserved domain"
                );
            }
            assert!(
                is_reserved(domain_of(&record.message_id)),
                "message {index}: Message-ID {} is not under a reserved domain",
                record.message_id
            );
        }
    }

    #[test]
    fn every_script_and_encoding_occurs_in_the_first_thousand() {
        let corpus = Corpus::new(7, Mix::default());
        let mut scripts = Vec::new();
        let mut encodings = BTreeSet::new();
        for index in 0..1000 {
            let record = corpus.message(index).record;
            let script = script_of(&record.subject);
            if !scripts.contains(&script) {
                scripts.push(script);
            }
            leaf_encodings(&record.body, &mut encodings);
        }
        for script in [
            Script::Latin,
            Script::LatinDiacritics,
            Script::Cyrillic,
            Script::Arabic,
            Script::Hebrew,
            Script::Chinese,
            Script::Japanese,
        ] {
            assert!(scripts.contains(&script), "no subject in {}", name(script));
        }
        for encoding in [
            Encoding::SevenBit,
            Encoding::QuotedPrintable,
            Encoding::Base64,
        ] {
            assert!(
                encodings.contains(encoding.as_str()),
                "no leaf in {}",
                encoding.as_str()
            );
        }
    }

    /// A script's name for a failure message.
    const fn name(script: Script) -> &'static str {
        match script {
            Script::Latin => "Latin",
            Script::LatinDiacritics => "Latin with diacritics",
            Script::Cyrillic => "Cyrillic",
            Script::Arabic => "Arabic",
            Script::Hebrew => "Hebrew",
            Script::Chinese => "Chinese",
            Script::Japanese => "Japanese",
        }
    }
}

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_mailgen::{Corpus, Mix};

    use crate::checks::problems;

    proptest! {
        #[test]
        fn a_message_made_alone_equals_the_same_index_of_a_run(
            seed in any::<u64>(),
            index in 0_u64..64,
        ) {
            let corpus = Corpus::new(seed, Mix::default());
            // Every message of the run is made, in order, before the one compared.
            let mut last = None;
            for earlier in 0..=index {
                last = Some(corpus.message(earlier));
            }
            let alone = Corpus::new(seed, Mix::default()).message(index);
            prop_assert_eq!(last, Some(alone));
        }

        #[test]
        fn every_seed_gives_messages_that_pass_our_checks(
            seed in any::<u64>(),
            index in 0_u64..64,
        ) {
            let found = problems(&Corpus::new(seed, Mix::default()).message(index).bytes);
            prop_assert!(
                found.is_empty(),
                "seed {}, message {}: {}",
                seed,
                index,
                found.join("; ")
            );
        }
    }
}
