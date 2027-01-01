// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The state of the item models, kept apart from Qt: the identifiers of each list, which Qt call
//! brackets each change to them, and the rows asked for and held. Nothing here starts a thread or
//! reads a clock, a file or the environment, so each result depends on its arguments alone. The
//! one wait is in `delivery::Deliverer::send`, which sleeps the calling reader thread while the
//! bounded channel to the GUI thread is full. `delivery::Unbounded::send` never waits.

#![forbid(unsafe_code)]

pub mod between;
pub mod bracket;
pub mod delivery;
pub mod eager;
pub mod ids;
pub mod list;
pub mod port;
pub mod tree;
