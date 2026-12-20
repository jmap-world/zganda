// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The slow group's test of the generated mail against a parser that shares no code with it:
//! `MimeKit`, run once over twenty thousand messages. It needs the program `just oracle` builds.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use zganda_mailgen::{Corpus, Mix};
    use zganda_testkit::oracle::{differences, read, serious, write};

    /// How many messages `MimeKit` reads.
    const COUNT: u64 = 20_000;
    /// How many problems a failure lists.
    const SHOWN: usize = 20;

    #[test]
    fn mimekit_reads_twenty_thousand_messages_as_their_records_say() {
        let dir = tempfile::tempdir().unwrap();
        let records = write(dir.path(), &Corpus::new(7, Mix::default()), 0..COUNT).unwrap();
        let seen = read(dir.path()).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(seen.len(), records.len(), "one line per message");

        let problems: Vec<String> = records
            .iter()
            .zip(&seen)
            .flat_map(|(record, line)| {
                let index = record.index;
                let differing = differences(record, line)
                    .into_iter()
                    .map(move |difference| format!("message {index}: {difference}"));
                let violations = serious(line).into_iter().map(move |violation| {
                    format!(
                        "message {index}: MimeKit reports {} ({})",
                        violation.name,
                        violation.severity.as_str()
                    )
                });
                differing.chain(violations).collect::<Vec<_>>()
            })
            .collect();
        assert!(
            problems.is_empty(),
            "problems found: {}; the first {}:\n{}",
            problems.len(),
            SHOWN.min(problems.len()),
            problems
                .iter()
                .take(SHOWN)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}
