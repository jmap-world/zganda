// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Queues a call to the thread a Qt object lives on, as each model and record does for its
//! drains and requests.

use core::pin::Pin;

use cxx_qt::{CxxQtThread, Threading, ThreadingQueueError};

/// Queues `call` to the object's thread.
///
/// Only [`ThreadingQueueError::ObjectDestroyed`] is ignored: the object is gone, so no view shows
/// it. Any other error means Qt could not call into a live object, which would leave it stale for
/// good, so it stops the program.
///
/// # Panics
///
/// When Qt refuses to queue a call to a live object.
pub fn queue<T: Threading>(
    thread: &CxxQtThread<T>,
    call: impl FnOnce(Pin<&mut T>) + Send + 'static,
) {
    thread
        .queue(call)
        .or_else(|error| {
            if matches!(error, ThreadingQueueError::ObjectDestroyed) {
                Ok(())
            } else {
                Err(error)
            }
        })
        .expect("a call can be queued to a live object");
}
