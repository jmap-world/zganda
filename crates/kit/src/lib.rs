// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The core's framework: the app trait, commands and the operation kinds. It is not written yet:
//! it holds one placeholder, so that the crate and its place in the dependency graph are built
//! and checked.

#![forbid(unsafe_code)]

/// A placeholder item of the framework.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceholderKitItem;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_item_equals_itself() {
        let item = PlaceholderKitItem;
        let copy = item;
        assert_eq!(item, copy);
    }
}
