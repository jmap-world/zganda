// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The slow group's tests of the core: crates that must fail to compile, each of which runs
//! Cargo.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    /// A shell sees the view model only: the model's fields cannot be named outside the core.
    #[test]
    fn a_shell_cannot_read_the_model() {
        trybuild::TestCases::new().compile_fail("tests/ui/model_fields_are_private.rs");
    }
}
