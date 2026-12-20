// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Properties of the domain that draw their inputs from the shared generators. They live here and
//! not in the crate's unit tests: the testkit depends on this crate, and a unit-test build would
//! hold two copies of it, whose types are not the same type.

#[path = "integration/address.rs"]
mod address;
#[path = "integration/change.rs"]
mod change;
#[path = "integration/command.rs"]
mod command;
#[path = "integration/diff.rs"]
mod diff;
#[path = "integration/domain_name.rs"]
mod domain_name;
#[path = "integration/entity.rs"]
mod entity;
#[path = "integration/id.rs"]
mod id;
#[path = "integration/number.rs"]
mod number;
#[path = "integration/registry.rs"]
mod registry;
#[path = "integration/spoof.rs"]
mod spoof;
#[path = "integration/text.rs"]
mod text;
