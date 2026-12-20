// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Diffs of a figure computed over entities.

use crate::number::Count;

/// How a view of a count changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AggregateDiff {
    /// The count is now the one held, whatever it was before.
    Reset(Count),
}
