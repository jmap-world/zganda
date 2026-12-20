// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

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
