// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A count of entities.

use super::decimal_number;

decimal_number! {
    /// How many of something there are, which may be none.
    Count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::NumberError;
    use crate::problems::Problems;

    #[test]
    fn count_reads_back_from_its_decimal_text() {
        assert_eq!(
            "42".parse::<Count>(),
            Ok(Count::new(42)),
            "decimal text is read"
        );
        assert_eq!(
            Count::new(u64::MAX).to_string().parse::<Count>(),
            Ok(Count::new(u64::MAX))
        );
        for text in ["", "-1", "+1", "042", " 1", "1x"] {
            assert_eq!(
                text.parse::<Count>(),
                Err(Problems::from(NumberError::NotDecimal)),
                "only the text a number prints is read",
            );
        }
        assert_eq!(
            "18446744073709551616".parse::<Count>(),
            Err(Problems::from(NumberError::TooLarge)),
            "a number of more than 64 bits is too large",
        );
    }

    #[test]
    fn count_text_form() {
        insta::assert_snapshot!("count_text_form", Count::new(42).to_string());
    }
}
