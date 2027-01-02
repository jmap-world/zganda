// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The thread and channel types of this crate's unit-test build: `shuttle`'s.
//!
//! The `shuttle` scheduler controls these types, so `shuttle::check_random` runs the core's
//! thread under many orders of the threads and reports a deadlock with the order that caused
//! it. Every other build takes `std`'s from `sync.rs`. Code that uses these types runs only inside
//! a `shuttle` check.
//!
//! The locks are here alone, for the tests: the code that runs on these threads holds none but the
//! log's, which is always the standard library's and is taken only where a subscriber is installed.

pub(crate) use shuttle::sync::{Arc, Mutex, mpsc};
pub(crate) use shuttle::thread;
