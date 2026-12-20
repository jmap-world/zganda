// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The runner of the foreign mail parser, `MimeKit`, in the C# program under `oracle/`.
//!
//! The program shares no code with the generator. Generated messages are written to a
//! directory, the program reads them all in one run and prints one JSON line per message, and
//! each line is compared with the record its message was made from.

use std::fmt;
use std::fs;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use serde::{Deserialize, Deserializer};
use zganda_mailgen::{Address, Corpus, Leaf, Multipart, Part, Record};

/// The extension of a message file; the program reads `NNNNNNN.eml`, seven digits and this.
const EXTENSION: &str = "eml";
/// The first index whose file name would need an eighth digit, which the program does not read.
const INDEX_END: u64 = 10_000_000;

/// Writes messages `indices` of `corpus` into `dir`, each as `{index:07}.eml`, and returns their
/// records in index order. No message's bytes are kept, so a large range costs the records'
/// memory alone.
///
/// # Errors
///
/// A file cannot be written, or the range reaches beyond the seven digits a file name holds.
pub fn write(dir: &Path, corpus: &Corpus, indices: Range<u64>) -> io::Result<Vec<Record>> {
    if indices.end > INDEX_END {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "index {} has more than seven digits",
                indices.end.saturating_sub(1)
            ),
        ));
    }
    indices
        .map(|index| {
            let message = corpus.message(index);
            fs::write(dir.join(format!("{index:07}.{EXTENSION}")), &message.bytes)?;
            Ok(message.record)
        })
        .collect()
}

/// Runs the program once over every message file of `dir` and reads what it saw of each, in
/// file name order. The program is the one `just oracle` builds.
///
/// # Errors
///
/// The program is not built, `dir` holds no `.eml` file, the program cannot start or fails, a
/// line is not what it prints, or the number of lines differs from the number of `.eml` files.
pub fn read(dir: &Path) -> Result<Vec<Seen>, OracleError> {
    // `just oracle` builds the program under the repository's `target/oracle`, wherever Cargo
    // puts its own output.
    let program = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/oracle/bin/Oracle/release/Oracle.dll");
    read_with(&program, dir)
}

/// `read`, with the program at `program`: the tests name one that does not exist.
///
/// # Errors
///
/// As `read`.
#[doc(hidden)]
pub fn read_with(program: &Path, dir: &Path) -> Result<Vec<Seen>, OracleError> {
    if !program.is_file() {
        return Err(OracleError::NotBuilt {
            path: program.to_path_buf(),
        });
    }
    // Counted before the run, so that a directory with nothing to compare is refused without
    // starting the program.
    let files = message_files(dir).map_err(OracleError::Start)?;
    if files == 0 {
        return Err(OracleError::NoMessage);
    }
    let output = Command::new("dotnet")
        .arg(program)
        .arg(dir)
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .output()
        .map_err(OracleError::Start)?;
    if !output.status.success() {
        return Err(OracleError::Exit {
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    seen_in(&output.stdout, files)
}

/// The number of `.eml` files in `dir`.
fn message_files(dir: &Path) -> io::Result<usize> {
    let mut count: usize = 0;
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == EXTENSION)
        {
            count = count.strict_add(1);
        }
    }
    Ok(count)
}

/// Reads the program's output, one JSON object per line, for a directory of `files` message
/// files.
///
/// # Errors
///
/// `files` is zero, a line is not what the program prints, or the number of lines is not
/// `files`.
#[doc(hidden)]
pub fn seen_in(output: &[u8], files: usize) -> Result<Vec<Seen>, OracleError> {
    // A run that compared nothing must not pass as one that found no difference.
    if files == 0 {
        return Err(OracleError::NoMessage);
    }
    // Every line ends in a newline, so an empty output is no line at all, and the newline after
    // the last line starts none.
    let lines: Vec<&[u8]> = if output.is_empty() {
        Vec::new()
    } else {
        output
            .strip_suffix(b"\n")
            .unwrap_or(output)
            .split(|&byte| byte == b'\n')
            .collect()
    };
    if lines.len() != files {
        return Err(OracleError::Count {
            files,
            lines: lines.len(),
        });
    }
    (1_usize..)
        .zip(lines)
        .map(|(number, line)| {
            serde_json::from_slice(line).map_err(|error| OracleError::Line { number, error })
        })
        .collect()
}

/// What `MimeKit` read from one message file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Seen {
    /// The message's index, from its file name.
    #[serde(rename = "file", deserialize_with = "index_of_file")]
    pub index: u64,
    /// The subject, decoded, or `None` when the message has none.
    pub subject: Option<String>,
    /// The mailboxes of `From`.
    pub from: Vec<SeenAddress>,
    /// The mailboxes of `To`.
    pub to: Vec<SeenAddress>,
    /// The mailboxes of `Cc`.
    pub cc: Vec<SeenAddress>,
    /// The `Date`, in Unix seconds, or `None` when `MimeKit` finds none it can read.
    pub date: Option<i64>,
    /// The `Message-ID`, without its angle brackets, or `None` when `MimeKit` finds none.
    pub message_id: Option<String>,
    /// The `In-Reply-To`, without its angle brackets.
    pub in_reply_to: Option<String>,
    /// The `References`, in the order written, each without its angle brackets.
    pub references: Vec<String>,
    /// The root of the MIME tree, or `None` when `MimeKit` finds no body.
    pub body: Option<SeenPart>,
    /// Each way the message breaks the standards, as `MimeKit`'s parser reports it.
    pub violations: Vec<Violation>,
}

/// A mailbox as `MimeKit` read it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeenAddress {
    /// The display name, decoded.
    pub name: String,
    /// The address.
    pub address: String,
}

/// A node of the MIME tree as `MimeKit` read it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "LinePart")]
pub enum SeenPart {
    /// A part that holds parts.
    Multipart {
        /// The media type, such as `multipart/mixed`, without parameters.
        content_type: String,
        /// The parts, in the order written.
        parts: Vec<Self>,
    },
    /// A part that holds content.
    Leaf {
        /// The media type, without parameters.
        content_type: String,
        /// The `charset` parameter.
        charset: Option<String>,
        /// The `Content-Transfer-Encoding`, in lower case when `MimeKit` knows it, or `None` when
        /// the part has no such header.
        encoding: Option<String>,
        /// The file name, decoded.
        file_name: Option<String>,
        /// The length of the content once its transfer encoding is undone, in octets, or `None`
        /// when `MimeKit` holds no content for the part.
        decoded_length: Option<u64>,
    },
}

/// A part as the program writes it: one object for both kinds, told apart by `parts`, which
/// only a part that holds parts has. Every field of a leaf may be `null`, so that a part
/// `MimeKit` reads without one is a difference in the comparison and not a line refused.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LinePart {
    #[serde(rename = "type")]
    content_type: String,
    parts: Option<Vec<SeenPart>>,
    charset: Option<String>,
    encoding: Option<String>,
    file_name: Option<String>,
    decoded_length: Option<u64>,
}

impl TryFrom<LinePart> for SeenPart {
    type Error = &'static str;

    fn try_from(part: LinePart) -> Result<Self, Self::Error> {
        let LinePart {
            content_type,
            parts,
            charset,
            encoding,
            file_name,
            decoded_length,
        } = part;
        match parts {
            Some(children)
                if charset.is_none()
                    && encoding.is_none()
                    && file_name.is_none()
                    && decoded_length.is_none() =>
            {
                Ok(Self::Multipart {
                    content_type,
                    parts: children,
                })
            }
            Some(_) => Err("a part with parts has the fields of a leaf too"),
            None => Ok(Self::Leaf {
                content_type,
                charset,
                encoding,
                file_name,
                decoded_length,
            }),
        }
    }
}

/// One way a message breaks the standards, as `MimeKit` names and rates it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Violation {
    /// The name of `MimeKit`'s `MimeComplianceViolation`, such as `OversizedLine`.
    pub name: String,
    /// How `MimeKit` rates it.
    pub severity: Severity,
}

/// `MimeKit`'s `MimeComplianceSeverity`, by its names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Severity {
    /// Tolerated by nearly all software.
    Minor,
    /// Likely to cause interoperability problems.
    Major,
    /// Likely to make software read the message wrongly or not at all.
    Critical,
}

impl Severity {
    /// The level, as `MimeKit` names it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Minor => "Minor",
            Self::Major => "Major",
            Self::Critical => "Critical",
        }
    }
}

/// A field where what `MimeKit` read differs from the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The field, such as `subject` or `body.parts[1].charset`.
    pub field: String,
    /// The record's value, as text.
    pub expected: String,
    /// `MimeKit`'s value, as text.
    pub seen: String,
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: the record says {}, MimeKit read {}",
            self.field, self.expected, self.seen
        )
    }
}

/// Why the program's lines could not be read.
#[derive(Debug)]
pub enum OracleError {
    /// The program is not at `path`.
    NotBuilt {
        /// Where the program was looked for.
        path: PathBuf,
    },
    /// `dotnet` did not start, or the directory could not be listed.
    Start(io::Error),
    /// The directory holds no `.eml` file, so there is nothing to compare.
    NoMessage,
    /// The program failed.
    Exit {
        /// How it ended.
        status: ExitStatus,
        /// What it wrote to its standard error.
        stderr: String,
    },
    /// A line is not what the program prints.
    Line {
        /// The line's number, from 1.
        number: usize,
        /// What is wrong with it.
        error: serde_json::Error,
    },
    /// The program printed a number of lines other than one per message file.
    Count {
        /// The number of `.eml` files.
        files: usize,
        /// The number of lines.
        lines: usize,
    },
}

impl fmt::Display for OracleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotBuilt { path } => write!(
                f,
                "the MimeKit program is not built at {}: run `just oracle`",
                path.display()
            ),
            Self::Start(error) => write!(f, "the MimeKit program did not run: {error}"),
            Self::NoMessage => write!(
                f,
                "no message was given to the MimeKit program: the directory holds no .eml file"
            ),
            Self::Exit { status, stderr } => {
                write!(f, "the MimeKit program failed ({status}): {stderr}")
            }
            Self::Line { number, error } => {
                write!(f, "line {number} of the MimeKit program: {error}")
            }
            Self::Count { files, lines } => write!(
                f,
                "the MimeKit program printed {lines} lines for {files} message files"
            ),
        }
    }
}

// `source` keeps its default of none: `Display` already writes the text of the error a variant
// wraps, and a report that followed `source` too would print it twice.
impl std::error::Error for OracleError {}

/// Every field where `seen` differs from `record`: the index, the subject, the addresses, the
/// date, the three identifiers, and the part tree, field by field.
#[must_use]
pub fn differences(record: &Record, seen: &Seen) -> Vec<Difference> {
    let mut found = Vec::new();
    let mut compare = |field: &str, expected: String, actual: String| {
        if expected != actual {
            found.push(Difference {
                field: field.to_owned(),
                expected,
                seen: actual,
            });
        }
    };
    compare("index", record.index.to_string(), seen.index.to_string());
    compare(
        "subject",
        record.subject.clone(),
        optional(seen.subject.as_deref()),
    );
    compare(
        "from",
        addresses(std::slice::from_ref(&record.from)),
        seen_addresses(&seen.from),
    );
    compare("to", addresses(&record.to), seen_addresses(&seen.to));
    compare("cc", addresses(&record.cc), seen_addresses(&seen.cc));
    compare(
        "date",
        record.date.to_string(),
        seen.date
            .map_or_else(|| NONE.to_owned(), |date| date.to_string()),
    );
    compare(
        "message_id",
        record.message_id.clone(),
        optional(seen.message_id.as_deref()),
    );
    compare(
        "in_reply_to",
        optional(record.in_reply_to.as_deref()),
        optional(seen.in_reply_to.as_deref()),
    );
    compare(
        "references",
        record.references.join(" "),
        seen.references.join(" "),
    );
    match &seen.body {
        Some(body) => compare_parts("body", &record.body, body, &mut found),
        None => found.push(Difference {
            field: "body".to_owned(),
            expected: record_kind(&record.body),
            seen: NONE.to_owned(),
        }),
    }
    found
}

/// The violations `MimeKit` rates `Major` or `Critical`.
#[must_use]
pub fn serious(seen: &Seen) -> Vec<&Violation> {
    seen.violations
        .iter()
        .filter(|violation| matches!(violation.severity, Severity::Major | Severity::Critical))
        .collect()
}

/// How an absent value is written in a difference.
const NONE: &str = "nothing";

fn optional(value: Option<&str>) -> String {
    value.unwrap_or(NONE).to_owned()
}

fn addresses(list: &[Address]) -> String {
    list.iter()
        .map(|address| format!("{} <{}>", address.name, address.email))
        .collect::<Vec<_>>()
        .join(", ")
}

fn seen_addresses(list: &[SeenAddress]) -> String {
    list.iter()
        .map(|address| format!("{} <{}>", address.name, address.address))
        .collect::<Vec<_>>()
        .join(", ")
}

const fn multipart_type(subtype: Multipart) -> &'static str {
    match subtype {
        Multipart::Alternative => "multipart/alternative",
        Multipart::Mixed => "multipart/mixed",
    }
}

fn compare_parts(path: &str, record: &Part, seen: &SeenPart, found: &mut Vec<Difference>) {
    let mut compare = |field: &str, expected: String, actual: String| {
        if expected != actual {
            found.push(Difference {
                field: format!("{path}.{field}"),
                expected,
                seen: actual,
            });
        }
    };
    match (record, seen) {
        (
            Part::Multipart { subtype, parts },
            SeenPart::Multipart {
                content_type,
                parts: seen_parts,
            },
        ) => {
            compare(
                "type",
                multipart_type(*subtype).to_owned(),
                content_type.clone(),
            );
            compare(
                "parts",
                parts.len().to_string(),
                seen_parts.len().to_string(),
            );
            for (number, (part, seen_part)) in parts.iter().zip(seen_parts).enumerate() {
                compare_parts(&format!("{path}.parts[{number}]"), part, seen_part, found);
            }
        }
        (
            Part::Leaf(leaf),
            SeenPart::Leaf {
                content_type,
                charset,
                encoding,
                file_name,
                decoded_length,
            },
        ) => {
            let Leaf {
                content_type: expected_type,
                charset: expected_charset,
                encoding: expected_encoding,
                file_name: expected_name,
                decoded_length: expected_length,
            } = leaf;
            compare("type", expected_type.clone(), content_type.clone());
            compare(
                "charset",
                optional(expected_charset.as_deref()),
                optional(charset.as_deref()),
            );
            compare(
                "encoding",
                expected_encoding.as_str().to_owned(),
                optional(encoding.as_deref()),
            );
            compare(
                "file_name",
                optional(expected_name.as_deref()),
                optional(file_name.as_deref()),
            );
            compare(
                "decoded_length",
                expected_length.to_string(),
                decoded_length.map_or_else(|| NONE.to_owned(), |length| length.to_string()),
            );
        }
        (expected, actual) => found.push(Difference {
            field: path.to_owned(),
            expected: record_kind(expected),
            seen: seen_kind(actual),
        }),
    }
}

/// What a part of the record is, for a part that `MimeKit` read as the other kind.
fn record_kind(part: &Part) -> String {
    match part {
        Part::Multipart { subtype, parts } => {
            format!("{} of {} parts", multipart_type(*subtype), parts.len())
        }
        Part::Leaf(leaf) => format!("a leaf of {}", leaf.content_type),
    }
}

/// What a part `MimeKit` read is, for a part the record gives as the other kind.
fn seen_kind(part: &SeenPart) -> String {
    match part {
        SeenPart::Multipart {
            content_type,
            parts,
        } => format!("{content_type} of {} parts", parts.len()),
        SeenPart::Leaf {
            content_type,
            charset,
            encoding,
            file_name,
            decoded_length,
        } => format!(
            "a leaf of {content_type}, charset {}, {}, file name {}, {}",
            optional(charset.as_deref()),
            encoding.as_deref().unwrap_or("no transfer encoding"),
            optional(file_name.as_deref()),
            decoded_length.map_or_else(
                || "no decoded length".to_owned(),
                |length| format!("{length} octets")
            ),
        ),
    }
}

/// The index in a file name `NNNNNNN.eml`.
fn index_of_file<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    let file = String::deserialize(deserializer)?;
    file.strip_suffix(".eml")
        .filter(|digits| digits.len() == 7 && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse().ok())
        .ok_or_else(|| {
            serde::de::Error::invalid_value(
                serde::de::Unexpected::Str(&file),
                &"a file name of seven digits and .eml",
            )
        })
}
