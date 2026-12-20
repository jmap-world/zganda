// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Numbers of the mail domain: sizes, sort orders, counts, and rows of a list.
//!
//! The numbers that have no bound but their width share one text form, the canonical decimal
//! one. Rows and row counts are bounded by what a Qt item model can address.

mod count;
mod message_size;
mod row;
mod sort_order;

pub use count::Count;
pub use message_size::MessageSize;
pub use row::{ROW_MAX, Row, RowCount};
pub use sort_order::SortOrder;

/// Why a number or a text is not a value of this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum NumberError {
    /// The text is not a decimal number written in its one canonical form.
    #[error("a number is written in decimal digits only, with no leading zero")]
    NotDecimal,
    /// The number is more than the type holds.
    #[error("the number is larger than the type holds")]
    TooLarge,
    /// The number is zero, which the type does not hold.
    #[error("the number is zero, which the type does not hold")]
    Zero,
}

/// Reads the canonical decimal text of a 64-bit number.
///
/// Only the text a number prints is read, so that each number has exactly one text: a sign,
/// which `u64`'s own parser accepts, and a leading zero are refused. `"0"` alone is zero.
///
/// # Errors
///
/// [`NumberError::NotDecimal`] when the text is empty or not canonical decimal, and
/// [`NumberError::TooLarge`] when it is a number of more than 64 bits.
pub(crate) fn parse_decimal(text: &str) -> Result<u64, NumberError> {
    let digits_only = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if !digits_only || leading_zero {
        return Err(NumberError::NotDecimal);
    }
    text.parse::<u64>()
        .map_err(|_overflow| NumberError::TooLarge)
}

/// Defines a number of 64 bits with no invariant, printed and read in decimal.
macro_rules! decimal_number {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u64);

        impl $name {
            /// The value with the number `number`.
            #[must_use]
            pub const fn new(number: u64) -> Self {
                Self(number)
            }

            /// The number.
            #[must_use]
            pub const fn get(self) -> u64 {
                self.0
            }
        }

        impl core::fmt::Display for $name {
            /// Writes the number in decimal, the form its [`FromStr`](core::str::FromStr)
            /// reads.
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Display::fmt(&self.0, f)
            }
        }

        impl core::str::FromStr for $name {
            type Err = $crate::problems::Problems<$crate::number::NumberError>;

            /// Reads the canonical decimal text of a number.
            fn from_str(text: &str) -> Result<Self, Self::Err> {
                $crate::number::parse_decimal(text)
                    .map(Self)
                    .map_err($crate::problems::Problems::from)
            }
        }
    };
}

pub(crate) use decimal_number;
