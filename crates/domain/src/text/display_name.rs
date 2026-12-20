// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A person's or an identity's name.

use enumset::EnumSet;

use crate::spoof::{self, Skeleton, SpoofWarning};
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

impl DisplayName {
    /// The confusable skeleton of the name, which is equal for names that may look the same
    /// (UTS #39 §4).
    #[must_use]
    pub fn skeleton(&self) -> Skeleton {
        Skeleton::of(self.as_str())
    }

    /// The rules of the e-mail security profile (UTS #39 §3.3) for a quoted-string-part that the
    /// name breaks: a bidirectional control that holds state, or a suspicious run of nonspacing
    /// marks (gc=Mn or gc=Me, UTS #39 §5.4). A name may mix scripts and hold symbols and emoji.
    #[must_use]
    pub fn spoof_warnings(&self) -> EnumSet<SpoofWarning> {
        spoof::name_warnings(self.as_str())
    }
}
