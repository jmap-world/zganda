// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Properties of the models that draw their inputs from the shared generators. They reach the
//! crate through its public interface alone, as the shell does.

#[path = "integration/bracket.rs"]
mod bracket;

#[path = "integration/delivery.rs"]
mod delivery;

#[path = "integration/list.rs"]
mod list;

#[path = "integration/tree.rs"]
mod tree;
