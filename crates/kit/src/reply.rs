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

/// The number the driver gives a request or a stream, to find it again when a reply arrives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectId(pub(crate) u64);

impl EffectId {
    /// The number, from 1.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A performer's answer, which only a [`Request`] or a [`Stream`] can build.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub(crate) id: EffectId,
    pub(crate) body: Body,
}

/// What a reply says.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Body {
    /// A request's output.
    Resolved(Value),
    /// One item of a stream.
    Item(Value),
    /// The end of a stream, by the performer.
    Ended,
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
            body: Body::Resolved(Value::new(output)),
        }
    }
}

/// An operation that gets items until it ends, with its identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stream<Op> {
    pub(crate) id: EffectId,
    pub(crate) operation: Op,
}

impl<Op, O> Stream<Op>
where
    Op: Operation<Kind = kind::Stream<O>>,
    O: Plain,
{
    /// The identifier the driver gave the stream.
    #[must_use]
    pub const fn id(&self) -> EffectId {
        self.id
    }

    /// What is asked for.
    #[must_use]
    pub const fn operation(&self) -> &Op {
        &self.operation
    }

    /// The reply that gives this stream the item `output`.
    #[must_use]
    pub fn item(&self, output: O) -> Reply {
        Reply {
            id: self.id,
            body: Body::Item(Value::new(output)),
        }
    }

    /// The reply that ends this stream.
    #[must_use]
    pub const fn end(&self) -> Reply {
        Reply {
            id: self.id,
            body: Body::Ended,
        }
    }
}

/// Tells a performer that the core has closed the stream of this identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamClosed {
    pub(crate) id: EffectId,
}

impl StreamClosed {
    /// The identifier of the closed stream.
    #[must_use]
    pub const fn id(self) -> EffectId {
        self.id
    }
}
