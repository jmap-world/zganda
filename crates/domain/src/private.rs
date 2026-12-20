// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A value that holds private content, which is never written to a log by accident.
//!
//! Names, addresses, subjects and the like must not reach a log or a crash report. Wrapping the
//! content in [`Private`] makes `{:?}` print a placeholder, and leaves out `Display`, so that the
//! content is written only where code asks for it by name with [`Private::expose`].

use core::fmt;

/// Private content, whose `Debug` form shows nothing of it.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Private<T>(T);

impl<T> Private<T> {
    /// Wraps the content.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// The content, for the code that needs it.
    #[must_use]
    pub const fn expose(&self) -> &T {
        &self.0
    }

    /// The content, taken out of its wrapper.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> fmt::Debug for Private<T> {
    /// Writes a placeholder in place of the content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<private>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_debug_prints_no_content() {
        assert_eq!(
            format!("{:?}", Private::new("alice")),
            "<private>",
            "the content must not appear in the debug form",
        );
    }

    #[test]
    fn private_content_is_reached_by_name() {
        let private = Private::new(String::from("alice"));
        assert_eq!(private.expose(), "alice", "expose gives the content");
        assert_eq!(
            private.into_inner(),
            "alice",
            "into_inner gives the content"
        );
    }
}
