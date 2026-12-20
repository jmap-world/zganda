// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Diffs of one record.

/// Whether a view's one entity exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Presence {
    /// The entity exists.
    Present,
    /// The entity does not exist, or no longer exists.
    Absent,
}

/// How a view of one entity changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordDiff {
    /// The entity changed. Only an entity that is present can change.
    Changed,
    /// The entity is now present or absent, whatever it was before.
    Reset(Presence),
}
