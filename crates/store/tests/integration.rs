// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The store through its public interface, on a real database in a temporary directory. These
//! tests live here and not in the crate's unit tests: the unit-test build takes its threads and
//! channels from `shuttle`, which works only inside a `shuttle` check, and the store starts a
//! thread of its own.

#[path = "integration/assign.rs"]
mod assign;
#[path = "integration/commit.rs"]
mod commit;
#[path = "integration/props.rs"]
mod generated;
#[cfg(feature = "testing")]
#[path = "integration/law.rs"]
mod law;
#[path = "integration/read.rs"]
mod read;
#[cfg(test)]
#[path = "integration/support.rs"]
mod support;
#[cfg(feature = "testing")]
#[path = "integration/views.rs"]
mod views;
