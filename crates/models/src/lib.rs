// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The state of the item models, kept apart from Qt: the identifiers of each list, which Qt call
//! brackets each change to them, and the rows asked for and held. Nothing here starts a thread or
//! reads a clock, a file or the environment, so each result depends on its arguments alone.

#![forbid(unsafe_code)]

pub mod bracket;
pub mod delivery;
pub mod eager;
pub mod ids;
pub mod list;
pub mod port;
