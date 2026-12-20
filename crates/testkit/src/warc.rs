// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A reader of WARC files, the format that holds the recorded exchanges of the live tests.
//!
//! The grammar is ISO 28500:2017 §5, which is the grammar of WARC 1.1 and, for what is read here,
//! of WARC 1.0. A record is a version line, header lines, an empty line, a block of exactly
//! `Content-Length` bytes, and two CRLFs. A file is one or more records.
//!
//! Every slice of a result points into the input: nothing is copied, and a header value keeps its
//! bytes, whatever they are. A header whose line is continued on the next line (one that starts
//! with a space or a tab) has the line ends and the white space of the continuation in its value;
//! the leading blanks after the colon, and no others, are dropped.
//!
//! There is no printer in Rust: the recorder in `tools/exchanges.ts` writes the files, so the
//! rule of `docs/Parsing.md` that ties a printer to its parser has nothing to hold here.

use std::fmt;

use winnow::combinator::alt;
use winnow::prelude::*;
use winnow::token::{literal, rest, take_till, take_while};

/// The most digits a `Content-Length` may have. Nineteen digits always fit a `u64`, so the number
/// is never wrapped, and the length is compared with the bytes left before it is used.
const MAX_LENGTH_DIGITS: usize = 19;

/// One record of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record<'a> {
    /// The header lines, in the order they were written.
    pub headers: Vec<Header<'a>>,
    /// The block: exactly the bytes `Content-Length` declared.
    pub block: &'a [u8],
}

/// One header line, with the lines that continue it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header<'a> {
    /// The field name, as written.
    pub name: &'a [u8],
    /// The field value, as written, without the blanks after the colon.
    pub value: &'a [u8],
}

impl<'a> Record<'a> {
    /// The first header of that name, compared without regard to ASCII case.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&'a [u8]> {
        self.headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name.as_bytes()))
            .map(|header| header.value)
    }
}

/// What was wrong with a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarcErrorKind {
    /// There is no byte at all.
    Empty,
    /// A record does not start with `WARC/1.1` or `WARC/1.0` and a CRLF.
    Version,
    /// A header line has no name, no colon or no line end, or a continuation has nothing to
    /// continue.
    HeaderLine,
    /// A line ends with a line feed that no carriage return precedes.
    BareLineFeed,
    /// The headers hold no `Content-Length`.
    NoContentLength,
    /// The `Content-Length` is not one to nineteen decimal digits.
    ContentLength,
    /// The `Content-Length` is more than the bytes that remain.
    LengthPastEnd,
    /// The block is not followed by two CRLFs.
    NoRecordEnd,
}

/// A file that is not a WARC file, and where. It holds nothing from the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarcError {
    /// What was wrong.
    pub kind: WarcErrorKind,
    /// The byte, counted from the start of the input, at which the wrong part begins. It is never
    /// past the end of the input.
    pub offset: usize,
}

impl fmt::Display for WarcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.kind {
            WarcErrorKind::Empty => "the file is empty",
            WarcErrorKind::Version => "a record does not start with a WARC version line",
            WarcErrorKind::HeaderLine => "a header line is malformed",
            WarcErrorKind::BareLineFeed => "a line ends with a line feed and no carriage return",
            WarcErrorKind::NoContentLength => "a record has no Content-Length header",
            WarcErrorKind::ContentLength => "a Content-Length is not one to nineteen digits",
            WarcErrorKind::LengthPastEnd => "a Content-Length is more than the bytes that remain",
            WarcErrorKind::NoRecordEnd => "a block is not followed by two CRLFs",
        };
        write!(f, "{what} (at byte {})", self.offset)
    }
}

impl std::error::Error for WarcError {}

/// Reads a whole file as its records.
///
/// # Errors
///
/// When the bytes are not one or more records.
pub fn records(bytes: &[u8]) -> Result<Vec<Record<'_>>, WarcError> {
    let mut input = bytes;
    let mut found = Vec::new();
    if input.is_empty() {
        return Err(WarcError {
            kind: WarcErrorKind::Empty,
            offset: 0,
        });
    }
    while !input.is_empty() {
        let record = record(&mut input).map_err(|failure| WarcError {
            kind: failure.kind,
            offset: bytes.len().saturating_sub(failure.remaining),
        })?;
        found.push(record);
    }
    Ok(found)
}

/// What the fuzz target and its replay check.
///
/// Any bytes give records or an error, never a panic. The records of a success have blocks and
/// headers inside the input, in order, and between them cover every byte. The offset of an error
/// is not past the end of the input.
///
/// # Panics
///
/// When a property fails, which is a bug in the reader.
pub fn fuzz_one(bytes: &[u8]) {
    match records(bytes) {
        Ok(found) => {
            let mut next = 0_usize;
            for record in &found {
                let mut cursor = next.saturating_add(VERSION_LINE_LENGTH);
                for header in &record.headers {
                    let name = offset_in(bytes, header.name);
                    let value = offset_in(bytes, header.value);
                    assert!(
                        name >= cursor && value >= name.saturating_add(header.name.len()),
                        "header at byte {name} is out of order"
                    );
                    cursor = value.saturating_add(header.value.len());
                }
                let block = offset_in(bytes, record.block);
                assert!(
                    block >= cursor,
                    "block at byte {block} starts inside a header"
                );
                next = block
                    .saturating_add(record.block.len())
                    .saturating_add(RECORD_END.len());
            }
            assert_eq!(next, bytes.len(), "the records cover every byte");
        }
        Err(error) => assert!(
            error.offset <= bytes.len(),
            "the offset {} is past the end of the input",
            error.offset
        ),
    }
}

/// The two CRLFs after a block.
const RECORD_END: &[u8] = b"\r\n\r\n";

/// The shortest version line: `WARC/1.1` and a CRLF.
const VERSION_LINE_LENGTH: usize = 10;

/// Where `part` starts in `whole`, which it must lie inside: a failed assertion otherwise.
fn offset_in(whole: &[u8], part: &[u8]) -> usize {
    let start = part.as_ptr().addr().saturating_sub(whole.as_ptr().addr());
    assert!(
        start <= whole.len() && part.len() <= whole.len().saturating_sub(start),
        "a slice of the result lies outside the input"
    );
    start
}

/// Why a rule failed, and how many bytes of the input were left where its text began. The
/// library's own error, which carries input, stays inside this module.
#[derive(Debug, Clone, Copy)]
struct Failure {
    kind: WarcErrorKind,
    remaining: usize,
}

type Step<T> = Result<T, Failure>;

/// The failure of a rule: `kind`, at the point where `remaining` bytes were left. The error of
/// the library is dropped here, as it carries input.
fn failed<E>(kind: WarcErrorKind, remaining: usize) -> impl FnOnce(E) -> Failure {
    move |_error| Failure { kind, remaining }
}

/// Runs a rule over the text of one line, and names `kind` if it fails.
fn within<'i, O>(
    text: &'i [u8],
    remaining: usize,
    kind: WarcErrorKind,
    mut rule: impl FnMut(&mut &'i [u8]) -> ModalResult<O>,
) -> Step<O> {
    rule.parse(text).map_err(failed(kind, remaining))
}

/// `WARC-record` (ISO 28500:2017 §5): a version line, headers, a block and the record's end.
fn record<'i>(input: &mut &'i [u8]) -> Step<Record<'i>> {
    version_line(input)?;
    let headers = headers(input)?;
    let length = content_length(&headers, input)?;
    let remaining = input.len();
    let block = block(length)
        .parse_next(input)
        .map_err(failed(WarcErrorKind::LengthPastEnd, remaining))?;
    let at_end = input.len();
    record_end
        .parse_next(input)
        .map_err(failed(WarcErrorKind::NoRecordEnd, at_end))?;
    Ok(Record { headers, block })
}

/// `version` (ISO 28500:2017 §5.3), the text of a version line.
fn version<'i>(input: &mut &'i [u8]) -> ModalResult<&'i [u8]> {
    alt((literal(&b"WARC/1.1"[..]), literal(&b"WARC/1.0"[..]))).parse_next(input)
}

/// A line ended by LF, as the text before the LF.
fn line<'i>(input: &mut &'i [u8]) -> ModalResult<&'i [u8]> {
    let text = take_till(0.., b'\n').parse_next(input)?;
    b'\n'.void().parse_next(input)?;
    Ok(text)
}

/// One line and its CRLF, as the text before the CR. A line with no LF is `missing`. One whose LF
/// has no CR before it is a bare line feed, which no part of the grammar accepts.
fn crlf_line<'i>(input: &mut &'i [u8], missing: WarcErrorKind) -> Step<&'i [u8]> {
    let remaining = input.len();
    let text = line.parse_next(input).map_err(failed(missing, remaining))?;
    text.strip_suffix(b"\r").ok_or_else(|| Failure {
        kind: WarcErrorKind::BareLineFeed,
        remaining: remaining.saturating_sub(text.len()),
    })
}

/// The version line of a record (ISO 28500:2017 §5.3).
fn version_line(input: &mut &[u8]) -> Step<()> {
    let remaining = input.len();
    let text = crlf_line(input, WarcErrorKind::Version)?;
    within(text, remaining, WarcErrorKind::Version, version).map(|_| ())
}

/// `token` (RFC 9110 §5.6.2), the characters of a field name.
const fn is_token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'.'
                | b'^'
                | b'_'
                | b'`'
                | b'|'
                | b'~'
        )
}

/// A space or a tab.
const fn is_blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t')
}

/// `named-field` (ISO 28500:2017 §5.3), the first line of a header: a name, a colon, the blanks
/// that follow it and the rest of the line, which is the start of the value.
fn field<'i>(input: &mut &'i [u8]) -> ModalResult<(&'i [u8], &'i [u8])> {
    let name = take_while(1.., is_token).parse_next(input)?;
    b':'.void().parse_next(input)?;
    take_while(0.., is_blank).void().parse_next(input)?;
    let value = rest.parse_next(input)?;
    Ok((name, value))
}

/// The header lines up to and including the empty line that ends them.
fn headers<'i>(input: &mut &'i [u8]) -> Step<Vec<Header<'i>>> {
    let mut found = Vec::new();
    while !record_headers_end(input) {
        found.push(header(input)?);
    }
    Ok(found)
}

/// The empty line that ends the headers (ISO 28500:2017 §5).
fn empty_line(input: &mut &[u8]) -> ModalResult<()> {
    literal(&b"\r\n"[..]).void().parse_next(input)
}

/// Skips the empty line that ends the headers, if it is next.
fn record_headers_end(input: &mut &[u8]) -> bool {
    empty_line.parse_next(input).is_ok()
}

/// A header: its line and every line that continues it (ISO 28500:2017 §5.3, whose
/// `field-value` may continue on lines that start with a space or a tab). The value is one slice
/// of the input, from the first byte after the colon's blanks to the end of the last line.
fn header<'i>(input: &mut &'i [u8]) -> Step<Header<'i>> {
    let start = *input;
    let remaining = input.len();
    let text = crlf_line(input, WarcErrorKind::HeaderLine)?;
    let (name, first) = within(text, remaining, WarcErrorKind::HeaderLine, field)?;
    let value_start = text.len().saturating_sub(first.len());
    while input.first().copied().is_some_and(is_blank) {
        let _continuation: &[u8] = crlf_line(input, WarcErrorKind::HeaderLine)?;
    }
    let consumed = remaining.saturating_sub(input.len());
    let value_end = consumed.saturating_sub(2);
    let value = start.get(value_start..value_end).ok_or(Failure {
        kind: WarcErrorKind::HeaderLine,
        remaining,
    })?;
    Ok(Header { name, value })
}

/// `Content-Length` (ISO 28500:2017 §5.5): one to nineteen digits, no sign and no white space.
fn digits<'i>(input: &mut &'i [u8]) -> ModalResult<&'i [u8]> {
    take_while(1..=MAX_LENGTH_DIGITS, |byte: u8| byte.is_ascii_digit()).parse_next(input)
}

/// The declared length of the block, from the first `Content-Length` header. It is checked against
/// the bytes that remain before any slice is taken.
fn content_length(headers: &[Header<'_>], input: &[u8]) -> Step<usize> {
    let remaining = input.len();
    let value = headers
        .iter()
        .find(|header| header.name.eq_ignore_ascii_case(b"Content-Length"))
        .map(|header| header.value)
        .ok_or(Failure {
            kind: WarcErrorKind::NoContentLength,
            remaining,
        })?;
    let bad = Failure {
        kind: WarcErrorKind::ContentLength,
        remaining,
    };
    let text = within(value, remaining, WarcErrorKind::ContentLength, digits)?;
    let declared = std::str::from_utf8(text)
        .ok()
        .and_then(|digits| digits.parse::<u64>().ok())
        .ok_or(bad)?;
    match usize::try_from(declared) {
        Ok(length) if length <= remaining => Ok(length),
        Ok(_) | Err(_) => Err(Failure {
            kind: WarcErrorKind::LengthPastEnd,
            remaining,
        }),
    }
}

/// `block` (ISO 28500:2017 §5.1): exactly the declared number of bytes.
fn block<'i>(length: usize) -> impl FnMut(&mut &'i [u8]) -> ModalResult<&'i [u8]> {
    move |input: &mut &'i [u8]| winnow::token::take(length).parse_next(input)
}

/// The two CRLFs that end a record (ISO 28500:2017 §5.1).
fn record_end(input: &mut &[u8]) -> ModalResult<()> {
    literal(RECORD_END).void().parse_next(input)
}
