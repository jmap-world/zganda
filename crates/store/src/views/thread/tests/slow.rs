// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Some of the tests of the parent module, whose result depends on the order of the threads, run
//! again with the same bodies at ten times the count they were cut from, since more schedules
//! reach more orders. The module is named `slow` so that the test runner leaves it to the slow
//! group.

use super::*;

/// Ten times the plain count of the fast group.
const SCHEDULES: usize = 10_000;

/// Ten times the count of the tests that make a hundred commits or more.
const LONG_SCHEDULES: usize = 2_500;

#[test]
fn every_view_ends_at_the_model() {
    shuttle::check_random(every_view_ends_at_the_model_body, SCHEDULES);
}

#[test]
fn two_full_sinks_are_closed_in_turn_with_the_queue_full() {
    shuttle::check_random(
        two_full_sinks_are_closed_in_turn_with_the_queue_full_body,
        SCHEDULES,
    );
}

#[test]
fn a_view_is_read_at_exactly_the_commit_taken_up_to() {
    shuttle::check_random(aligned_with_the_commit_taken, LONG_SCHEDULES);
    shuttle::check_pct(aligned_with_the_commit_taken, LONG_SCHEDULES, 3);
}
