// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The test-support crate's own tests: what the trials built from directories of files name,
//! and how they pass and fail; how the foreign parser's lines are read and compared with the
//! records of the messages it read, without starting it; and what the shared generators promise.

#![forbid(unsafe_code)]

#[path = "integration/generators.rs"]
mod generators;
#[path = "integration/store_load.rs"]
mod store_load;
#[path = "integration/view_reference.rs"]
mod view_reference;
#[cfg(feature = "testing")]
#[path = "integration/view_scenarios.rs"]
mod view_scenarios;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use libtest_mimic::{Arguments, Conclusion, Trial};
    use zganda_mailgen::{Address, Corpus, Mix, Multipart, Part, Record};
    use zganda_testkit::files::{Directory, Presence, fuzz_trials, trials};
    use zganda_testkit::oracle::{
        Difference, OracleError, Seen, SeenAddress, SeenPart, Severity, Violation, differences,
        read_with, seen_in, serious, write,
    };

    /// A check that accepts every input.
    fn accept(_bytes: &[u8]) {}

    /// Runs the trials one at a time on this thread, printing only the summary.
    fn run_quietly(built: Vec<Trial>) -> Conclusion {
        let arguments = Arguments {
            quiet: true,
            test_threads: Some(1),
            ..Arguments::default()
        };
        libtest_mimic::run(&arguments, built)
    }

    fn names(built: &[Trial]) -> Vec<&str> {
        built.iter().map(Trial::name).collect()
    }

    fn corpus(path: &Path, check: fn(&[u8])) -> Directory<'_> {
        Directory {
            name: "corpus",
            path,
            presence: Presence::Required,
            check,
        }
    }

    #[test]
    fn each_file_of_a_directory_is_one_trial_named_for_it() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("b"), b"").unwrap();
        fs::write(dir.path().join("a"), b"").unwrap();

        let built = trials(&[corpus(dir.path(), accept)]);
        assert_eq!(
            names(&built),
            ["corpus::a", "corpus::b"],
            "one trial per file, in name order"
        );
        let conclusion = run_quietly(built);
        assert_eq!(
            (conclusion.num_passed, conclusion.num_failed),
            (2, 0),
            "both files pass a check that accepts everything"
        );
    }

    #[test]
    fn a_required_directory_with_no_file_is_one_failing_trial() {
        let dir = tempfile::tempdir().unwrap();

        let built = trials(&[corpus(dir.path(), accept)]);
        assert_eq!(
            names(&built),
            ["corpus::files"],
            "an empty directory is one trial"
        );
        assert_eq!(
            run_quietly(built).num_failed,
            1,
            "an empty directory that must hold files fails"
        );
    }

    #[test]
    fn a_required_directory_that_is_missing_is_one_failing_trial() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");

        let built = trials(&[corpus(&missing, accept)]);
        assert_eq!(
            names(&built),
            ["corpus::files"],
            "a missing directory is one trial"
        );
        assert_eq!(
            run_quietly(built).num_failed,
            1,
            "a missing directory that must hold files fails"
        );
    }

    #[test]
    fn an_optional_directory_that_is_missing_gives_no_trial() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");

        let built = trials(&[Directory {
            name: "regressions",
            path: &missing,
            presence: Presence::Optional,
            check: accept,
        }]);
        assert!(
            built.is_empty(),
            "a missing optional directory gives no trial"
        );
    }

    #[test]
    fn a_check_that_panics_fails_the_trial_of_that_file_alone() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a"), b"ok").unwrap();
        fs::write(dir.path().join("b"), b"x").unwrap();

        let built = trials(&[corpus(dir.path(), |bytes| {
            assert!(bytes.first() != Some(&b'x'), "the input starts with x");
        })]);
        let conclusion = run_quietly(built);
        assert_eq!(
            (conclusion.num_passed, conclusion.num_failed),
            (1, 1),
            "only the file the check refuses fails"
        );
    }

    #[test]
    fn a_file_is_handed_over_byte_for_byte() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("crlf"), b"4\r\n2\xff").unwrap();

        let built = trials(&[corpus(dir.path(), |bytes| {
            assert_eq!(
                bytes, b"4\r\n2\xff",
                "the check sees the file's exact bytes"
            );
        })]);
        let conclusion = run_quietly(built);
        assert_eq!(
            (conclusion.num_passed, conclusion.num_failed),
            (1, 0),
            "the bytes arrive unchanged"
        );
    }

    #[test]
    fn a_fuzz_target_with_seeds_alone_replays_its_seeds() {
        let fuzz = tempfile::tempdir().unwrap();
        let seeds = fuzz.path().join("seeds").join("target");
        fs::create_dir_all(&seeds).unwrap();
        fs::write(seeds.join("zero"), b"0").unwrap();

        let built = fuzz_trials(fuzz.path(), "target", accept);
        assert_eq!(
            names(&built),
            ["seeds::zero"],
            "a missing corpus and missing regressions give no trial"
        );
    }

    #[test]
    fn a_fuzz_target_replays_its_seeds_then_its_corpus_then_its_regressions() {
        let fuzz = tempfile::tempdir().unwrap();
        for (kind, file) in [
            ("seeds", "zero"),
            ("corpus", "0a69"),
            ("regressions", "crash-1"),
        ] {
            let dir = fuzz.path().join(kind).join("target");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(file), b"").unwrap();
        }

        let built = fuzz_trials(fuzz.path(), "target", accept);
        assert_eq!(
            names(&built),
            ["seeds::zero", "corpus::0a69", "regressions::crash-1"],
            "every saved input is one trial, named for its directory"
        );
    }

    #[test]
    fn a_fuzz_target_with_no_seed_is_one_failing_trial() {
        let fuzz = tempfile::tempdir().unwrap();
        let corpus = fuzz.path().join("corpus").join("target");
        fs::create_dir_all(&corpus).unwrap();
        fs::write(corpus.join("0a69"), b"").unwrap();

        let built = fuzz_trials(fuzz.path(), "target", accept);
        assert_eq!(
            names(&built),
            ["seeds::files", "corpus::0a69"],
            "the missing seeds are a trial of their own"
        );
        assert_eq!(
            run_quietly(built).num_failed,
            1,
            "a fuzz target must have seeds written by hand"
        );
    }

    /// The line the foreign parser printed for message 7 of seed 7, a reply of `multipart/mixed`
    /// with a text part and three attachments, with one violation added to its empty list.
    const LINE: &str = concat!(
        r#"{"file":"0000007.eml","subject":"Re: příběh straße","#,
        r#""from":[{"name":"Søren Lefèvre","address":"user448@example.org"}],"#,
        r#""to":[{"name":"Jürgen Müller","address":"user767@example.net"},"#,
        r#"{"name":"Łukasz Núñez","address":"user126@example.com"},"#,
        r#"{"name":"Zoë Müller","address":"user771@example.com"}],"#,
        r#""cc":[{"name":"Zoë Wałęsa","address":"user795@example.org"},"#,
        r#"{"name":"Søren Müller","address":"user226@example.com"}],"#,
        r#""date":946686969,"messageId":"0000000000000007.0000000000000007@zganda.example","#,
        r#""inReplyTo":"0000000000000006.0000000000000007@zganda.example","#,
        r#""references":["0000000000000006.0000000000000007@zganda.example"],"#,
        r#""body":{"type":"multipart/mixed","parts":["#,
        r#"{"type":"text/plain","charset":"utf-8","encoding":"base64","fileName":null,"#,
        r#""decodedLength":495},"#,
        r#"{"type":"image/png","charset":null,"encoding":"base64","#,
        r#""fileName":"smörgås.png","decodedLength":8197},"#,
        r#"{"type":"application/zip","charset":null,"encoding":"base64","#,
        r#""fileName":"año.zip","decodedLength":10816},"#,
        r#"{"type":"image/jpeg","charset":null,"encoding":"base64","#,
        r#""fileName":"café příběh.jpg","decodedLength":8837}]},"#,
        r#""violations":[{"name":"OversizedLine","severity":"Major"}]}"#,
        "\n",
    );

    fn person(name: &str, address: &str) -> SeenAddress {
        SeenAddress {
            name: name.to_owned(),
            address: address.to_owned(),
        }
    }

    fn attachment(content_type: &str, file_name: &str, decoded_length: u64) -> SeenPart {
        SeenPart::Leaf {
            content_type: content_type.to_owned(),
            charset: None,
            encoding: Some("base64".to_owned()),
            file_name: Some(file_name.to_owned()),
            decoded_length: Some(decoded_length),
        }
    }

    /// The part as the foreign parser would report it if it read exactly what the record says,
    /// written out field by field.
    fn seen_part(part: &Part) -> SeenPart {
        match part {
            Part::Multipart { subtype, parts } => SeenPart::Multipart {
                content_type: match subtype {
                    Multipart::Alternative => "multipart/alternative",
                    Multipart::Mixed => "multipart/mixed",
                }
                .to_owned(),
                parts: parts.iter().map(seen_part).collect(),
            },
            Part::Leaf(leaf) => SeenPart::Leaf {
                content_type: leaf.content_type.clone(),
                charset: leaf.charset.clone(),
                encoding: Some(leaf.encoding.as_str().to_owned()),
                file_name: leaf.file_name.clone(),
                decoded_length: Some(leaf.decoded_length),
            },
        }
    }

    fn seen_addresses(addresses: &[Address]) -> Vec<SeenAddress> {
        addresses
            .iter()
            .map(|address| person(&address.name, &address.email))
            .collect()
    }

    /// What the foreign parser would report for a message that agrees with its record.
    fn agreeing(record: &Record) -> Seen {
        Seen {
            index: record.index,
            subject: Some(record.subject.clone()),
            from: seen_addresses(std::slice::from_ref(&record.from)),
            to: seen_addresses(&record.to),
            cc: seen_addresses(&record.cc),
            date: Some(record.date),
            message_id: Some(record.message_id.clone()),
            in_reply_to: record.in_reply_to.clone(),
            references: record.references.clone(),
            body: Some(seen_part(&record.body)),
            violations: Vec::new(),
        }
    }

    #[test]
    fn a_line_the_oracle_prints_reads_as_seen() {
        let seen = seen_in(LINE.as_bytes(), 1).unwrap();
        let reply_to = "0000000000000006.0000000000000007@zganda.example";
        let expected = Seen {
            index: 7,
            subject: Some("Re: příběh straße".to_owned()),
            from: vec![person("Søren Lefèvre", "user448@example.org")],
            to: vec![
                person("Jürgen Müller", "user767@example.net"),
                person("Łukasz Núñez", "user126@example.com"),
                person("Zoë Müller", "user771@example.com"),
            ],
            cc: vec![
                person("Zoë Wałęsa", "user795@example.org"),
                person("Søren Müller", "user226@example.com"),
            ],
            date: Some(946_686_969),
            message_id: Some("0000000000000007.0000000000000007@zganda.example".to_owned()),
            in_reply_to: Some(reply_to.to_owned()),
            references: vec![reply_to.to_owned()],
            body: Some(SeenPart::Multipart {
                content_type: "multipart/mixed".to_owned(),
                parts: vec![
                    SeenPart::Leaf {
                        content_type: "text/plain".to_owned(),
                        charset: Some("utf-8".to_owned()),
                        encoding: Some("base64".to_owned()),
                        file_name: None,
                        decoded_length: Some(495),
                    },
                    attachment("image/png", "smörgås.png", 8197),
                    attachment("application/zip", "año.zip", 10_816),
                    attachment("image/jpeg", "café příběh.jpg", 8837),
                ],
            }),
            violations: vec![Violation {
                name: "OversizedLine".to_owned(),
                severity: Severity::Major,
            }],
        };
        assert_eq!(seen, [expected], "every field of the line is read");
    }

    /// The record of message 7 of seed 7, the message `LINE` was printed for.
    fn line_record() -> Record {
        Corpus::new(7, Mix::default()).message(7).record
    }

    #[test]
    fn the_line_the_oracle_printed_agrees_with_its_record() {
        let seen = seen_in(LINE.as_bytes(), 1).unwrap();
        let found = differences(&line_record(), &seen[0]);
        assert!(found.is_empty(), "no difference expected: {found:#?}");
    }

    /// A difference whose record value is `expected` and whose seen value is nothing.
    fn missing(field: &str, expected: &str) -> Difference {
        Difference {
            field: field.to_owned(),
            expected: expected.to_owned(),
            seen: "nothing".to_owned(),
        }
    }

    #[test]
    fn a_line_with_null_fields_reads_and_gives_differences() {
        let line = LINE
            .replace(r#""subject":"Re: příběh straße""#, r#""subject":null"#)
            .replace(
                r#""messageId":"0000000000000007.0000000000000007@zganda.example""#,
                r#""messageId":null"#,
            )
            .replace(
                r#""charset":"utf-8","encoding":"base64","fileName":null,"decodedLength":495"#,
                r#""charset":"utf-8","encoding":null,"fileName":null,"decodedLength":null"#,
            );
        let record = line_record();
        let seen = seen_in(line.as_bytes(), 1).unwrap();
        assert_eq!(
            differences(&record, &seen[0]),
            [
                missing("subject", "Re: příběh straße"),
                missing("message_id", &record.message_id),
                missing("body.parts[0].encoding", "base64"),
                missing("body.parts[0].decoded_length", "495"),
            ],
            "each null field is a difference, not a refused line"
        );
    }

    #[test]
    fn a_line_with_no_body_reads_and_gives_a_difference() {
        let (head, rest) = LINE.split_once(r#""body":"#).unwrap();
        let (_, tail) = rest.split_once(r#","violations":"#).unwrap();
        let line = format!(r#"{head}"body":null,"violations":{tail}"#);
        let seen = seen_in(line.as_bytes(), 1).unwrap();
        assert_eq!(
            differences(&line_record(), &seen[0]),
            [missing("body", "multipart/mixed of 4 parts")],
            "a missing body is a difference naming what the record holds"
        );
    }

    #[test]
    fn a_leaf_with_no_encoding_or_length_names_both_absences() {
        let multipart = line_record();
        let mut seen = agreeing(&multipart);
        seen.body = Some(SeenPart::Leaf {
            content_type: "text/plain".to_owned(),
            charset: None,
            encoding: None,
            file_name: None,
            decoded_length: None,
        });
        assert_eq!(
            differences(&multipart, &seen),
            [Difference {
                field: "body".to_owned(),
                expected: "multipart/mixed of 4 parts".to_owned(),
                seen: "a leaf of text/plain, charset nothing, no transfer encoding, file name \
                       nothing, no decoded length"
                    .to_owned(),
            }],
            "the leaf's absent fields are named"
        );
    }

    #[test]
    fn a_record_and_a_line_that_agrees_with_it_differ_in_nothing() {
        let record = Corpus::new(7, Mix::default()).message(3).record;
        let found = differences(&record, &agreeing(&record));
        assert!(found.is_empty(), "no difference expected: {found:#?}");
    }

    #[test]
    fn a_wrong_charset_is_named_with_both_values() {
        let record = Corpus::new(7, Mix::default()).message(3).record;
        let mut misread = record.clone();
        let Part::Leaf(leaf) = &mut misread.body else {
            panic!("message 3 of seed 7 is one text part");
        };
        leaf.charset = Some("iso-8859-1".to_owned());
        assert_eq!(
            differences(&record, &agreeing(&misread)),
            [Difference {
                field: "body.charset".to_owned(),
                expected: "utf-8".to_owned(),
                seen: "iso-8859-1".to_owned(),
            }],
            "the one difference names the field and both values"
        );
    }

    #[test]
    fn a_major_violation_is_serious_and_a_minor_one_is_not() {
        let record = Corpus::new(7, Mix::default()).message(3).record;
        let mut seen = agreeing(&record);
        let violation = |name: &str, severity| Violation {
            name: name.to_owned(),
            severity,
        };
        seen.violations = vec![
            violation("MissingMimeVersion", Severity::Minor),
            violation("OversizedLine", Severity::Major),
            violation("NulInHeader", Severity::Critical),
        ];
        let names: Vec<&str> = serious(&seen)
            .iter()
            .map(|found| found.name.as_str())
            .collect();
        assert_eq!(
            names,
            ["OversizedLine", "NulInHeader"],
            "Major and Critical are serious, Minor is not"
        );
    }

    #[test]
    fn reading_with_no_built_program_names_the_recipe() {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("Oracle.dll");
        let error = read_with(&program, dir.path()).unwrap_err();
        assert!(
            matches!(&error, OracleError::NotBuilt { path } if *path == program),
            "the error names the missing program: {error}"
        );
        assert!(
            error.to_string().contains("just oracle"),
            "the message names the recipe that builds it: {error}"
        );
    }

    #[test]
    fn reading_a_directory_with_no_message_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("Oracle.dll");
        fs::write(&program, b"").unwrap();
        fs::write(dir.path().join("notes.txt"), b"not a message").unwrap();
        let error = read_with(&program, dir.path()).unwrap_err();
        assert!(
            matches!(error, OracleError::NoMessage),
            "a directory with no .eml file is refused before the program runs: {error}"
        );
        assert_eq!(
            error.to_string(),
            "no message was given to the MimeKit program: the directory holds no .eml file",
            "the message says nothing was given"
        );
        let empty = seen_in(b"", 0).unwrap_err();
        assert!(
            matches!(empty, OracleError::NoMessage),
            "no file and no line is refused, not an empty pass: {empty}"
        );
    }

    #[test]
    fn fewer_lines_than_files_is_an_error() {
        for (output, files, lines) in [("", 1, 0), (LINE, 2, 1)] {
            let error = seen_in(output.as_bytes(), files).unwrap_err();
            let OracleError::Count {
                files: counted_files,
                lines: counted_lines,
            } = error
            else {
                panic!("{files} files and {lines} lines give a count error, not: {error}");
            };
            assert_eq!(
                (counted_files, counted_lines),
                (files, lines),
                "the error gives both numbers"
            );
        }
    }

    /// The text of the error that refuses `line`, the one line of a directory of one file.
    fn refusal(line: &str) -> String {
        let error = seen_in(line.as_bytes(), 1).unwrap_err();
        assert!(
            matches!(
                error,
                OracleError::Line {
                    number: 1,
                    error: _
                }
            ),
            "the first line is refused: {error}"
        );
        error.to_string()
    }

    #[test]
    fn a_file_name_other_than_seven_digits_and_eml_is_refused() {
        for name in ["12345678.eml", "123456.eml", "abcdefg.eml", "0000007.txt"] {
            let line = LINE.replace("0000007.eml", name);
            let column = line.find(",\"subject\"").unwrap();
            assert_eq!(
                refusal(&line),
                format!(
                    "line 1 of the MimeKit program: invalid value: string \"{name}\", expected a \
                     file name of seven digits and .eml at line 1 column {column}"
                ),
                "{name} names no message the program reads"
            );
        }
    }

    #[test]
    fn a_multipart_part_with_a_charset_or_a_file_name_is_refused() {
        let multipart = r#"{"type":"multipart/mixed","parts":["#;
        for field in [r#""charset":"utf-8","#, r#""fileName":"a.txt","#] {
            let line = LINE.replace(
                multipart,
                &format!(r#"{{"type":"multipart/mixed",{field}"parts":["#),
            );
            let column = line.find(r#","violations""#).unwrap();
            assert_eq!(
                refusal(&line),
                format!(
                    "line 1 of the MimeKit program: a part with parts has the fields of a leaf \
                     too at line 1 column {column}"
                ),
                "a multipart part carrying {field} is refused"
            );
        }
    }

    #[test]
    fn each_severity_is_written_as_mimekit_names_it() {
        assert_eq!(
            [Severity::Minor, Severity::Major, Severity::Critical].map(Severity::as_str),
            ["Minor", "Major", "Critical"],
            "the names are MimeKit's"
        );
    }

    #[test]
    fn a_difference_reads_as_the_field_then_both_values() {
        let difference = Difference {
            field: "body.parts[0].charset".to_owned(),
            expected: "utf-8".to_owned(),
            seen: "iso-8859-1".to_owned(),
        };
        assert_eq!(
            difference.to_string(),
            "body.parts[0].charset: the record says utf-8, MimeKit read iso-8859-1",
            "the field first, then the record's value, then MimeKit's"
        );
    }

    #[test]
    fn a_multipart_message_that_agrees_differs_in_nothing() {
        let record = Corpus::new(7, Mix::default()).message(7).record;
        assert!(
            matches!(
                record.body,
                Part::Multipart {
                    subtype: _,
                    parts: _
                }
            ),
            "message 7 of seed 7 is multipart"
        );
        let found = differences(&record, &agreeing(&record));
        assert!(found.is_empty(), "no difference expected: {found:#?}");
    }

    #[test]
    fn a_part_read_as_the_other_kind_names_both_kinds() {
        let multipart = Corpus::new(7, Mix::default()).message(7).record;
        let leaf = Corpus::new(7, Mix::default()).message(3).record;
        let mut as_leaf = agreeing(&multipart);
        as_leaf.body = agreeing(&leaf).body;
        assert_eq!(
            differences(&multipart, &as_leaf),
            [Difference {
                field: "body".to_owned(),
                expected: "multipart/mixed of 4 parts".to_owned(),
                seen: "a leaf of text/plain, charset utf-8, quoted-printable, file name nothing, \
                       837 octets"
                    .to_owned(),
            }],
            "a multipart part read as a leaf"
        );
        let mut as_multipart = agreeing(&leaf);
        as_multipart.body = agreeing(&multipart).body;
        assert_eq!(
            differences(&leaf, &as_multipart),
            [Difference {
                field: "body".to_owned(),
                expected: "a leaf of text/plain".to_owned(),
                seen: "multipart/mixed of 4 parts".to_owned(),
            }],
            "a leaf read as a multipart part"
        );
    }

    #[test]
    fn writing_a_range_reaching_eight_digits_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = Corpus::new(7, Mix::default());
        let error = write(dir.path(), &corpus, 9_999_999..10_000_001).unwrap_err();
        assert_eq!(
            error.to_string(),
            "index 10000000 has more than seven digits",
            "the first index past the limit is named"
        );
        assert_eq!(
            fs::read_dir(dir.path()).unwrap().count(),
            0,
            "nothing is written"
        );
    }

    #[test]
    fn writing_up_to_the_last_seven_digit_index_names_each_file_for_its_index() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = Corpus::new(7, Mix::default());
        for indices in [0..2, 9_999_999..10_000_000] {
            let records = write(dir.path(), &corpus, indices.clone()).unwrap();
            for (index, record) in indices.zip(&records) {
                assert_eq!(record.index, index, "the records are in index order");
                assert_eq!(
                    fs::read(dir.path().join(format!("{index:07}.eml"))).unwrap(),
                    corpus.message(index).bytes,
                    "message {index} is written whole under its seven digits"
                );
            }
        }
    }
}

#[cfg(test)]
/// One record. `Content-Length` is added, from the block, unless `headers` holds one.
fn record(headers: &[&str], block: &[u8]) -> Vec<u8> {
    let mut bytes = b"WARC/1.1\r\n".to_vec();
    for header in headers {
        bytes.extend_from_slice(header.as_bytes());
        bytes.extend_from_slice(b"\r\n");
    }
    if !headers
        .iter()
        .any(|header| header.to_ascii_lowercase().starts_with("content-length:"))
    {
        bytes.extend_from_slice(format!("Content-Length: {}\r\n", block.len()).as_bytes());
    }
    bytes.extend_from_slice(b"\r\n");
    bytes.extend_from_slice(block);
    bytes.extend_from_slice(b"\r\n\r\n");
    bytes
}

#[cfg(test)]
mod warc {
    use zganda_testkit::warc::{WarcErrorKind, records};

    use super::record;

    fn failure_of(bytes: &[u8]) -> WarcErrorKind {
        records(bytes).unwrap_err().kind
    }

    #[test]
    fn a_file_of_two_records_reads_as_two_records_in_order() {
        let mut file = record(&["WARC-Type: request"], b"first");
        file.extend(record(&["WARC-Type: response"], b"second"));

        let read = records(&file).unwrap();
        assert_eq!(read.len(), 2, "both records are found");
        assert_eq!(read[0].block, b"first", "the first record comes first");
        assert_eq!(read[0].header("WARC-Type"), Some(&b"request"[..]));
        assert_eq!(read[1].block, b"second", "the second record comes second");
        assert_eq!(read[1].header("WARC-Type"), Some(&b"response"[..]));
    }

    #[test]
    fn a_header_is_found_whatever_the_case_of_its_name() {
        let file = record(&["Content-Type: application/http;msgtype=request"], b"x");

        let read = records(&file).unwrap();
        assert_eq!(
            read[0].header("content-type"),
            Some(&b"application/http;msgtype=request"[..]),
            "a lower-case name finds Content-Type"
        );
        assert_eq!(
            read[0].header("Missing"),
            None,
            "an absent name finds nothing"
        );
    }

    #[test]
    fn an_empty_block_reads_as_a_record() {
        let file = record(&[], b"");

        let read = records(&file).unwrap();
        assert_eq!(read.len(), 1, "one record");
        assert_eq!(read[0].block, b"", "an empty block");
    }

    #[test]
    fn a_block_holding_a_blank_line_is_kept_whole() {
        let file = record(&[], b"a\r\n\r\nb");

        let read = records(&file).unwrap();
        assert_eq!(read.len(), 1, "the blank line does not end the record");
        assert_eq!(read[0].block, b"a\r\n\r\nb", "the block is kept whole");
    }

    #[test]
    fn a_header_value_that_is_not_utf8_keeps_its_bytes() {
        let mut file = b"WARC/1.1\r\nX-Raw: ".to_vec();
        file.extend_from_slice(b"\xff\xfe\r\nContent-Length: 0\r\n\r\n\r\n\r\n");

        let read = records(&file).unwrap();
        assert_eq!(
            read[0].header("X-Raw"),
            Some(&b"\xff\xfe"[..]),
            "the value is the bytes as written"
        );
    }

    #[test]
    fn a_header_continued_on_a_line_that_starts_with_a_blank_is_one_value() {
        let file = record(&["X-Long: first\r\n second\r\n\tthird"], b"x");

        let read = records(&file).unwrap();
        assert_eq!(
            read[0].header("X-Long"),
            Some(&b"first\r\n second\r\n\tthird"[..]),
            "the value runs over the continuation lines"
        );
        assert_eq!(read[0].block, b"x", "the block follows the whole header");
    }

    #[test]
    fn a_version_line_of_warc_one_point_zero_is_read() {
        let mut file = b"WARC/1.0\r\n".to_vec();
        file.extend_from_slice(&record(&["WARC-Type: request"], b"block")[b"WARC/1.1\r\n".len()..]);

        let read = records(&file).unwrap();
        assert_eq!(read.len(), 1, "one record");
        assert_eq!(read[0].block, b"block", "its block");
    }

    #[test]
    fn a_declared_length_past_the_end_is_an_error() {
        let file = record(&["Content-Length: 99"], b"short");

        assert_eq!(failure_of(&file), WarcErrorKind::LengthPastEnd);
    }

    #[test]
    fn a_declared_length_too_short_is_an_error() {
        let file = record(&["Content-Length: 2"], b"long block");

        assert_eq!(failure_of(&file), WarcErrorKind::NoRecordEnd);
    }

    #[test]
    fn a_length_of_two_to_the_sixty_second_is_an_error_without_allocating() {
        let file = record(&["Content-Length: 4611686018427387904"], b"x");

        assert_eq!(failure_of(&file), WarcErrorKind::LengthPastEnd);
    }

    #[test]
    fn a_file_with_bare_line_feeds_is_an_error() {
        let file = b"WARC/1.1\nContent-Length: 0\n\n\n\n";

        assert_eq!(failure_of(file), WarcErrorKind::BareLineFeed);
    }

    #[test]
    fn a_file_ending_straight_after_a_block_is_an_error() {
        let mut file = record(&[], b"block");
        file.truncate(file.len() - 4);

        assert_eq!(failure_of(&file), WarcErrorKind::NoRecordEnd);
    }

    #[test]
    fn an_empty_file_is_an_error() {
        assert_eq!(failure_of(b""), WarcErrorKind::Empty);
    }

    #[test]
    fn an_error_says_what_is_wrong_and_where() {
        let error = records(b"").unwrap_err();

        assert_eq!(error.to_string(), "the file is empty (at byte 0)");
    }

    #[test]
    fn a_record_without_a_length_is_an_error() {
        let file = b"WARC/1.1\r\nWARC-Type: request\r\n\r\n\r\n\r\n";

        assert_eq!(failure_of(file), WarcErrorKind::NoContentLength);
    }
}

#[cfg(test)]
mod register {
    use std::fs;
    use std::path::Path;

    use zganda_testkit::register::{
        Kind, PLACEHOLDER, Register, ServerTable, check_both_sides, check_recording, read_register,
        read_servers,
    };

    use super::record;

    /// A secret that no check may let through, and no problem line may repeat.
    const REAL: &str = "hunter2-a-real-password";

    /// The fields a warcinfo must hold, with `entries` as given.
    fn warcinfo(entries: &str) -> Vec<u8> {
        let fields = format!(
            "software: zganda\r\nserver: stalwart\r\nrelease: 1.2.4\r\n\
             image: stalwartlabs/stalwart:1.2.4\r\ndigest: sha256:0123\r\n\
             protocol: imap\r\nentries: {entries}\r\n"
        );
        record(
            &[
                "WARC-Type: warcinfo",
                "Content-Type: application/warc-fields",
            ],
            fields.as_bytes(),
        )
    }

    /// What a client sent, as a line protocol's record.
    fn client(text: &str) -> Vec<u8> {
        record(
            &[
                "WARC-Type: request",
                "Content-Type: application/x.zganda.imap-turn",
            ],
            text.as_bytes(),
        )
    }

    /// What a server sent back.
    fn server(text: &str) -> Vec<u8> {
        record(
            &[
                "WARC-Type: response",
                "Content-Type: application/x.zganda.imap-turn",
            ],
            text.as_bytes(),
        )
    }

    /// A file of a warcinfo that names no entry, then the records.
    fn file_of(records: &[Vec<u8>]) -> Vec<u8> {
        let mut bytes = warcinfo("");
        for part in records {
            bytes.extend_from_slice(part);
        }
        bytes
    }

    /// One fixture for each form in which a credential crosses the wire, with `credential` in
    /// the place of the secret. Each is a name and the records that follow the warcinfo.
    fn forms(credential: &str) -> Vec<(&'static str, Vec<Vec<u8>>)> {
        vec![
            (
                "HTTP Authorization",
                vec![client(&format!(
                    "GET /jmap/session HTTP/1.1\r\nHost: mail.example.test\r\n\
                     Authorization: Basic {credential}\r\n\r\n"
                ))],
            ),
            (
                "IMAP LOGIN",
                vec![client(&format!(
                    "a1 LOGIN alice@example.test {credential}\r\n"
                ))],
            ),
            (
                "IMAP AUTHENTICATE PLAIN continuation",
                vec![
                    client("a1 AUTHENTICATE PLAIN\r\n"),
                    server("+ \r\n"),
                    client(&format!("{credential}\r\n")),
                ],
            ),
            (
                "IMAP AUTHENTICATE PLAIN initial response",
                vec![client(&format!("a1 AUTHENTICATE PLAIN {credential}\r\n"))],
            ),
            (
                "SMTP AUTH PLAIN argument",
                vec![client(&format!("AUTH PLAIN {credential}\r\n"))],
            ),
            (
                "SMTP AUTH PLAIN after 334",
                vec![
                    client("AUTH PLAIN\r\n"),
                    server("334 \r\n"),
                    client(&format!("{credential}\r\n")),
                ],
            ),
            (
                "ManageSieve AUTHENTICATE",
                vec![client(&format!(
                    "AUTHENTICATE \"PLAIN\" \"{credential}\"\r\n"
                ))],
            ),
            (
                "ManageSieve AUTHENTICATE continuation",
                vec![
                    client("AUTHENTICATE \"PLAIN\"\r\n"),
                    server("\"\"\r\n"),
                    client(&format!("\"{credential}\"\r\n")),
                ],
            ),
        ]
    }

    /// Fixtures that cannot be checked, whatever the value, and so are refused.
    fn unchecked_forms() -> Vec<(&'static str, Vec<Vec<u8>>)> {
        vec![
            (
                "IMAP LOGIN with literals",
                vec![
                    client("a1 LOGIN {16}\r\n"),
                    server("+ Ready\r\n"),
                    client("alice@example.test {23}\r\n"),
                    server("+ Ready\r\n"),
                    client(&format!("{REAL}\r\n")),
                ],
            ),
            (
                "SMTP AUTH LOGIN",
                vec![
                    client("AUTH LOGIN\r\n"),
                    server("334 VXNlcm5hbWU6\r\n"),
                    client(&format!("{REAL}\r\n")),
                ],
            ),
            (
                "IMAP AUTHENTICATE XOAUTH2",
                vec![client(&format!("a1 AUTHENTICATE XOAUTH2 {REAL}\r\n"))],
            ),
        ]
    }

    #[test]
    fn a_sign_in_that_cannot_be_checked_is_refused() {
        for (name, records) in unchecked_forms() {
            let problems = check_recording(&file_of(&records));

            assert!(!problems.is_empty(), "{name} passes");
            assert!(
                problems.iter().all(|problem| !problem.contains(REAL)),
                "{name}: a problem repeats the secret"
            );
        }
    }

    #[test]
    fn an_untagged_line_before_the_continuation_does_not_end_the_wait() {
        let file = file_of(&[
            client("a1 AUTHENTICATE PLAIN\r\n"),
            server("* OK still working\r\n+ \r\n"),
            client(&format!("{REAL}\r\n")),
        ]);

        let problems = check_recording(&file);

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems.iter().all(|problem| !problem.contains(REAL)));
    }

    /// The fixtures whose name starts with `prefix`, built with `credential`.
    fn forms_named(prefix: &str, credential: &str) -> Vec<(&'static str, Vec<Vec<u8>>)> {
        forms(credential)
            .into_iter()
            .filter(|(name, _)| name.starts_with(prefix))
            .collect()
    }

    /// Asserts that each fixture of `prefix` is refused with a real value, once, without the
    /// value in the problem, and accepted with the placeholder.
    fn assert_refused_unless_placeholder(prefix: &str, how_many: usize) {
        let real = forms_named(prefix, REAL);
        assert_eq!(real.len(), how_many, "the fixtures of {prefix}");
        for (name, records) in real {
            let problems = check_recording(&file_of(&records));
            assert_eq!(problems.len(), 1, "{name} with a real value: {problems:?}");
            assert!(
                problems.iter().all(|problem| !problem.contains(REAL)),
                "{name}: a problem repeats the secret"
            );
        }
        for (name, records) in forms_named(prefix, PLACEHOLDER) {
            let problems = check_recording(&file_of(&records));
            assert!(
                problems.is_empty(),
                "{name} with the placeholder: {problems:?}"
            );
        }
    }

    const ENTRY: &str = r#"
[[entry]]
id = "jmap-james-query-total"
kind = "deviation"
server = "james"
seen = "3.9.1"
fixed = "3.9.2"
standard = "RFC 8620"
section = "5.5"
summary = "`Email/query` with `calculateTotal` true returns no `total`."
exchanges = ["jmap/email-query-total.james-3.9.1.warc"]
"#;

    #[test]
    fn a_register_entry_reads_with_every_field() {
        let register = read_register(ENTRY).unwrap();

        assert_eq!(register.entry.len(), 1);
        let entry = &register.entry[0];
        assert_eq!(entry.id, "jmap-james-query-total");
        assert_eq!(entry.kind, Kind::Deviation);
        assert_eq!(entry.server, "james");
        assert_eq!(entry.seen, "3.9.1");
        assert_eq!(entry.fixed.as_deref(), Some("3.9.2"));
        assert_eq!(entry.standard, "RFC 8620");
        assert_eq!(entry.section, "5.5");
        assert!(entry.summary.starts_with("`Email/query`"));
        assert_eq!(entry.exchanges, ["jmap/email-query-total.james-3.9.1.warc"]);
        assert_eq!(
            read_register(&ENTRY.replace("deviation", "limitation"))
                .unwrap()
                .entry[0]
                .kind,
            Kind::Limitation
        );
        assert_eq!(read_register("# no entry yet\n").unwrap().entry, []);
    }

    #[test]
    fn an_unknown_field_in_an_entry_is_refused() {
        let text = format!("{ENTRY}colour = \"blue\"\n");

        let error = read_register(&text).unwrap_err();

        assert!(
            error.to_string().contains("colour"),
            "the error names the field: {error}"
        );
    }

    #[test]
    fn a_recording_without_warcinfo_first_is_refused() {
        let file = record(&["WARC-Type: request"], b"a1 NOOP\r\n");

        let problems = check_recording(&file);

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("warcinfo"), "{problems:?}");
    }

    #[test]
    fn a_warcinfo_without_a_required_field_is_refused() {
        let file = record(
            &["WARC-Type: warcinfo"],
            b"server: stalwart\r\nrelease: 1.2.4\r\n",
        );

        let problems = check_recording(&file);

        for field in ["image", "digest", "protocol", "entries"] {
            assert!(
                problems.iter().any(|problem| problem.contains(field)),
                "{field} is named: {problems:?}"
            );
        }
        assert_eq!(problems.len(), 4, "{problems:?}");
    }

    #[test]
    fn a_basic_credential_other_than_the_placeholder_is_refused() {
        assert_refused_unless_placeholder("HTTP", 1);
    }

    #[test]
    fn an_imap_login_password_other_than_the_placeholder_is_refused() {
        assert_refused_unless_placeholder("IMAP LOGIN", 1);
    }

    #[test]
    fn an_imap_authenticate_plain_response_other_than_the_placeholder_is_refused() {
        assert_refused_unless_placeholder("IMAP AUTHENTICATE", 2);
    }

    #[test]
    fn an_smtp_auth_plain_argument_other_than_the_placeholder_is_refused() {
        assert_refused_unless_placeholder("SMTP", 2);
    }

    #[test]
    fn a_managesieve_authenticate_argument_other_than_the_placeholder_is_refused() {
        assert_refused_unless_placeholder("ManageSieve", 2);
    }

    #[test]
    fn an_authorization_value_with_no_scheme_and_no_space_is_refused() {
        let file = file_of(&[client(&format!(
            "GET / HTTP/1.1\r\nHost: mail.example.test\r\nAuthorization: {REAL}\r\n\r\n"
        ))]);

        let problems = check_recording(&file);

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems.iter().all(|problem| !problem.contains(REAL)));
    }

    #[test]
    fn every_credential_as_the_placeholder_passes() {
        let mut all = Vec::new();
        for (_, records) in forms(PLACEHOLDER) {
            all.extend(records);
        }

        assert_eq!(check_recording(&file_of(&all)), Vec::<String>::new());
    }

    #[test]
    fn a_line_after_a_refused_authentication_is_not_a_credential() {
        let file = file_of(&[
            client("a1 AUTHENTICATE PLAIN\r\n"),
            server("a1 NO not offered\r\n"),
            client("a2 NOOP\r\n"),
        ]);

        assert_eq!(check_recording(&file), Vec::<String>::new());
    }

    #[test]
    fn an_imap_login_with_a_literal_in_either_place_cannot_be_checked() {
        for line in [
            "a1 LOGIN {5} {7}\r\n",
            "a1 LOGIN {5} word\r\n",
            "a1 LOGIN alice {7}\r\n",
        ] {
            let problems = check_recording(&file_of(&[client(line)]));

            assert_eq!(problems.len(), 1, "{line}: {problems:?}");
            assert!(problems[0].contains("cannot be checked"), "{problems:?}");
        }
    }

    #[test]
    fn a_local_part_ending_in_a_mark_or_a_non_ascii_letter_does_not_hide_a_foreign_domain() {
        for address in [
            "a-@gmail.com",
            "a_@gmail.com",
            "a%@gmail.com",
            "a+@gmail.com",
            "a.@gmail.com",
            "zo\u{eb}@gmail.com",
        ] {
            let file = file_of(&[client(&format!("To: {address}\r\n"))]);

            let problems = check_recording(&file);

            assert_eq!(problems.len(), 1, "{address}: {problems:?}");
            assert!(
                problems[0].contains("not at a reserved domain"),
                "{address}: {problems:?}"
            );
        }
    }

    #[test]
    fn an_address_outside_the_reserved_domains_is_refused() {
        let file = file_of(&[client("a1 APPEND INBOX {20}\r\nTo: someone@gmail.com\r\n")]);

        let problems = check_recording(&file);

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            !problems[0].contains("gmail"),
            "the address is not repeated: {problems:?}"
        );
    }

    #[test]
    fn an_address_in_a_subdomain_of_a_reserved_domain_passes() {
        let file = file_of(&[client(
            "To: a@mail.example.test, b@EXAMPLE.org, c@localhost, d@x.invalid, {\"@type\": 1}\r\n",
        )]);

        assert_eq!(check_recording(&file), Vec::<String>::new());
    }

    #[test]
    fn a_domain_that_only_ends_like_a_reserved_one_is_refused() {
        let file = file_of(&[client("To: a@notexample.com\r\n")]);

        assert_eq!(check_recording(&file).len(), 1);
    }

    /// A server table naming these servers.
    fn table(names: &[&str]) -> ServerTable {
        let text: String = names
            .iter()
            .map(|name| ["[[server]]\nname = \"", name, "\"\n"].concat())
            .collect();
        read_servers(&text).unwrap()
    }

    /// A register of one deviation of `server` per `(id, exchange, fixed)`.
    fn register_of(entries: &[(&str, &str, &str, Option<&str>)]) -> Register {
        let blocks: Vec<String> = entries
            .iter()
            .map(|(id, server, exchange, fixed)| {
                let release = fixed.map_or_default(|release| format!("fixed = \"{release}\"\n"));
                format!(
                    "[[entry]]\nid = \"{id}\"\nkind = \"deviation\"\nserver = \"{server}\"\n\
                     seen = \"1.2.4\"\nstandard = \"RFC 1\"\nsection = \"1\"\nsummary = \"s\"\n\
                     exchanges = [\"{exchange}\"]\n{release}"
                )
            })
            .collect();
        read_register(&blocks.concat()).unwrap()
    }

    /// Writes a recording that names `entries` at `relative` under `corpus`.
    fn put(corpus: &Path, relative: &str, entries: &str) {
        let path = corpus.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, warcinfo(entries)).unwrap();
    }

    #[test]
    fn a_register_and_a_corpus_that_agree_pass() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "imap/x.stalwart.warc", "a");
        let register = register_of(&[("a", "stalwart", "imap/x.stalwart.warc", None)]);

        let problems = check_both_sides(&register, &table(&["stalwart"]), dir.path());

        assert_eq!(problems, Vec::<String>::new());
    }

    #[test]
    fn an_entry_naming_a_missing_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let register = register_of(&[("a", "stalwart", "imap/gone.stalwart.warc", None)]);

        let problems = check_both_sides(&register, &table(&["stalwart"]), dir.path());

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("imap/gone.stalwart.warc"),
            "{problems:?}"
        );
    }

    #[test]
    fn an_exchange_that_is_missing_is_said_not_to_exist() {
        let dir = tempfile::tempdir().unwrap();

        let problems = check_both_sides(
            &register_of(&[("a", "stalwart", "imap/gone.stalwart.warc", None)]),
            &table(&["stalwart"]),
            dir.path(),
        );

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("does not exist"), "{problems:?}");
    }

    #[test]
    fn an_exchange_that_is_a_directory_is_said_not_to_be_readable() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("imap")).unwrap();

        let problems = check_both_sides(
            &register_of(&[("a", "stalwart", "imap", None)]),
            &table(&["stalwart"]),
            dir.path(),
        );

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("cannot be read"), "{problems:?}");
    }

    #[test]
    fn a_corpus_directory_that_is_missing_holds_no_recording() {
        let dir = tempfile::tempdir().unwrap();

        let problems = check_both_sides(
            &register_of(&[]),
            &table(&["stalwart"]),
            &dir.path().join("absent"),
        );

        assert_eq!(problems, Vec::<String>::new());
    }

    #[test]
    fn a_file_in_the_place_of_the_corpus_directory_is_a_problem() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("file"), b"").unwrap();

        let problems = check_both_sides(
            &register_of(&[]),
            &table(&["stalwart"]),
            &dir.path().join("file"),
        );

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("the directory cannot be read"),
            "{problems:?}"
        );
    }

    #[test]
    fn a_recording_naming_an_unknown_entry_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "imap/x.stalwart.warc", "a,ghost");
        let register = register_of(&[("a", "stalwart", "imap/x.stalwart.warc", None)]);

        let problems = check_both_sides(&register, &table(&["stalwart"]), dir.path());

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("ghost"), "{problems:?}");
    }

    #[test]
    fn an_entry_whose_recording_does_not_name_it_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "imap/x.stalwart.warc", "");
        let register = register_of(&[("a", "stalwart", "imap/x.stalwart.warc", None)]);

        let problems = check_both_sides(&register, &table(&["stalwart"]), dir.path());

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("does not name it")
                && problems[0].contains("imap/x.stalwart.warc"),
            "{problems:?}"
        );
    }

    #[test]
    fn an_entry_with_no_recording_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let register = read_register(
            "[[entry]]\nid = \"a\"\nkind = \"deviation\"\nserver = \"stalwart\"\n\
             seen = \"1.2.4\"\nstandard = \"RFC 1\"\nsection = \"1\"\nsummary = \"s\"\n\
             exchanges = []\n",
        )
        .unwrap();

        let problems = check_both_sides(&register, &table(&["stalwart"]), dir.path());

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("no recording"), "{problems:?}");
    }

    #[test]
    fn an_entry_for_a_server_not_in_the_table_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "imap/x.stalwart.warc", "a");
        let register = register_of(&[("a", "stalwart", "imap/x.stalwart.warc", None)]);

        let problems = check_both_sides(&register, &table(&["dovecot"]), dir.path());

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("stalwart"), "{problems:?}");
    }

    #[test]
    fn an_identifier_used_twice_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "imap/x.stalwart.warc", "a");
        let register = register_of(&[
            ("a", "stalwart", "imap/x.stalwart.warc", None),
            ("a", "stalwart", "imap/x.stalwart.warc", None),
        ]);

        let problems = check_both_sides(&register, &table(&["stalwart"]), dir.path());

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("twice"), "{problems:?}");
    }

    #[test]
    fn a_fixed_entry_whose_recording_has_no_release_in_its_name_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "imap/x.stalwart.warc", "a");
        put(dir.path(), "imap/y.stalwart-1.2.4.warc", "b");
        let register = register_of(&[
            ("a", "stalwart", "imap/x.stalwart.warc", Some("1.3.0")),
            ("b", "stalwart", "imap/y.stalwart-1.2.4.warc", Some("1.3.0")),
        ]);

        let problems = check_both_sides(&register, &table(&["stalwart"]), dir.path());

        assert_eq!(problems.len(), 1, "only the first is refused: {problems:?}");
        assert!(problems[0].contains("imap/x.stalwart.warc"), "{problems:?}");
    }

    #[test]
    fn an_exchange_path_that_leaves_the_corpus_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let register = register_of(&[("a", "stalwart", "../outside.stalwart.warc", None)]);

        let problems = check_both_sides(&register, &table(&["stalwart"]), dir.path());

        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    #[test]
    fn the_repository_register_corpus_and_server_table_agree() {
        let servers = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../servers");
        let register =
            read_register(&fs::read_to_string(servers.join("deviations.toml")).unwrap()).unwrap();
        let table =
            read_servers(&fs::read_to_string(servers.join("servers.toml")).unwrap()).unwrap();

        let problems = check_both_sides(&register, &table, &servers.join("exchanges"));

        assert_eq!(problems, Vec::<String>::new());
    }
}

#[cfg(test)]
mod seed_mail {
    use std::fs;
    use std::process::Command;

    use serde_json::{Value, json};
    use zganda_mailgen::{Corpus, Mix};
    use zganda_testkit::seed_mail::write;

    const SEED: u64 = 3;

    fn lines(dir: &std::path::Path) -> Vec<Value> {
        fs::read_to_string(dir.join("records.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[test]
    fn each_message_has_a_file_and_one_record_line_in_index_order() {
        let dir = tempfile::tempdir().unwrap();

        write(dir.path(), SEED, 3..7).unwrap();

        let mut files: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name != "records.jsonl")
            .collect();
        files.sort();
        assert_eq!(
            files,
            ["0000003.eml", "0000004.eml", "0000005.eml", "0000006.eml"]
        );
        let indices: Vec<u64> = lines(dir.path())
            .iter()
            .map(|line| line["index"].as_u64().unwrap())
            .collect();
        assert_eq!(indices, [3, 4, 5, 6]);
    }

    #[test]
    fn a_record_line_names_the_mailbox_keywords_date_and_size_of_its_message() {
        let dir = tempfile::tempdir().unwrap();
        let message = Corpus::new(SEED, Mix::default()).message(5);
        let record = &message.record;

        write(dir.path(), SEED, 5..6).unwrap();

        let keywords: Vec<&str> = record
            .keywords
            .iter()
            .map(|keyword| keyword.as_str())
            .collect();
        assert_eq!(
            lines(dir.path()),
            [json!({
                "index": 5_u64,
                "file": "0000005.eml",
                "mailbox": record.mailbox.as_str(),
                "keywords": keywords,
                "date": record.date,
                "size": record.size,
            })]
        );
        assert_eq!(
            fs::read(dir.path().join("0000005.eml")).unwrap(),
            message.bytes
        );
    }

    /// The built program, which cargo names for the tests of the package that holds it.
    const PROGRAM: &str = env!("CARGO_BIN_EXE_seed-mail");

    #[test]
    fn the_program_writes_the_range_of_the_seed_it_is_given() {
        let dir = tempfile::tempdir().unwrap();
        let written = dir.path().join("made");
        let expected = tempfile::tempdir().unwrap();
        write(expected.path(), SEED, 5..8).unwrap();

        let status = Command::new(PROGRAM)
            .arg(&written)
            .args(["3", "5", "8"])
            .status()
            .unwrap();

        assert!(status.success());
        assert_eq!(lines(&written), lines(expected.path()));
        assert_eq!(
            fs::read(written.join("0000006.eml")).unwrap(),
            fs::read(expected.path().join("0000006.eml")).unwrap()
        );
    }

    #[test]
    fn the_program_given_other_than_a_directory_and_three_numbers_prints_its_usage() {
        for arguments in [
            vec![],
            vec!["dir", "3", "5"],
            vec!["dir", "3", "5", "8", "9"],
            vec!["dir", "x", "5", "8"],
            vec!["dir", "3", "x", "8"],
            vec!["dir", "3", "5", "x"],
        ] {
            let output = Command::new(PROGRAM).args(&arguments).output().unwrap();

            assert_eq!(output.status.code(), Some(2_i32), "{arguments:?}");
            assert_eq!(
                String::from_utf8_lossy(&output.stderr),
                "usage: seed-mail <dir> <seed> <start> <end>\n",
                "{arguments:?}"
            );
        }
    }

    #[test]
    fn the_program_given_a_range_it_refuses_says_so_and_fails() {
        let dir = tempfile::tempdir().unwrap();

        let output = Command::new(PROGRAM)
            .arg(dir.path())
            .args(["3", "9999999", "10000001"])
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(1_i32));
        assert!(String::from_utf8_lossy(&output.stderr).starts_with("seed-mail: "));
    }

    #[test]
    fn a_range_past_seven_digits_is_refused() {
        let dir = tempfile::tempdir().unwrap();

        let error = write(dir.path(), SEED, 9_999_999..10_000_001).unwrap_err();

        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    }
}
