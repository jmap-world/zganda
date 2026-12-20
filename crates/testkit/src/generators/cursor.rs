// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for sync cursors, their scopes and their keys.

use proptest::prelude::*;
use zganda_domain::cursor::{
    CURSOR_MAX_OCTETS, CURSOR_SCOPE_MAX_OCTETS, Cursor, CursorKey, CursorScope,
};
use zganda_domain::service::Service;

use super::id::id;

/// Octets of any length from one to `most`, with the two ends drawn often.
fn octets(most: usize) -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        1 => proptest::collection::vec(any::<u8>(), 1..=1),
        1 => proptest::collection::vec(any::<u8>(), most..=most),
        8 => proptest::collection::vec(any::<u8>(), 1..=most),
    ]
}

/// Any cursor, built by [`Cursor::from_bytes`] from one to [`CURSOR_MAX_OCTETS`] octets, the
/// shortest and the longest included.
///
/// # Panics
///
/// When [`Cursor::from_bytes`] refuses octets within its bounds, which it must accept. The test
/// that draws the value then fails, instead of the value being left out.
pub fn cursor() -> impl Strategy<Value = Cursor> {
    octets(CURSOR_MAX_OCTETS)
        .prop_map(|bytes| Cursor::from_bytes(&bytes).expect("one to the most octets are a cursor"))
}

/// Any cursor scope, built by [`CursorScope::from_bytes`] from one to
/// [`CURSOR_SCOPE_MAX_OCTETS`] octets, the shortest and the longest included.
///
/// # Panics
///
/// When [`CursorScope::from_bytes`] refuses octets within its bounds, which it must accept. The
/// test that draws the value then fails, instead of the value being left out.
pub fn cursor_scope() -> impl Strategy<Value = CursorScope> {
    octets(CURSOR_SCOPE_MAX_OCTETS).prop_map(|bytes| {
        CursorScope::from_bytes(&bytes).expect("one to the most octets are a cursor scope")
    })
}

/// Any cursor key, of any account, any service and any scope.
pub fn cursor_key() -> impl Strategy<Value = CursorKey> {
    (
        id(),
        prop_oneof![Just(Service::MailStore), Just(Service::Submission)],
        cursor_scope(),
    )
        .prop_map(|(account, service, scope)| CursorKey::new(account, service, scope))
}
