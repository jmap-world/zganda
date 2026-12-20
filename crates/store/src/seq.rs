// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The number of a commit.

use core::fmt;

use crate::db::Db;
use crate::db::statement::Statement;
use crate::error::{DatabaseClass, StoreError};

/// The number of a commit. Each commit takes the number after the last one's, so a reader that
/// reads the number inside its snapshot knows exactly which commits the snapshot holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seq(u64);

impl Seq {
    /// The commit numbered `number`, as the database stores it.
    pub(crate) const fn new(number: u64) -> Self {
        Self(number)
    }

    /// The number as an integer.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The number of the commit after this one, or none when the number cannot grow.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(next) => Some(Self(next)),
            None => None,
        }
    }
}

impl fmt::Display for Seq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// The number of the last commit, which the database holds.
pub(crate) fn last_seq(db: &Db) -> Result<Seq, StoreError> {
    let raw = db
        .query_row(Statement::ReadSeq, &[], |row| row.integer(0))?
        .ok_or(StoreError::OtherLayout)?;
    u64::try_from(raw)
        .map(Seq::new)
        .map_err(|_negative| StoreError::Database {
            class: DatabaseClass::Corrupt,
            code: 0_i32,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_number_is_one_more() {
        assert_eq!(Seq(0).next(), Some(Seq(1)), "after the first");
        assert_eq!(Seq(41).next().map(Seq::get), Some(42), "after 41");
        assert!(Seq(41) < Seq(42), "numbers are ordered");
        assert_eq!(Seq(42).to_string(), "42", "shown as the integer");
    }

    #[test]
    fn the_last_number_has_no_next() {
        assert_eq!(Seq(u64::MAX).next(), None, "the number cannot wrap");
    }
}
