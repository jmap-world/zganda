// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The thread, lock, atomic and channel types the writer and its callers are built from: `std`'s.
//!
//! This crate's own unit-test build takes `shuttle`'s from `sync_shuttle.rs` in their place, so
//! that a test can run the writer and its callers under many orders of their threads. The rest
//! of the crate names threads, locks and channels only through this module, so that the test
//! build reaches all of them.

pub(crate) use std::sync::{Arc, Mutex, MutexGuard, atomic, mpsc};
pub(crate) use std::thread;

/// Sleeps the calling thread for `time`.
pub(crate) fn pause(time: core::time::Duration) {
    thread::sleep(time);
}
