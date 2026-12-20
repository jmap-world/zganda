// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One or more errors, returned together.
//!
//! A value checked on several independent points reports every point that fails, not only the
//! first, so that the user can correct them all at once. The list cannot be empty: a failure
//! always has at least one reason.

use core::error::Error;
use core::fmt;
use core::num::NonZeroUsize;

use nonempty_collections::NEVec;

/// One or more errors of one module, in the order they were found.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct Problems<E>(NEVec<E>);

impl<E> Problems<E> {
    /// The errors `errors`, in their order, or `None` when there are none.
    pub(crate) fn from_vec(errors: Vec<E>) -> Option<Self> {
        NEVec::try_from_vec(errors).map(Self)
    }

    /// The first error found.
    #[must_use]
    pub fn first(&self) -> &E {
        self.0.first()
    }

    /// Every error, in the order found.
    pub fn iter(&self) -> impl Iterator<Item = &E> {
        self.0.iter()
    }

    /// How many errors there are, which is never zero.
    #[must_use]
    pub fn len(&self) -> NonZeroUsize {
        self.0.len()
    }
}

impl<E> From<E> for Problems<E> {
    /// A single error.
    fn from(error: E) -> Self {
        Self(NEVec::new(error))
    }
}

impl<E: fmt::Display> fmt::Display for Problems<E> {
    /// Writes the first error, and how many there are in all when there is more than one, so
    /// that a log line shows that more errors exist.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self.len();
        if count == NonZeroUsize::MIN {
            self.first().fmt(f)
        } else {
            write!(f, "{} (the first of {count} errors)", self.first())
        }
    }
}

impl<E: Error + 'static> Error for Problems<E> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_problem_is_the_first_and_only_one() {
        let problems = Problems::from(1_u8);
        assert_eq!(
            problems.iter().copied().collect::<Vec<_>>(),
            vec![1_u8],
            "a single error is the only one kept",
        );
        assert_eq!(problems.first(), &1_u8, "the first error is the one given");
        assert_eq!(
            problems.len(),
            NonZeroUsize::MIN,
            "one error is counted once"
        );
    }

    #[test]
    fn problems_from_a_list_keep_its_order() {
        let problems = Problems::from_vec(vec![3_u8, 1, 2]).unwrap();
        assert_eq!(
            problems.iter().copied().collect::<Vec<_>>(),
            vec![3_u8, 1, 2],
            "the errors are kept in the order given",
        );
        assert_eq!(
            problems.first(),
            &3_u8,
            "the first error is the first given"
        );
        assert_eq!(
            Problems::<u8>::from_vec(Vec::new()),
            None,
            "no errors are no problems"
        );
    }

    #[test]
    fn several_problems_are_written_as_the_first_and_their_count() {
        assert_eq!(
            Problems::from_vec(vec![7_u8, 8, 9]).unwrap().to_string(),
            "7 (the first of 3 errors)",
            "the first error and how many there are",
        );
    }

    #[test]
    fn one_problem_is_written_alone() {
        assert_eq!(
            Problems::from(7_u8).to_string(),
            "7",
            "one error is written alone"
        );
    }
}
