// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The core's framework, in the Elm style.
//!
//! An [`App`] takes an event and its model, changes the model and returns a [`Command`] that
//! names the effects to perform. The [`Core`] driver owns the model, gives each request and stream
//! an identifier, turns each [`Reply`] to one back into an event, and reports what changed in the
//! view model. Nothing here performs an effect: the caller of the driver does.

#![forbid(unsafe_code)]

mod app;
mod command;
pub mod compare;
mod driver;
pub mod kind;
mod operation;
mod pending;
mod plain;
mod reply;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod value;

pub use app::App;
pub use command::{Command, Streamed};
pub use compare::Compare;
pub use driver::{ChangeOf, Core, Input, Step};
pub use operation::Operation;
pub use pending::PENDING_MOST;
pub use plain::Plain;
pub use reply::{EffectId, Reply, Request, Stream, StreamClosed};

#[cfg(test)]
mod tests;
