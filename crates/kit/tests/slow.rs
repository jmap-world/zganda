// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The slow group's tests of the kit: crates that must fail to compile, each of which runs Cargo.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    /// Events, effects and view models are owned data that can be cloned, compared and printed,
    /// so no closure, lock, channel or borrow crosses the core's edge.
    #[test]
    fn what_is_not_plain_data_does_not_cross() {
        let cases = trybuild::TestCases::new();
        cases.compile_fail("tests/ui/event_holds_a_closure.rs");
        cases.compile_fail("tests/ui/event_holds_a_shared_lock.rs");
        cases.compile_fail("tests/ui/effect_holds_a_sender.rs");
        cases.compile_fail("tests/ui/view_model_borrows.rs");
    }

    /// An operation's kind settles whether it is replied to, and with what.
    #[test]
    fn an_operation_keeps_to_its_kind() {
        let cases = trybuild::TestCases::new();
        cases.compile_fail("tests/ui/a_notify_asked_for_a_reply.rs");
        cases.compile_fail("tests/ui/a_reply_of_another_type.rs");
    }
}
