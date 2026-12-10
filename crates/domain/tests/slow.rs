// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The slow group's tests of the domain: crates that must fail to compile, each of which runs
//! Cargo.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    /// A validated value is made only by its constructor: its fields cannot be named outside
    /// the crate, so a check cannot be passed by.
    #[test]
    fn a_validated_value_cannot_be_built_outside_the_crate() {
        let cases = trybuild::TestCases::new();
        cases.compile_fail("tests/ui/*.rs");
    }
}
