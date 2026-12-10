// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The mail domain's entities and values. Each module holds one concern and its types are
//! reached through the module's path. The placeholder count at the root stays until the real
//! types replace its users.

#![forbid(unsafe_code)]

pub mod address;
pub mod domain_name;
pub mod error;
pub mod id;
pub mod keyword;
pub mod kind;
pub mod mailbox_right;
pub mod mailbox_role;
pub mod number;
pub mod parsed;
pub mod private;
pub mod problems;
pub mod server_ref;
pub mod service;
pub mod text;
pub mod time;

/// A placeholder count read from text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceholderCount(pub u32);

/// Why text is not a placeholder count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceholderError {
    /// The text is empty.
    Empty,
    /// The text is not a decimal number that fits in a `u32`.
    NotANumber,
}

impl PlaceholderCount {
    /// Reads a count from decimal text.
    ///
    /// # Errors
    ///
    /// [`PlaceholderError::Empty`] when the text is empty, and [`PlaceholderError::NotANumber`]
    /// when it is not a decimal number that fits in a `u32`.
    pub fn parse(text: &str) -> Result<Self, PlaceholderError> {
        if text.is_empty() {
            return Err(PlaceholderError::Empty);
        }
        text.parse()
            .ok()
            .map(Self)
            .ok_or(PlaceholderError::NotANumber)
    }
}

impl core::fmt::Display for PlaceholderCount {
    /// Writes the count in decimal, the form [`PlaceholderCount::parse`] reads.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
    }
}

/// Checks the parser on one arbitrary input.
///
/// Bytes that are not UTF-8, and text that is not a count, are accepted without complaint; a
/// count that is read must read back the same after it is printed. A fuzz target and the replay
/// of its corpus call it, so that both check one law.
///
/// # Panics
///
/// When a count read from the bytes, printed and read again, is not the same count.
pub fn fuzz_one(bytes: &[u8]) {
    let Ok(text) = core::str::from_utf8(bytes) else {
        return;
    };
    let Ok(count) = PlaceholderCount::parse(text) else {
        return;
    };
    assert_eq!(
        PlaceholderCount::parse(&count.to_string()),
        Ok(count),
        "a printed count must read back as the same count",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reads_a_number_and_names_what_is_wrong() {
        assert_eq!(PlaceholderCount::parse("42"), Ok(PlaceholderCount(42)));
        assert_eq!(PlaceholderCount::parse(""), Err(PlaceholderError::Empty));
        assert_eq!(
            PlaceholderCount::parse("x"),
            Err(PlaceholderError::NotANumber)
        );
    }

    #[test]
    fn fuzz_one_accepts_bytes_that_are_not_text() {
        fuzz_one(&[0xff, 0xfe]);
        fuzz_one(b"");
    }

    #[test]
    fn fuzz_one_checks_a_count_it_can_read() {
        fuzz_one(b"42");
    }
}
