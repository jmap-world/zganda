// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The backend contract: the traits each protocol implements and their value types. In stage 0
//! it holds one placeholder, which the stage that writes the contract deletes.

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
