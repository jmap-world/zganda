// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
