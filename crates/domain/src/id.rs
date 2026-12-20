// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Local identifiers, each typed by what it identifies.
//!
//! An identifier of a mailbox and an identifier of a message are both numbers, but they are not
//! the same type, so one cannot be passed where the other is wanted. The type identified is a
//! marker only: no value of it is stored.

use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use core::num::NonZeroU64;
use core::str::FromStr;

use crate::problems::Problems;

/// A local identifier of a `K`, which is never zero.
///
/// `PhantomData<fn() -> K>` keeps the identifier `Copy`, `Send` and `Sync` whatever `K` is, since
/// no `K` is held. For the same reason its traits are written by hand: a derive would ask each of
/// them of `K` too.
#[repr(transparent)]
pub struct Id<K>(NonZeroU64, PhantomData<fn() -> K>);

/// Why a number or a text is not an identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum IdError {
    /// The number is zero, which no identifier is.
    #[error("an identifier is never zero")]
    Zero,
    /// The text is not a decimal number that fits in 64 bits.
    #[error("an identifier is a decimal number that fits in 64 bits")]
    NotDecimal,
}

impl<K> Id<K> {
    /// The identifier with the number `raw`.
    ///
    /// # Errors
    ///
    /// [`IdError::Zero`] when `raw` is zero.
    pub fn from_raw(raw: u64) -> Result<Self, Problems<IdError>> {
        NonZeroU64::new(raw)
            .map(|number| Self(number, PhantomData))
            .ok_or_else(|| Problems::from(IdError::Zero))
    }

    /// The identifier's number.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }
}

impl<K> Clone for Id<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K> Copy for Id<K> {}

impl<K> PartialEq for Id<K> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<K> Eq for Id<K> {}

impl<K> PartialOrd for Id<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K> Ord for Id<K> {
    /// Orders identifiers by their numbers.
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl<K> Hash for Id<K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<K> fmt::Debug for Id<K> {
    /// Writes `Id(42)`, without the kind, which a derive could not leave out.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Id").field(&self.0).finish()
    }
}

impl<K> fmt::Display for Id<K> {
    /// Writes the number in decimal, the form [`Id::from_str`] reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl<K> FromStr for Id<K> {
    type Err = Problems<IdError>;

    /// Reads an identifier from the decimal text it prints.
    ///
    /// Only that one text is read, so that each identifier has exactly one: a sign, which
    /// `u64`'s own parser accepts, and a leading zero are refused. `"0"` alone is zero.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits_only = text.bytes().all(|byte| byte.is_ascii_digit());
        let leading_zero = text.len() > 1 && text.starts_with('0');
        if !digits_only || leading_zero {
            return Err(Problems::from(IdError::NotDecimal));
        }
        let raw = text
            .parse::<u64>()
            .map_err(|_overflow_or_empty| Problems::from(IdError::NotDecimal))?;
        Self::from_raw(raw)
    }
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;

    use super::*;

    /// A marker that is neither `Copy` nor `Sync`, which an identifier must not ask of it.
    type NotSync = Cell<u8>;

    fn assert_traits<T: Copy + Send + Sync>() {}

    #[test]
    fn zero_is_not_an_identifier() {
        assert_eq!(
            Id::<()>::from_raw(0).map(Id::get),
            Err(Problems::from(IdError::Zero)),
            "zero is refused",
        );
        assert_eq!(
            Id::<()>::from_raw(1).map(Id::get),
            Ok(NonZeroU64::MIN),
            "one is the smallest identifier",
        );
    }

    #[test]
    fn an_identifier_reads_back_from_its_decimal_text() {
        assert_eq!(
            "42".parse::<Id<()>>().map(Id::get),
            Ok(NonZeroU64::new(42).unwrap()),
            "decimal text is read",
        );
        assert_eq!(
            "0".parse::<Id<()>>(),
            Err(Problems::from(IdError::Zero)),
            "zero is refused as text too",
        );
        assert_eq!(
            "-1".parse::<Id<()>>(),
            Err(Problems::from(IdError::NotDecimal)),
            "a sign is not a digit",
        );
        assert_eq!(
            "4x".parse::<Id<()>>(),
            Err(Problems::from(IdError::NotDecimal)),
            "a letter is not a digit",
        );
        for text in ["042", "00", "+42", "", " 42", "٤٢", "18446744073709551616"] {
            assert_eq!(
                text.parse::<Id<()>>(),
                Err(Problems::from(IdError::NotDecimal)),
                "only the text an identifier prints is read",
            );
        }
    }

    #[test]
    fn identifiers_of_any_kind_are_copy_send_and_sync() {
        assert_traits::<Id<NotSync>>();
    }

    #[test]
    fn id_text_form() {
        insta::assert_snapshot!("id_text_form", Id::<()>::from_raw(42).unwrap().to_string());
    }

    #[test]
    fn an_identifier_hashes_its_number() {
        let hash_of = |id: Id<()>| {
            let mut hasher = std::hash::DefaultHasher::new();
            id.hash(&mut hasher);
            hasher.finish()
        };
        let one = Id::from_raw(1).unwrap();
        assert_eq!(hash_of(one), hash_of(one), "equal identifiers hash alike");
        assert_ne!(
            hash_of(one),
            hash_of(Id::from_raw(2).unwrap()),
            "the number is hashed"
        );
    }
}
