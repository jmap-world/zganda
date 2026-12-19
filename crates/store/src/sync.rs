// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The thread, lock, atomic and channel types the writer and its callers are built from: `std`'s.
//!
//! This crate's own unit-test build takes `shuttle`'s from `sync_shuttle.rs` in their place, so
//! that a test can run the writer and its callers under many orders of their threads. The rest
//! of the crate names threads, locks and channels only through this module, so that the test
//! build reaches all of them.

pub(crate) use std::sync::{Arc, Condvar, Mutex, MutexGuard, atomic, mpsc};
pub(crate) use std::thread;

/// Sleeps the calling thread for `time`.
pub(crate) fn pause(time: core::time::Duration) {
    thread::sleep(time);
}
