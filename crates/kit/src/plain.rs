// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The bound on every value that crosses the core's edge.

use core::fmt;

/// Owned data that can be cloned, compared, printed and sent to another thread.
///
/// A closure, a lock and a borrow do not meet it.
pub trait Plain: Clone + PartialEq + fmt::Debug + Send + 'static {}

impl<T: Clone + PartialEq + fmt::Debug + Send + 'static> Plain for T {}
