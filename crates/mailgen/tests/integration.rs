// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The generator's tests: the bytes it writes pass our own checks, the same seed gives the same
//! bytes, the record describes the bytes as an independent parser reads them, and the first
//! messages of one seed are pinned.

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/checks.rs"]
mod checks;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use mailparse::{MailHeaderMap as _, ParsedMail};
    use zganda_mailgen::stream::{Tag, chance, stream};
    use zganda_mailgen::{Corpus, Encoding, Leaf, Mix, Multipart, Part, Record, Script, parent};

    use crate::checks::problems;

    /// The last second a message may be dated: 9999-12-31T23:59:59Z.
    const LAST_DATE: i64 = 253_402_300_799;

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

    /// The ancestors of message `index`, nearest first.
    fn ancestors(mix: &Mix, index: u64) -> Vec<u64> {
        std::iter::successors(parent(7, mix, index), |&above| parent(7, mix, above)).collect()
    }

    /// The leaves of a part, in depth-first order.
    fn leaves_of(part: &Part) -> Vec<&Leaf> {
        match part {
            Part::Leaf(leaf) => vec![leaf],
            Part::Multipart {
                subtype: Multipart::Alternative | Multipart::Mixed,
                parts,
            } => parts.iter().flat_map(leaves_of).collect(),
        }
    }

    fn attachment_count(part: &Part) -> usize {
        leaves_of(part)
            .into_iter()
            .filter(|leaf| leaf.file_name.is_some())
            .count()
    }

    #[test]
    fn message_zero_replies_to_nothing() {
        let mix = Mix::default();
        assert_eq!(parent(7, &mix, 0), None);
        let record = Corpus::new(7, mix).message(0).record;
        assert_eq!(record.in_reply_to, None);
        assert!(record.references.is_empty(), "{:?}", record.references);
    }

    #[test]
    fn a_reply_names_its_parent_and_the_chain_above_it() {
        let corpus = Corpus::new(7, Mix::default());
        let mix = Mix::default();
        let mut replies = 0_u32;
        for index in 0..1000 {
            let record = corpus.message(index).record;
            let Some(above) = parent(7, &mix, index) else {
                assert_eq!(record.in_reply_to, None, "message {index}");
                assert!(record.references.is_empty(), "message {index}");
                continue;
            };
            replies = replies.saturating_add(1);
            let parent_record = corpus.message(above).record;
            assert_eq!(
                record.in_reply_to.as_ref(),
                Some(&parent_record.message_id),
                "message {index}"
            );
            assert_eq!(
                record.references.last(),
                Some(&parent_record.message_id),
                "message {index}"
            );
            assert!(record.references.len() <= 12, "message {index}");
            let chain = ancestors(&mix, index);
            let expected = chain
                .iter()
                .take(12)
                .rev()
                .map(|&ancestor| corpus.message(ancestor).record.message_id)
                .collect::<Vec<_>>();
            assert_eq!(record.references, expected, "message {index}");
            let root = *chain.last().expect("a reply has a parent");
            assert_eq!(
                record.subject,
                format!("Re: {}", corpus.message(root).record.subject),
                "message {index}"
            );
            assert!(
                record.to.contains(&parent_record.from),
                "message {index}: the parent's sender is not among the recipients"
            );
            assert!(record.date > parent_record.date, "message {index}");
        }
        assert!(replies > 0, "no reply among the first thousand");
    }

    #[test]
    fn a_reply_near_the_last_index_is_dated_after_its_parent() {
        let corpus = Corpus::new(7, Mix::default());
        let mix = Mix::default();
        let mut replies = 0_u32;
        for index in u64::MAX - 300..=u64::MAX {
            let record = corpus.message(index).record;
            assert!(record.date <= LAST_DATE, "message {index}");
            if let Some(above) = parent(7, &mix, index) {
                replies = replies.saturating_add(1);
                let parent_date = corpus.message(above).record.date;
                assert!(record.date > parent_date, "message {index}");
            }
        }
        assert!(replies > 0, "no reply among the last indices");
    }

    #[test]
    fn the_first_index_past_the_spaced_ones_is_dated_where_their_windows_end() {
        // 2^29 indices, each with a window of 300 seconds, after 2000-01-01T00:00:00Z.
        let record = Corpus::new(7, Mix::default()).message(1 << 29).record;
        assert_eq!(
            record.date, 162_007_958_400,
            "the share of the remaining range is zero at its first index"
        );
    }

    #[test]
    fn an_event_of_no_chance_never_happens() {
        for index in 0..10 {
            let mut rng = stream(7, index, 0, Tag::Text);
            for _ in 0_u32..1_000 {
                assert!(!chance(&mut rng, 0), "an event of 0 per mille happened");
            }
        }
    }

    #[test]
    fn every_shape_occurs_in_the_first_thousand() {
        let corpus = Corpus::new(7, Mix::default());
        let mut plain = false;
        let mut alternative = false;
        let mut attachments = BTreeSet::new();
        let mut rfc_2231 = false;
        for index in 0..1000 {
            let message = corpus.message(index);
            match &message.record.body {
                Part::Leaf(leaf) => plain |= leaf.content_type == "text/plain",
                Part::Multipart {
                    subtype: Multipart::Alternative,
                    parts,
                } => {
                    alternative |= parts.iter().any(
                        |part| matches!(part, Part::Leaf(leaf) if leaf.content_type == "text/html"),
                    );
                }
                Part::Multipart {
                    subtype: Multipart::Mixed,
                    parts,
                } => {
                    let _: bool =
                        attachments.insert(parts.iter().map(attachment_count).sum::<usize>());
                }
            }
            rfc_2231 |= message
                .bytes
                .windows(b"filename*".len())
                .any(|window| window == b"filename*");
        }
        assert!(plain, "no plain message");
        assert!(alternative, "no multipart/alternative with HTML");
        for count in 1..=3 {
            assert!(
                attachments.contains(&count),
                "no multipart/mixed with {count} attachments"
            );
        }
        assert!(rfc_2231, "no RFC 2231 file name");
    }

    /// Compares a part as mailparse read it with the part the record describes, and its decoded
    /// bytes with the leaves the generator returned. Names the first difference.
    fn compare_part(
        parsed: &ParsedMail<'_>,
        part: &Part,
        leaves: &mut std::slice::Iter<'_, Vec<u8>>,
    ) -> Result<(), String> {
        match part {
            Part::Multipart { subtype, parts } => {
                let expected = match subtype {
                    Multipart::Alternative => "multipart/alternative",
                    Multipart::Mixed => "multipart/mixed",
                };
                if parsed.ctype.mimetype != expected {
                    return Err(format!(
                        "{} where {expected} was written",
                        parsed.ctype.mimetype
                    ));
                }
                if parsed.subparts.len() != parts.len() {
                    return Err(format!(
                        "{} parts where {} were written",
                        parsed.subparts.len(),
                        parts.len()
                    ));
                }
                parsed
                    .subparts
                    .iter()
                    .zip(parts)
                    .try_for_each(|(child, written)| compare_part(child, written, leaves))
            }
            Part::Leaf(leaf) => {
                if parsed.ctype.mimetype != leaf.content_type {
                    return Err(format!(
                        "{} where {} was written",
                        parsed.ctype.mimetype, leaf.content_type
                    ));
                }
                if let Some(charset) = &leaf.charset
                    && !parsed.ctype.charset.eq_ignore_ascii_case(charset)
                {
                    return Err(format!(
                        "charset {} where {charset} was written",
                        parsed.ctype.charset
                    ));
                }
                let file_name = parsed
                    .get_content_disposition()
                    .params
                    .get("filename")
                    .cloned();
                if file_name != leaf.file_name {
                    return Err(format!(
                        "file name {file_name:?} where {:?} was written",
                        leaf.file_name
                    ));
                }
                let decoded = parsed.get_body_raw().map_err(|error| error.to_string())?;
                let written = leaves
                    .next()
                    .ok_or("more leaves than the generator returned")?;
                if u64::try_from(decoded.len()).ok() != Some(leaf.decoded_length) {
                    return Err(format!(
                        "{} decoded octets where the record says {}",
                        decoded.len(),
                        leaf.decoded_length
                    ));
                }
                if &decoded != written {
                    return Err(format!("the decoded {} differs", leaf.content_type));
                }
                Ok(())
            }
        }
    }

    #[test]
    fn mailparse_reads_each_part_as_the_record_describes_it() {
        let corpus = Corpus::new(7, Mix::default());
        for index in (0..400).chain(1_000_000_000..1_000_000_050) {
            let message = corpus.message(index);
            let parsed = mailparse::parse_mail(&message.bytes)
                .unwrap_or_else(|error| panic!("message {index}: {error}"));
            assert_eq!(
                parsed.get_headers().get_first_value("Subject").as_ref(),
                Some(&message.record.subject),
                "message {index}"
            );
            let mut leaves = message.leaves.iter();
            if let Err(difference) = compare_part(&parsed, &message.record.body, &mut leaves) {
                panic!("message {index}: {difference}");
            }
            assert!(
                leaves.next().is_none(),
                "message {index}: fewer leaves than the generator returned"
            );
        }
    }

    #[test]
    fn the_first_messages_of_seed_seven_are_as_reviewed() {
        let corpus = Corpus::new(7, Mix::default());
        for index in 0..8 {
            insta::assert_binary_snapshot!(
                format!("seed_7_message_{index}.eml").as_str(),
                corpus.message(index).bytes
            );
        }
    }

    fn describe_address(address: &zganda_mailgen::Address) -> String {
        format!("{} <{}>", address.name, address.email)
    }

    /// The lines of a part tree, a part to a line, each child indented below its parent.
    fn describe_part(part: &Part, depth: usize, into: &mut Vec<String>) {
        let indent = "  ".repeat(depth);
        match part {
            Part::Multipart { subtype, parts } => {
                let name = match subtype {
                    Multipart::Alternative => "multipart/alternative",
                    Multipart::Mixed => "multipart/mixed",
                };
                into.push(format!("{indent}{name}"));
                for child in parts {
                    describe_part(child, depth.saturating_add(1), into);
                }
            }
            Part::Leaf(leaf) => {
                let fields = [
                    Some(leaf.content_type.clone()),
                    leaf.charset
                        .as_ref()
                        .map(|charset| format!("charset {charset}")),
                    Some(leaf.encoding.as_str().to_owned()),
                    leaf.file_name
                        .as_ref()
                        .map(|file_name| format!("file name {file_name}")),
                    Some(format!("{} octets", leaf.decoded_length)),
                ];
                into.push(format!(
                    "{indent}{}",
                    fields.into_iter().flatten().collect::<Vec<_>>().join(", ")
                ));
            }
        }
    }

    fn listed(items: &[String], separator: &str) -> String {
        if items.is_empty() {
            "none".to_owned()
        } else {
            items.join(separator)
        }
    }

    /// A record as text, one field a line and the parts indented, written for review.
    fn described(record: &Record) -> String {
        let addresses = |list: &[zganda_mailgen::Address]| {
            listed(&list.iter().map(describe_address).collect::<Vec<_>>(), ", ")
        };
        let mut lines = vec![
            format!("message {}", record.index),
            format!("  from: {}", describe_address(&record.from)),
            format!("  to: {}", addresses(&record.to)),
            format!("  cc: {}", addresses(&record.cc)),
            format!("  subject: {}", record.subject),
            format!("  date: {}", record.date),
            format!("  message id: {}", record.message_id),
            format!(
                "  in reply to: {}",
                record.in_reply_to.as_deref().unwrap_or("none")
            ),
            format!("  references: {}", listed(&record.references, " ")),
            format!("  mailbox: {}", record.mailbox.as_str()),
            format!(
                "  keywords: {}",
                listed(
                    &record
                        .keywords
                        .iter()
                        .map(|keyword| keyword.as_str().to_owned())
                        .collect::<Vec<_>>(),
                    " "
                )
            ),
            format!("  size: {}", record.size),
        ];
        describe_part(&record.body, 1, &mut lines);
        lines.push(String::new());
        lines.join("\n")
    }

    #[test]
    fn the_first_hundred_records_of_seed_seven_are_as_reviewed() {
        let corpus = Corpus::new(7, Mix::default());
        let text = (0..100)
            .map(|index| described(&corpus.message(index).record))
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("seed_7_records", text);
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
    use zganda_mailgen::{Corpus, Leaf, Mix, Multipart, Part, parent};

    use crate::checks::problems;

    /// The last second a message may be dated: 9999-12-31T23:59:59Z.
    const LAST_DATE: i64 = 253_402_300_799;

    /// The leaves of a part, in depth-first order.
    fn leaves_of(part: &Part) -> Vec<&Leaf> {
        match part {
            Part::Leaf(leaf) => vec![leaf],
            Part::Multipart {
                subtype: Multipart::Alternative | Multipart::Mixed,
                parts,
            } => parts.iter().flat_map(leaves_of).collect(),
        }
    }

    /// The part with every attachment's decoded length set to zero.
    fn without_attachment_lengths(part: &Part) -> Part {
        match part {
            Part::Leaf(leaf) if leaf.file_name.is_some() => Part::Leaf(Leaf {
                decoded_length: 0,
                ..leaf.clone()
            }),
            Part::Leaf(leaf) => Part::Leaf(leaf.clone()),
            Part::Multipart { subtype, parts } => Part::Multipart {
                subtype: *subtype,
                parts: parts.iter().map(without_attachment_lengths).collect(),
            },
        }
    }

    proptest! {
        // Each case makes up to 64 messages, so the fast group runs a quarter of the usual cases.
        // The environment's count replaces this one.
        #![proptest_config(ProptestConfig::with_cases(64))]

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
    }

    proptest! {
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

        #[test]
        fn a_reply_has_a_parent_with_a_lower_index(seed in any::<u64>(), index in any::<u64>()) {
            let mix = Mix::default();
            let corpus = Corpus::new(seed, mix.clone());
            let record = corpus.message(index).record;
            prop_assert!(record.date <= LAST_DATE);
            if let Some(above) = parent(seed, &mix, index) {
                prop_assert!(above < index);
                let parent_record = corpus.message(above).record;
                prop_assert_eq!(record.in_reply_to, Some(parent_record.message_id));
                prop_assert!(
                    record.date > parent_record.date,
                    "message {} dated {}, its parent {} dated {}",
                    index,
                    record.date,
                    above,
                    parent_record.date
                );
            } else {
                prop_assert_eq!(record.in_reply_to, None);
            }
        }

        #[test]
        fn a_heavier_attachment_mix_changes_no_header_and_no_text(
            seed in any::<u64>(),
            index in 0_u64..10_000,
        ) {
            let light = Corpus::new(seed, Mix::default()).message(index);
            let heavy_mix = Mix {
                attachment_size_max: Mix::default().attachment_size_max.saturating_mul(4),
                ..Mix::default()
            };
            let heavy = Corpus::new(seed, heavy_mix).message(index);
            let mut light_record = light.record.clone();
            let mut heavy_record = heavy.record.clone();
            light_record.size = 0;
            heavy_record.size = 0;
            light_record.body = without_attachment_lengths(&light_record.body);
            heavy_record.body = without_attachment_lengths(&heavy_record.body);
            prop_assert_eq!(light_record, heavy_record);
            let light_leaves = leaves_of(&light.record.body);
            prop_assert_eq!(light_leaves.len(), light.leaves.len());
            prop_assert_eq!(heavy.leaves.len(), light.leaves.len());
            for ((leaf, light_bytes), heavy_bytes) in
                light_leaves.iter().zip(&light.leaves).zip(&heavy.leaves)
            {
                if leaf.content_type.starts_with("text/") {
                    prop_assert_eq!(light_bytes, heavy_bytes);
                }
            }
        }
    }
}
