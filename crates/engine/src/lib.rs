// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The engine: accounts, scheduling, outbox replay and reconciliation. It is not written yet: it
//! holds one placeholder service, which the runtime calls for the placeholder core.

#![forbid(unsafe_code)]

/// A placeholder service with a fixed answer.
#[derive(Debug)]
pub struct PlaceholderService;

impl PlaceholderService {
    /// The placeholder's number.
    #[must_use]
    pub const fn answer(&self) -> u32 {
        42
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_answers_42() {
        assert_eq!(PlaceholderService.answer(), 42);
    }
}
