// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Domain names: the conformance tests of UTS #46, and their properties.

#[cfg(test)]
mod tests {
    use zganda_domain::domain_name::DomainName;

    /// The conformance tests of UTS #46 at the Unicode version of the locked IDNA data. The file
    /// is compiled in, as the domain's tests read no files.
    const IDNA_TESTS: &str = include_str!("../data/IdnaTestV2.txt");

    /// The number of test lines in that file, so that a file cut short, or lines the reader
    /// passes over, fail the test.
    const IDNA_TEST_ROWS: usize = 6_396;

    /// A column's text with `\uXXXX` and `\x{XXXX}` escapes replaced by their characters, and
    /// `""` read as the empty string, or `None` when an escape names a surrogate, which a Rust
    /// string cannot hold.
    fn unescape(column: &str) -> Option<String> {
        code_points(column)
            .into_iter()
            .map(char::from_u32)
            .collect()
    }

    /// The code points a column's text names, each escape read as the one it names.
    fn code_points(column: &str) -> Vec<u32> {
        if column == "\"\"" {
            return Vec::new();
        }
        let mut codes = Vec::new();
        let mut rest = column;
        while let Some((before, escape)) = rest.split_once('\\') {
            codes.extend(before.chars().map(u32::from));
            let (hex, after) = escape.strip_prefix("x{").map_or_else(
                || {
                    escape
                        .strip_prefix('u')
                        .and_then(|four| four.split_at_checked(4))
                        .expect("an escape is \\uXXXX or \\x{X…}")
                },
                |braced| braced.split_once('}').expect("a \\x{ escape is closed"),
            );
            codes.push(u32::from_str_radix(hex, 16).expect("an escape holds hexadecimal"));
            rest = after;
        }
        codes.extend(rest.chars().map(u32::from));
        codes
    }

    /// One line's columns without its comment, or `None` for a line that holds no test.
    fn columns(line: &str) -> Option<Vec<&str>> {
        let data = line.split_once('#').map_or(line, |(data, _comment)| data);
        if data.trim().is_empty() {
            return None;
        }
        let columns: Vec<&str> = data.split(';').map(str::trim).collect();
        assert_eq!(columns.len(), 7, "a test line has seven columns: {line}");
        Some(columns)
    }

    #[test]
    fn idna_conformance() {
        let mut rows = 0_usize;
        for line in IDNA_TESTS.lines() {
            let Some(columns) = columns(line) else {
                continue;
            };
            // A blank toAsciiNStatus is toUnicodeStatus; `[]` is an explicit empty status.
            let status = if columns[4].is_empty() {
                columns[2]
            } else {
                columns[4]
            };
            let has_error = !status.is_empty() && status != "[]";
            rows += 1;
            // A source holding a lone surrogate is not text, so no caller can hand it to
            // `typed`: the type system refuses it. The file must mark it as an error.
            let Some(source) = unescape(columns[0]) else {
                assert!(
                    has_error,
                    "line {line:?} is not text, so it must be an error"
                );
                continue;
            };
            // A blank toUnicode is the source, and a blank toAsciiN is toUnicode.
            let to_unicode = if columns[1].is_empty() {
                source.clone()
            } else {
                unescape(columns[1]).expect("the output of an accepted source is text")
            };
            let to_ascii = if columns[3].is_empty() {
                to_unicode
            } else {
                unescape(columns[3]).expect("the output of an accepted source is text")
            };
            let typed = DomainName::typed(&source);
            // The file's statuses are those of the default options, under which a length the
            // DNS refuses and a dot at the end are no errors; this type verifies both.
            let refused_by_length = !idna::uts46::verify_dns_length(&to_ascii, false);
            if has_error || refused_by_length || to_ascii.ends_with('.') {
                assert!(
                    typed.is_err(),
                    "line {line:?} must be refused, but gave {:?}",
                    typed.map(|name| name.as_ascii().to_owned()),
                );
            } else {
                assert_eq!(
                    typed.as_ref().map(DomainName::as_ascii),
                    Ok(to_ascii.to_lowercase().as_str()),
                    "line {line:?}",
                );
            }
        }
        assert_eq!(rows, IDNA_TEST_ROWS, "every test line of the file is run");
    }
}

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::domain_name::DomainName;
    use zganda_testkit::generators::domain_name::domain_name;

    proptest! {
        #[test]
        fn the_ascii_form_reads_back(name in domain_name()) {
            prop_assert_eq!(DomainName::typed(name.as_ascii()), Ok(name));
        }

        #[test]
        fn the_unicode_form_reads_back_to_the_same_name(name in domain_name()) {
            prop_assert_eq!(DomainName::typed(&name.to_unicode()), Ok(name));
        }
    }
}
