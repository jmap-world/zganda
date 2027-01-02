// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The whole runtime on a real store in a temporary directory, driven through its handle, with a
//! shell that records what it is given and no Qt. These tests live here and not in the crate's
//! unit tests, whose threads and channels are `shuttle`'s.

#[cfg(test)]
#[path = "integration/log.rs"]
mod log;
#[cfg(test)]
#[path = "integration/props.rs"]
mod props;
#[cfg(test)]
#[path = "integration/recorder.rs"]
mod recorder;
#[cfg(test)]
#[path = "integration/start.rs"]
mod start;
#[cfg(test)]
#[path = "integration/support.rs"]
mod support;
#[cfg(test)]
#[path = "integration/whole_core.rs"]
mod whole_core;
