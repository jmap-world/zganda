// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The mix: the proportions a corpus is drawn in. Weights and chances are whole numbers, so that
//! no floating-point arithmetic decides a byte.

/// The proportions of a corpus.
///
/// A weight is relative to the others of its list; a list whose weights are all zero, or sum
/// beyond `u32::MAX`, is a bug in the caller and stops the program. A chance per mille of 1000
/// or more is always taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mix {
    /// Weights of a message of one text part, of `multipart/alternative` with HTML, and of
    /// `multipart/mixed` with attachments, in that order.
    pub shape_weights: [u32; 3],
    /// Weights of each script, in the order `Script` declares them.
    pub script_weights: [u32; 7],
    /// Weights of each transfer encoding of a text part, in the order `Encoding` declares them.
    /// A part drawn as `7bit` that is not ASCII, or has a line over 76 octets, is written as
    /// quoted-printable.
    pub encoding_weights: [u32; 3],
    /// Weights of each mailbox, in the order `Mailbox` declares them.
    pub mailbox_weights: [u32; 6],
    /// The chance, per mille, of each keyword, in the order `Keyword` declares them; each is
    /// drawn on its own.
    pub keyword_per_mille: [u32; 6],
    /// The chance, per mille, that a message replies to an earlier one. A thread is at most
    /// twelve replies deep: a message drawn to reply below that depth starts a thread instead.
    pub reply_per_mille: u32,
    /// The most attachments a `multipart/mixed` message has; it has at least one.
    pub attachment_count_max: u32,
    /// The largest attachment, in octets before encoding.
    pub attachment_size_max: u32,
    /// The most paragraphs a text body has; it has at least one.
    pub paragraph_count_max: u32,
}

impl Default for Mix {
    fn default() -> Self {
        Self {
            shape_weights: [6, 3, 1],
            script_weights: [30, 15, 12, 10, 10, 12, 11],
            encoding_weights: [3, 4, 3],
            mailbox_weights: [50, 25, 10, 3, 5, 7],
            keyword_per_mille: [700, 50, 150, 10, 30, 20],
            reply_per_mille: 550,
            attachment_count_max: 3,
            attachment_size_max: 12_288,
            paragraph_count_max: 4,
        }
    }
}
