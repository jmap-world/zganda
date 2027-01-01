// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The kinds of operation: what a performer sends back for one.
//!
//! The set is closed, because the driver treats each kind in its own way.

use core::marker::PhantomData;

/// The seal of [`Kind`], which other crates must not implement, by convention only.
#[doc(hidden)]
pub mod __private;

/// The kind of an operation. Only this module's types implement it.
pub trait Kind: __private::Sealed {}

/// An operation that gets no reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Notify;

/// An operation that gets exactly one reply, an output of type `O`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request<O>(PhantomData<fn() -> O>);

/// An operation that gets items of type `O`, until the performer ends it or the core closes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stream<O>(PhantomData<fn() -> O>);

impl __private::Sealed for Notify {}
impl<O> __private::Sealed for Request<O> {}
impl<O> __private::Sealed for Stream<O> {}

impl Kind for Notify {}
impl<O> Kind for Request<O> {}
impl<O> Kind for Stream<O> {}
