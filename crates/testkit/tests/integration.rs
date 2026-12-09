// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The test-support crate's own tests: what the trials built from directories of files name,
//! and how they pass and fail; and how the foreign parser's lines are read and compared with the
//! records of the messages it read, without starting it.

#![forbid(unsafe_code)]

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
mod warc {
    use zganda_testkit::warc::{WarcErrorKind, records};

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
    fn a_record_without_a_length_is_an_error() {
        let file = b"WARC/1.1\r\nWARC-Type: request\r\n\r\n\r\n\r\n";

        assert_eq!(failure_of(file), WarcErrorKind::NoContentLength);
    }
}
