// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! A person's or an identity's name.

use crate::text::name;

/// The most octets a display name holds, in NFC.
///
/// Far longer than any name a person uses, and short enough that a list of correspondents stays
/// small in memory.
pub const DISPLAY_NAME_MAX_OCTETS: usize = 1_024;

name! {
    /// A person's or an identity's name: NFC text, not empty, of at most
    /// [`DISPLAY_NAME_MAX_OCTETS`] octets. A message with no name has no `DisplayName`, not an
    /// empty one.
    DisplayName, DISPLAY_NAME_MAX_OCTETS
}
