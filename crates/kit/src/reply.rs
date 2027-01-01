// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a performer is asked to answer, and what it sends back.

use crate::kind;
use crate::operation::Operation;
use crate::plain::Plain;
use crate::value::Value;

/// The number the driver gives a request, to find it again when the reply arrives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectId(pub(crate) u64);

impl EffectId {
    /// The number, from 1.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A performer's answer, which only a [`Request`] can build.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub(crate) id: EffectId,
    pub(crate) output: Value,
}

/// An operation that waits for a reply, with its identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request<Op> {
    pub(crate) id: EffectId,
    pub(crate) operation: Op,
}

impl<Op, O> Request<Op>
where
    Op: Operation<Kind = kind::Request<O>>,
    O: Plain,
{
    /// The identifier the driver gave the request.
    #[must_use]
    pub const fn id(&self) -> EffectId {
        self.id
    }

    /// What is asked for.
    #[must_use]
    pub const fn operation(&self) -> &Op {
        &self.operation
    }

    /// The reply that answers this request with `output`.
    #[must_use]
    pub fn resolve(&self, output: O) -> Reply {
        Reply {
            id: self.id,
            output: Value::new(output),
        }
    }
}
