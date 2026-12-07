// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The store: schema, the writer, readers and live views. In stage 0 it holds one placeholder,
//! which the stage that builds the store deletes.

#![forbid(unsafe_code)]

/// The placeholder's stored number.
#[must_use]
pub const fn placeholder_number() -> u32 {
    42
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_placeholder_number_is_42() {
        assert_eq!(placeholder_number(), 42);
    }
}
