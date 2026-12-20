// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Confusable skeletons.

use core::fmt;

/// The confusable skeleton of a text, as UTS #39 §4 defines it.
///
/// The skeleton is the text in NFD, without default ignorable code points, with each character
/// replaced by the prototype of its class of look-alikes, and in NFD again.
///
/// Two texts whose skeletons are equal may look the same to a reader, such as `paypal` written
/// with a Latin `a` and with a Cyrillic `а`. A skeleton is for comparing, never for showing.
///
/// A skeleton is private content, since it is made from a name or an address: its `Debug` form
/// names its type only, and it has no `Display`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Skeleton(Box<str>);

impl Skeleton {
    /// The skeleton of `text`.
    pub(crate) fn of(text: &str) -> Self {
        Self(
            unicode_security::skeleton(text)
                .collect::<String>()
                .into_boxed_str(),
        )
    }

    /// The skeleton's text, for a store that indexes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Skeleton {
    /// Writes the type's name only, since the skeleton is made from private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Skeleton")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_debug_prints_no_content() {
        assert_eq!(
            format!("{:?}", Skeleton::of("secret")),
            "Skeleton",
            "the content must not appear in the debug form"
        );
    }

    #[test]
    fn default_ignorable_code_points_are_left_out() {
        assert_eq!(
            Skeleton::of("pay\u{200b}pal"),
            Skeleton::of("paypal"),
            "a zero width space changes nothing a reader sees"
        );
    }

    #[test]
    fn the_skeleton_text_is_made_of_prototypes() {
        assert_eq!(
            Skeleton::of("p\u{430}y").as_str(),
            "pay",
            "a Cyrillic a becomes the Latin a it looks like"
        );
    }
}
