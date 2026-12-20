// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The thread and channel types the core's thread is built from: `std`'s.
//!
//! This crate's own unit-test build takes `shuttle`'s from `sync_shuttle.rs` in their place, so
//! that a test can run the core's thread under many orders of the two threads. The rest of the
//! crate names threads and channels only through this module, so that the test build reaches all
//! of them.

pub(crate) use std::{sync::mpsc, thread};
