// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The user's name for an account.

use crate::text::name;

/// The most octets an account name holds, in NFC.
///
/// Far longer than any name a user gives an account, and short enough to keep in every view
/// that names one.
pub const ACCOUNT_NAME_MAX_OCTETS: usize = 1_024;

name! {
    /// The user's name for an account: NFC text, not empty, of at most
    /// [`ACCOUNT_NAME_MAX_OCTETS`] octets.
    AccountName, ACCOUNT_NAME_MAX_OCTETS
}
