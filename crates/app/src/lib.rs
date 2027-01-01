// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The core: events, the model, the view model and effects, with `update` and `view`. Only the
//! [`ViewModel`] and the values it holds are written: the program runs the [`placeholder`] core
//! until the rest is.

#![forbid(unsafe_code)]

mod failure;
pub mod placeholder;
mod view_model;
mod window;

pub use failure::{RequestFailure, ViewFailure};
pub use view_model::{Change, Pane, Phase, Selected, ViewModel, WindowChange, WindowView};
pub use window::WindowId;
