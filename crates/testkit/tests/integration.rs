// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The test-support crate's own tests: what the trials built from directories of files name,
//! and how they pass and fail.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use libtest_mimic::{Arguments, Conclusion, Trial};
    use zganda_testkit::files::{Directory, Presence, trials};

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
}
