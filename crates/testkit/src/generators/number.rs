// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for rows, row counts and points in time.

use proptest::prelude::*;
use zganda_domain::number::{ROW_MAX, Row, RowCount};
use zganda_domain::time::{ReceivedAt, SentAt};

/// Any row, built by [`Row::new`] from a number up to [`ROW_MAX`].
///
/// # Panics
///
/// When [`Row::new`] refuses a number within its bound, which it must accept. The test that draws
/// the value then fails, instead of the value being left out.
pub fn row() -> impl Strategy<Value = Row> {
    (0..=ROW_MAX).prop_map(|number| Row::new(number).expect("a number up to the most is a row"))
}

/// Any row count, built by [`RowCount::new`] from a number from one to [`ROW_MAX`].
///
/// # Panics
///
/// When [`RowCount::new`] refuses a number within its bounds, which it must accept. The test that
/// draws the value then fails, instead of the value being left out.
pub fn row_count() -> impl Strategy<Value = RowCount> {
    (1..=ROW_MAX).prop_map(|number| {
        RowCount::new(number).expect("a number from one to the most is a row count")
    })
}

/// The text of a whole second between years 0 and 9999, which `jiff::Timestamp` holds, ending
/// in `Z`. Days stop at the 28th, which every month has.
fn second_text() -> impl Strategy<Value = String> {
    (
        0_u16..=9_999,
        1_u8..=12,
        1_u8..=28,
        0_u8..=23,
        0_u8..=59,
        0_u8..=59,
    )
        .prop_map(|(year, month, day, hour, minute, second)| {
            format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
        })
}

/// Any time of reception at a whole second, built by reading its RFC 3339 text.
///
/// # Panics
///
/// When the text of a valid time is refused, which it must not be. The test that draws the value
/// then fails, instead of the value being left out.
pub fn received_at() -> impl Strategy<Value = ReceivedAt> {
    second_text().prop_map(|text| {
        text.parse()
            .expect("the text of a time in range is a time of reception")
    })
}

/// Any time of sending at a whole second, built by reading its RFC 3339 text.
///
/// # Panics
///
/// When the text of a valid time is refused, which it must not be. The test that draws the value
/// then fails, instead of the value being left out.
pub fn sent_at() -> impl Strategy<Value = SentAt> {
    second_text().prop_map(|text| {
        text.parse()
            .expect("the text of a time in range is a time of sending")
    })
}
