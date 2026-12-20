// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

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
