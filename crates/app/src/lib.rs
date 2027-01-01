// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The core: events, the model, the view model and effects, with `update` and `view`.
//!
//! [`Client`] is the core of the mail client. [`placeholder`] is a small core that exercises the
//! program from the window to the helper.

#![forbid(unsafe_code)]

mod client;
mod effect;
mod event;
mod failure;
mod model;
mod operation;
pub mod placeholder;
mod view_model;
mod window;

#[cfg(test)]
mod tests;

pub use client::Client;
pub use effect::Effect;
pub use event::{Event, Replied};
pub use failure::{RequestFailure, ViewFailure};
pub use model::Model;
pub use operation::{CloseView, FindMailbox, ListAccounts, OpenView};
pub use view_model::{Change, Pane, Phase, Selected, ViewModel, WindowChange, WindowView};
pub use window::WindowId;
