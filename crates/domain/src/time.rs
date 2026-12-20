// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The points in time a message carries: when it was received and when it was sent.
//!
//! Both are instants, kept apart by type so that one is not passed for the other. They print in
//! UTC as RFC 3339 does, so that the text has one form whatever offset a server wrote.

use core::fmt;
use core::str::FromStr;

use jiff::Timestamp;

use crate::problems::Problems;

/// Why a text is not a point in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum TimeError {
    /// The text is not an RFC 3339 date and time with an offset.
    #[error("a time is an RFC 3339 date and time with an offset")]
    NotRfc3339,
}

/// Defines an instant, printed as UTC RFC 3339 and read from any RFC 3339 offset.
macro_rules! instant {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(Timestamp);

        impl $name {
            /// The value at the instant `timestamp`.
            #[must_use]
            pub const fn new(timestamp: Timestamp) -> Self {
                Self(timestamp)
            }

            /// The instant.
            #[must_use]
            pub const fn timestamp(self) -> Timestamp {
                self.0
            }
        }

        impl fmt::Display for $name {
            /// Writes the instant in UTC, ending in `Z`, the form its
            /// [`FromStr`](core::str::FromStr) reads.
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0, f)
            }
        }

        impl FromStr for $name {
            type Err = Problems<TimeError>;

            /// Reads an RFC 3339 date and time. An offset other than `Z` is read as the same
            /// instant in UTC.
            fn from_str(text: &str) -> Result<Self, Self::Err> {
                text.parse::<Timestamp>()
                    .map(Self)
                    .map_err(|_not_rfc3339| Problems::from(TimeError::NotRfc3339))
            }
        }
    };
}

instant! {
    /// The instant a message reached the server.
    ReceivedAt
}

instant! {
    /// The instant a message's sender says it was sent.
    SentAt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_prints_in_utc_with_z() {
        let time = "2026-01-02T03:04:05Z".parse::<ReceivedAt>().unwrap();
        insta::assert_snapshot!("received_at_text_form", time.to_string());
        let sent = "2026-01-02T03:04:05Z".parse::<SentAt>().unwrap();
        insta::assert_snapshot!("sent_at_text_form", sent.to_string());
    }

    #[test]
    fn a_time_with_an_offset_reads_as_the_same_instant() {
        let offset = "2026-01-02T05:04:05+02:00".parse::<ReceivedAt>().unwrap();
        let utc = "2026-01-02T03:04:05Z".parse::<ReceivedAt>().unwrap();
        assert_eq!(offset, utc, "the offset moves the clock, not the instant");
        assert_eq!(
            offset.to_string(),
            "2026-01-02T03:04:05Z",
            "it prints in UTC"
        );
    }

    #[test]
    fn text_that_is_not_a_time_is_refused() {
        for text in ["", "yesterday", "2026-01-02", "2026-01-02T03:04:05"] {
            assert_eq!(
                text.parse::<SentAt>(),
                Err(Problems::from(TimeError::NotRfc3339)),
                "only an RFC 3339 time with an offset is read",
            );
        }
    }

    #[test]
    fn a_time_is_the_instant_it_was_made_from() {
        let timestamp = Timestamp::from_second(0).unwrap();
        assert_eq!(
            SentAt::new(timestamp).timestamp(),
            timestamp,
            "the instant is kept"
        );
        assert_eq!(
            ReceivedAt::new(timestamp).timestamp(),
            timestamp,
            "the instant is kept",
        );
    }
}
