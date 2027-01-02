// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The composition root. It opens the store, runs the core on a thread of its own, hands each
//! effect to the service that performs it, and gives every front end the same [`Handle`]. A front
//! end is a [`Shell`], which [`start`] is given.

#![forbid(unsafe_code)]

// The unit-test build reads this module from `sync_shuttle.rs`. Two files are used, not items
// under `cfg(test)` and `cfg(not(test))`, because Clippy's `cfg_not_test` refuses code that is
// left out of test builds.
#[cfg_attr(test, path = "sync_shuttle.rs")]
mod sync;

mod core_thread;
mod directory;
mod error;
mod failure;
mod inbox;
pub mod log;
mod lookup;
mod port;
mod router;
mod session;
mod shell;
#[cfg(feature = "testing")]
pub mod testing;
pub mod view;

pub use directory::data_directory;
pub use error::StartError;
pub use failure::{start_database, start_failure, start_versions};
pub use session::{Handle, Runtime, start};
pub use shell::Shell;

#[cfg(test)]
mod tests {
    pub(crate) mod stand_in;
}
