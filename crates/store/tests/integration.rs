// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
