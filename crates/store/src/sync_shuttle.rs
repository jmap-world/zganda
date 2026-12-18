// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The thread, lock and channel types of this crate's unit-test build: `shuttle`'s.
//!
//! The `shuttle` scheduler controls these types, so `shuttle::check_random` runs the writer and
//! its callers under many orders of their threads and reports a deadlock with the order that
//! caused it. Every other build takes `std`'s from `sync.rs`. Code that uses these types runs
//! only inside a `shuttle` check.

pub use shuttle::sync::{Arc, Condvar, Mutex, atomic, mpsc};
pub use shuttle::thread;
