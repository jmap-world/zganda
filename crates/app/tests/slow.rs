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
        let cases = trybuild::TestCases::new();
        cases.compile_fail("tests/ui/model_fields_are_private.rs");
        cases.compile_fail("tests/ui/the_model_is_read_outside.rs");
    }

    /// Only a reply raises `Event::Replied`: its content cannot be built outside the core.
    #[test]
    fn a_shell_cannot_build_a_reply_s_event() {
        trybuild::TestCases::new().compile_fail("tests/ui/a_reply_s_event_is_built_outside.rs");
    }

    /// A program that uses the core and the kit does compile, so the cases above do not fail
    /// because the harness cannot build against the two crates.
    #[test]
    fn the_core_s_own_types_cross() {
        trybuild::TestCases::new().pass("tests/ui/the_core_s_own_types_cross.rs");
    }
}
