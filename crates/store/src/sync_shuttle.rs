// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The thread, lock and channel types of this crate's unit-test build: `shuttle`'s.
//!
//! The `shuttle` scheduler controls these types, so `shuttle::check_random` runs the writer and
//! its callers under many orders of their threads and reports a deadlock with the order that
//! caused it. Every other build takes `std`'s from `sync.rs`. Code that uses these types runs
//! only inside a `shuttle` check.

pub(crate) use shuttle::sync::{Arc, Mutex, MutexGuard, atomic, mpsc};
pub(crate) use shuttle::thread;

/// Lets the other threads run. `shuttle` has no clock, so a sleep is a yield: the sleeper waits
/// for the others to move, as it would in time.
pub(crate) fn pause(_time: core::time::Duration) {
    thread::yield_now();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_lets_another_thread_run() {
        shuttle::check_random(
            || {
                let done = Arc::new(atomic::AtomicBool::new(false));
                let other = {
                    let flag = Arc::clone(&done);
                    thread::spawn(move || flag.store(true, atomic::Ordering::SeqCst))
                };
                while !done.load(atomic::Ordering::SeqCst) {
                    pause(core::time::Duration::from_millis(1));
                }
                other.join().unwrap();
            },
            50,
        );
    }
}
