// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Properties of rows and points in time.

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::number::{Row, RowCount};
    use zganda_domain::time::{ReceivedAt, SentAt};
    use zganda_testkit::generators::number::{received_at, row, row_count, sent_at};

    proptest! {
        #[test]
        fn printing_then_parsing_gives_the_same_row(row in row()) {
            prop_assert_eq!(row.to_string().parse::<Row>(), Ok(row));
        }

        #[test]
        fn printing_then_parsing_gives_the_same_row_count(count in row_count()) {
            prop_assert_eq!(count.to_string().parse::<RowCount>(), Ok(count));
        }

        #[test]
        fn printing_then_parsing_gives_the_same_time(
            received in received_at(),
            sent in sent_at(),
        ) {
            prop_assert_eq!(received.to_string().parse::<ReceivedAt>(), Ok(received));
            prop_assert_eq!(sent.to_string().parse::<SentAt>(), Ok(sent));
        }
    }
}
