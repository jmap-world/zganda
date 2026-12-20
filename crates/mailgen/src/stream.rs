// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Where every draw comes from. Each decision about a message has a generator of its own, a pure
//! function of the seed, the message's index, the part's ordinal and the decision. So a message
//! is made without the messages before it, and a decision that draws more or fewer values, as
//! when a mix asks for longer bodies, moves no other decision's values.

use rand::RngExt as _;
use rand::distr::weighted::WeightedIndex;
use rand_pcg::Pcg64;

/// A decision about a message, naming the generator it draws from.
#[derive(Debug, Clone, Copy)]
pub enum Tag {
    Date,
    Script,
    Sender,
    Recipients,
    Subject,
    Mailbox,
    Keywords,
    Encoding,
    Text,
    Parent,
    Shape,
    MixedBody,
    AttachmentCount,
    AttachmentKind,
    AttachmentName,
    AttachmentSize,
    AttachmentBytes,
}

impl Tag {
    /// A number per decision. Fixed by hand, not by declaration order, so that a decision added
    /// later changes no other decision's generator.
    const fn number(self) -> u8 {
        match self {
            Self::Date => 1,
            Self::Script => 2,
            Self::Sender => 3,
            Self::Recipients => 4,
            Self::Subject => 5,
            Self::Mailbox => 6,
            Self::Keywords => 7,
            Self::Encoding => 8,
            Self::Text => 9,
            Self::Parent => 10,
            Self::Shape => 11,
            Self::MixedBody => 12,
            Self::AttachmentCount => 13,
            Self::AttachmentKind => 14,
            Self::AttachmentName => 15,
            Self::AttachmentSize => 16,
            Self::AttachmentBytes => 17,
        }
    }
}

/// The generator of one decision.
///
/// The seed and the index fill the 128-bit state, the part and the tag the stream, so that two
/// distinct inputs give two distinct generators: no sum or product of the inputs can make them
/// meet. PCG drops the stream's highest bit, which a `u32` part and a `u8` tag never reach.
#[must_use]
pub fn stream(seed: u64, index: u64, part: u32, tag: Tag) -> Pcg64 {
    let state = u128::from(seed).wrapping_shl(64) | u128::from(index);
    let stream = u128::from(part).wrapping_shl(8) | u128::from(tag.number());
    Pcg64::new(state, stream)
}

/// One of `items`, each drawn in proportion to its weight.
pub fn pick<T: Copy, const N: usize>(rng: &mut Pcg64, items: &[T; N], weights: &[u32; N]) -> T {
    let index = WeightedIndex::new(weights)
        .expect("a mix's list of weights has one above zero and a sum within u32");
    *items
        .get(rng.sample(&index))
        .expect("a weighted index draws a position in its own list")
}

/// Whether an event of this chance per mille happens.
pub fn chance(rng: &mut Pcg64, per_mille: u32) -> bool {
    rng.random_range(0..1000_u32) < per_mille
}
