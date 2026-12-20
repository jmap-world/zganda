// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Diffs: how the state of an open view changes from one moment to the next.
//!
//! A list's state is a sequence of identifiers, a record's state is whether the entity is present,
//! and an aggregate's state is a count. The `apply` functions are the law of views written as
//! code: they edit a state by a diff, or leave it untouched and return an error when the diff does
//! not fit it. Whoever sends diffs to a view can check its sequence of diffs against them.

mod aggregate;
mod apply;
mod list;
mod record;

pub use aggregate::AggregateDiff;
pub use apply::{apply, apply_aggregate, apply_record};
pub use list::{Changed, Inserted, ListDiff, Moved, Removed, Reset};
pub use record::{Presence, RecordDiff};

/// Why a diff cannot be built, or does not fit the state it is applied to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum DiffError {
    /// The diff names rows the list does not have, or changes a record that is absent.
    #[error("the diff does not fit the state it is applied to")]
    DoesNotFit,
    /// A move's target is the row it starts from, so it moves nothing.
    #[error("the move's target is the row it starts from")]
    MovesNothing,
    /// A run of rows ends past the largest row.
    #[error("a run of rows ends past the largest row")]
    PastRowMax,
}
