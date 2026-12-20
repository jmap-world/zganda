// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Positions in a list, and how many of them a run holds.

use core::fmt;
use core::num::NonZeroU32;
use core::str::FromStr;

use super::{NumberError, parse_decimal};
use crate::problems::Problems;

/// The largest row, and the most rows in a run: 2,147,483,647.
///
/// A Qt item model addresses its rows with an `int`, so no larger row can be shown.
pub const ROW_MAX: u32 = 2_147_483_647;

/// A position in a list, counted from zero, of at most [`ROW_MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Row(u32);

/// How many rows a run holds: from one to [`ROW_MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowCount(NonZeroU32);

impl Row {
    /// The row with the number `number`.
    ///
    /// # Errors
    ///
    /// [`NumberError::TooLarge`] when `number` is more than [`ROW_MAX`].
    pub fn new(number: u32) -> Result<Self, Problems<NumberError>> {
        if number > ROW_MAX {
            return Err(Problems::from(NumberError::TooLarge));
        }
        Ok(Self(number))
    }

    /// The row's number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// The row `count` rows after this one, or `None` when that is past [`ROW_MAX`].
    #[must_use]
    pub fn checked_add(self, count: RowCount) -> Option<Self> {
        let sum = self.0.checked_add(count.get())?;
        Self::new(sum).ok()
    }
}

impl RowCount {
    /// The count `number`.
    ///
    /// # Errors
    ///
    /// [`NumberError::Zero`] when `number` is zero, and [`NumberError::TooLarge`] when it is
    /// more than [`ROW_MAX`].
    pub fn new(number: u32) -> Result<Self, Problems<NumberError>> {
        let non_zero = NonZeroU32::new(number).ok_or_else(|| Problems::from(NumberError::Zero))?;
        if number > ROW_MAX {
            return Err(Problems::from(NumberError::TooLarge));
        }
        Ok(Self(non_zero))
    }

    /// The count's number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0.get()
    }

    /// The row just past the last of a run of this many rows that starts at `row`, or `None`
    /// when that is past [`ROW_MAX`].
    #[must_use]
    pub fn row_after(self, row: Row) -> Option<Row> {
        row.checked_add(self)
    }
}

impl fmt::Display for Row {
    /// Writes the number in decimal, the form [`Row::from_str`] reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Display for RowCount {
    /// Writes the number in decimal, the form [`RowCount::from_str`] reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Reads the canonical decimal text of a number that fits in a `u32`.
fn parse_u32(text: &str) -> Result<u32, NumberError> {
    u32::try_from(parse_decimal(text)?).map_err(|_too_wide| NumberError::TooLarge)
}

impl FromStr for Row {
    type Err = Problems<NumberError>;

    /// Reads a row from the decimal text it prints.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse_u32(text).map_err(Problems::from).and_then(Self::new)
    }
}

impl FromStr for RowCount {
    type Err = Problems<NumberError>;

    /// Reads a row count from the decimal text it prints.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse_u32(text).map_err(Problems::from).and_then(Self::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_is_at_most_2_pow_31_minus_1() {
        assert_eq!(
            Row::new(2_147_483_647).map(Row::get),
            Ok(2_147_483_647),
            "the largest row is accepted",
        );
        assert_eq!(
            Row::new(2_147_483_648),
            Err(Problems::from(NumberError::TooLarge)),
            "one more is refused",
        );
        assert_eq!(Row::new(0).map(Row::get), Ok(0), "row zero is the first");
        assert_eq!(ROW_MAX, 2_147_483_647, "the bound is 2^31 - 1");
    }

    #[test]
    fn a_row_count_is_never_zero() {
        assert_eq!(
            RowCount::new(0),
            Err(Problems::from(NumberError::Zero)),
            "zero rows are not a run",
        );
        assert_eq!(
            RowCount::new(1).map(RowCount::get),
            Ok(1),
            "one row is a run"
        );
    }

    #[test]
    fn a_row_count_past_row_max_is_refused() {
        assert_eq!(
            RowCount::new(ROW_MAX).map(RowCount::get),
            Ok(ROW_MAX),
            "the most is accepted",
        );
        assert_eq!(
            RowCount::new(ROW_MAX + 1),
            Err(Problems::from(NumberError::TooLarge)),
            "one more is refused",
        );
    }

    #[test]
    fn adding_past_row_max_gives_none() {
        let last = Row::new(ROW_MAX).unwrap();
        let one = RowCount::new(1).unwrap();
        let first = Row::new(0).unwrap();
        let most = RowCount::new(ROW_MAX).unwrap();
        assert_eq!(
            last.checked_add(one),
            None,
            "past the last row there is none"
        );
        assert_eq!(
            first.checked_add(most),
            Some(last),
            "the most rows from the first end on the last",
        );
        assert_eq!(
            Row::new(1).unwrap().checked_add(most),
            None,
            "a run that ends past the last row has no end",
        );
        let three = RowCount::new(3).unwrap();
        assert_eq!(
            three.row_after(Row::new(2).unwrap()).map(Row::get),
            Some(5),
            "a run of three from row 2 ends before row 5",
        );
        assert_eq!(
            three.row_after(last),
            None,
            "a run past the last row has no end"
        );
    }

    #[test]
    fn a_row_reads_back_from_its_decimal_text() {
        assert_eq!(
            "42".parse::<Row>().map(Row::get),
            Ok(42),
            "decimal text is read"
        );
        assert_eq!(
            "2147483648".parse::<Row>(),
            Err(Problems::from(NumberError::TooLarge)),
            "past the bound",
        );
        assert_eq!(
            "4294967296".parse::<Row>(),
            Err(Problems::from(NumberError::TooLarge)),
            "past 32 bits",
        );
        assert_eq!(
            "99999999999999999999999".parse::<Row>(),
            Err(Problems::from(NumberError::TooLarge)),
            "past 64 bits",
        );
        for text in ["", "-1", "+1", "01", "1x"] {
            assert_eq!(
                text.parse::<Row>(),
                Err(Problems::from(NumberError::NotDecimal)),
                "only the text a row prints is read",
            );
        }
        assert_eq!(
            "0".parse::<RowCount>(),
            Err(Problems::from(NumberError::Zero)),
            "zero is no count",
        );
        assert_eq!(
            "7".parse::<RowCount>().map(RowCount::get),
            Ok(7),
            "a count is read"
        );
    }

    #[test]
    fn row_text_form() {
        insta::assert_snapshot!("row_text_form", Row::new(42).unwrap().to_string());
    }

    #[test]
    fn row_count_text_form() {
        insta::assert_snapshot!(
            "row_count_text_form",
            RowCount::new(42).unwrap().to_string()
        );
    }
}
