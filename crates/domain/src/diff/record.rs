// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
