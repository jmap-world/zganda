// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The objects the window's QML is bound to: the root, the model of windows and one object for
//! each window, or, when the program could not start, the one object that says why.
//!
//! They are written by one function alone, which applies what the core says has changed. QML reads
//! them, and calls methods that send the core one event each.

// The code of each object is a plain module of its own, and its declarations a bridge beside it,
// as in `model`, whose comment says why the bridge files sit in `src/`.
#[path = "root_object.rs"]
#[expect(
    unnameable_types,
    clippy::multiple_inherent_impl,
    missing_debug_implementations,
    reason = "these style lints fire in CXX-Qt's expansion of the `Phase` and `StartFailure` \
              enums, not in our code; the file holds declarations only"
)]
pub mod root_object;
#[path = "start_failure_object.rs"]
pub mod start_failure_object;
#[path = "window_object.rs"]
#[expect(
    unnameable_types,
    clippy::multiple_inherent_impl,
    missing_debug_implementations,
    reason = "these style lints fire in CXX-Qt's expansion of the bridge's enums, not in our \
              code; the file holds declarations only"
)]
pub mod window_object;
#[path = "windows_model.rs"]
pub mod windows_model;

// Plain Rust, which is not built as a bridge and so may sit here.
pub(crate) mod apply;
mod frame;
pub(crate) mod pinned;
pub mod root;
pub mod session;
pub mod start_failure;
pub mod window;
pub mod windows;
pub(crate) mod write;
