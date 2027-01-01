// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Why the runtime could not start.

use zganda_store::StoreError;

/// Why the runtime could not start.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    /// The system names no directory for the user's data.
    #[error("no data directory could be found")]
    NoDataDirectory,
    /// The store could not be opened or read.
    #[error("the store could not be opened: {0}")]
    Store(#[from] StoreError),
    /// The system started no further thread.
    #[error("a thread could not be started")]
    Thread,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_error_says_what_went_wrong() {
        assert_eq!(
            StartError::from(StoreError::NoReader).to_string(),
            "the store could not be opened: every reader of the store is taken"
        );
        assert_eq!(
            StartError::Thread.to_string(),
            "a thread could not be started"
        );
    }
}
