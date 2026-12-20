// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A server's sort order of an entity.

use super::decimal_number;

decimal_number! {
    /// A position in the order the server sorts a list by, which only compares.
    SortOrder
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::NumberError;
    use crate::problems::Problems;

    #[test]
    fn sort_order_reads_back_from_its_decimal_text() {
        assert_eq!(
            "42".parse::<SortOrder>(),
            Ok(SortOrder::new(42)),
            "decimal text is read"
        );
        assert_eq!(
            SortOrder::new(u64::MAX).to_string().parse::<SortOrder>(),
            Ok(SortOrder::new(u64::MAX))
        );
        for text in ["", "-1", "+1", "042", " 1", "1x"] {
            assert_eq!(
                text.parse::<SortOrder>(),
                Err(Problems::from(NumberError::NotDecimal)),
                "only the text a number prints is read",
            );
        }
        assert_eq!(
            "18446744073709551616".parse::<SortOrder>(),
            Err(Problems::from(NumberError::TooLarge)),
            "a number of more than 64 bits is too large",
        );
    }

    #[test]
    fn sort_order_text_form() {
        insta::assert_snapshot!("sort_order_text_form", SortOrder::new(42).to_string());
    }
}
