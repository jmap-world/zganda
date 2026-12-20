// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for local identifiers and server references.

use proptest::prelude::*;
use zganda_domain::id::Id;
use zganda_domain::server_ref::{SERVER_REF_MAX_OCTETS, ServerRef};

/// Any local identifier of a `K`, built by [`Id::from_raw`] from a number that is not zero.
///
/// # Panics
///
/// When [`Id::from_raw`] refuses a number that is not zero, which it must accept. The test that
/// draws the value then fails, instead of the value being left out.
pub fn id<K>() -> impl Strategy<Value = Id<K>> {
    (1..=u64::MAX)
        .prop_map(|raw| Id::from_raw(raw).expect("a number that is not zero is an identifier"))
}

/// Any server reference of a `K`, built by [`ServerRef::from_bytes`] from one to
/// [`SERVER_REF_MAX_OCTETS`] arbitrary octets.
///
/// # Panics
///
/// When [`ServerRef::from_bytes`] refuses octets within its bounds, which it must accept. The test
/// that draws the value then fails, instead of the value being left out.
pub fn server_ref<K>() -> impl Strategy<Value = ServerRef<K>> {
    proptest::collection::vec(any::<u8>(), 1..=SERVER_REF_MAX_OCTETS).prop_map(|bytes| {
        ServerRef::from_bytes(&bytes).expect("one to the most octets are a server reference")
    })
}
