// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The engine: accounts, scheduling, outbox replay and reconciliation. It is not written yet: it
//! holds one placeholder service, which the runtime calls for the placeholder core.

#![forbid(unsafe_code)]

/// A placeholder service; its answer comes from the store.
#[derive(Debug)]
pub struct PlaceholderService;

impl PlaceholderService {
    /// Asks the store for the placeholder's number.
    #[must_use]
    pub const fn answer(&self) -> u32 {
        zganda_store::placeholder_number()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_answers_from_the_store() {
        assert_eq!(PlaceholderService.answer(), 42);
    }
}
