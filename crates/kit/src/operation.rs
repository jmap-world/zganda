// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What an effect asks a performer to do.

use crate::kind::Kind;
use crate::plain::Plain;

/// Something the core asks for, as data.
pub trait Operation: Plain {
    /// Whether a reply comes back, and of what type. An operation so has exactly one kind.
    type Kind: Kind;
}
