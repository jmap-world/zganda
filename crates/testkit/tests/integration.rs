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
        read_with, seen_in, serious,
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
            encoding: "base64".to_owned(),
            file_name: Some(file_name.to_owned()),
            decoded_length,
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
                encoding: leaf.encoding.as_str().to_owned(),
                file_name: leaf.file_name.clone(),
                decoded_length: leaf.decoded_length,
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
            subject: record.subject.clone(),
            from: seen_addresses(std::slice::from_ref(&record.from)),
            to: seen_addresses(&record.to),
            cc: seen_addresses(&record.cc),
            date: Some(record.date),
            message_id: record.message_id.clone(),
            in_reply_to: record.in_reply_to.clone(),
            references: record.references.clone(),
            body: seen_part(&record.body),
            violations: Vec::new(),
        }
    }

    #[test]
    fn a_line_the_oracle_prints_reads_as_seen() {
        let seen = seen_in(LINE.as_bytes(), 1).unwrap();
        let reply_to = "0000000000000006.0000000000000007@zganda.example";
        let expected = Seen {
            index: 7,
            subject: "Re: příběh straße".to_owned(),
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
            message_id: "0000000000000007.0000000000000007@zganda.example".to_owned(),
            in_reply_to: Some(reply_to.to_owned()),
            references: vec![reply_to.to_owned()],
            body: SeenPart::Multipart {
                content_type: "multipart/mixed".to_owned(),
                parts: vec![
                    SeenPart::Leaf {
                        content_type: "text/plain".to_owned(),
                        charset: Some("utf-8".to_owned()),
                        encoding: "base64".to_owned(),
                        file_name: None,
                        decoded_length: 495,
                    },
                    attachment("image/png", "smörgås.png", 8197),
                    attachment("application/zip", "año.zip", 10_816),
                    attachment("image/jpeg", "café příběh.jpg", 8837),
                ],
            },
            violations: vec![Violation {
                name: "OversizedLine".to_owned(),
                severity: Severity::Major,
            }],
        };
        assert_eq!(seen, [expected], "every field of the line is read");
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
}
