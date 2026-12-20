// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Threads: which earlier message a message replies to. The parent is a pure function of the
//! seed, the mix and the index, drawn from the message's own generator, so a reply is made
//! without the messages before it: its chain is found by drawing each parent in turn.
//!
//! A thread is at most `DEPTH_MAX` replies deep. A message whose drawn chain is longer starts a
//! thread of its own instead, which keeps every walk up a chain within `DEPTH_MAX` steps. The
//! rule is consistent: each message of a chain that is short enough has a shorter chain still,
//! so it is a reply to the same parent whichever message the walk started from.

use rand::RngExt as _;

use crate::mix::Mix;
use crate::stream::{Tag, chance, stream};

/// The most messages above a reply, and so the most identifiers in its `References`.
pub const DEPTH_MAX: u8 = 12;

/// The message `index` would reply to before the depth is limited, if any.
///
/// The distance back is drawn with a skew toward recent messages: an exponent `e` with a chance
/// of one in `2^(e+1)`, from the trailing zeros of one 32-bit draw, then a distance up to `2^e`.
/// At least half of all replies answer the message just before them. No distance reaches below
/// index 0.
fn drawn_parent(seed: u64, mix: &Mix, index: u64) -> Option<u64> {
    if index == 0 {
        return None;
    }
    let mut rng = stream(seed, index, 0, Tag::Parent);
    if !chance(&mut rng, mix.reply_per_mille) {
        return None;
    }
    let exponent = rng.random::<u32>().trailing_zeros();
    // The exponent is at most 32, so the shift stays within 64 bits.
    let span = 1_u64.strict_shl(exponent);
    let distance = rng.random_range(1..=span.min(index));
    Some(index.strict_sub(distance))
}

/// The messages above `index`, nearest first: empty for a message that starts a thread.
#[must_use]
pub fn chain(seed: u64, mix: &Mix, index: u64) -> Vec<u64> {
    let mut chain = Vec::with_capacity(usize::from(DEPTH_MAX));
    let mut current = index;
    while let Some(above) = drawn_parent(seed, mix, current) {
        if chain.len() == usize::from(DEPTH_MAX) {
            return Vec::new();
        }
        chain.push(above);
        current = above;
    }
    chain
}

/// The message that message `index` of the corpus of `seed` and `mix` replies to, if any. Its
/// index is always lower.
#[must_use]
pub fn parent(seed: u64, mix: &Mix, index: u64) -> Option<u64> {
    chain(seed, mix, index).first().copied()
}
