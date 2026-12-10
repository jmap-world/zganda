// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Diffs of a figure computed over entities.

use crate::number::Count;

/// How a view of a count changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AggregateDiff {
    /// The count is now the one held, whatever it was before.
    Reset(Count),
}
