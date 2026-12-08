// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The mail domain's entities and values. It is not written yet: it holds one placeholder, so
//! that the crate and its place in the dependency graph are built and checked.

#![forbid(unsafe_code)]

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
}
