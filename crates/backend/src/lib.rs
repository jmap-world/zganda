// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The backend contract: the traits each protocol implements and their value types. It is not
//! written yet: it holds one placeholder, so that the crate and its place in the dependency
//! graph are built and checked.

#![forbid(unsafe_code)]

/// A placeholder backend.
#[derive(Debug)]
pub struct PlaceholderBackend;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backend_names_itself() {
        assert_eq!(format!("{PlaceholderBackend:?}"), "PlaceholderBackend");
    }
}
