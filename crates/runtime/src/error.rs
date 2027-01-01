// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Why the runtime could not start.

use std::fmt;

/// Why the runtime could not start.
#[derive(Debug)]
pub enum StartError {
    /// The system names no directory for the user's data.
    NoDataDirectory,
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDataDirectory => f.write_str("no data directory could be found"),
        }
    }
}

impl std::error::Error for StartError {}
