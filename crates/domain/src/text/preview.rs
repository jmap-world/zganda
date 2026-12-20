// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A server's preview of a message's body.

use crate::text::as_sent;

/// The most octets a preview holds.
///
/// JMAP asks a server for at most 256 characters (RFC 8621 §4.1.4), which is at most 1,024
/// octets of UTF-8.
pub const PREVIEW_MAX_OCTETS: usize = 1_024;

as_sent! {
    /// A server's preview of a message's body, kept as sent: never normalised, possibly empty,
    /// of at most [`PREVIEW_MAX_OCTETS`] octets.
    Preview, PREVIEW_MAX_OCTETS
}
