// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The repairs that reading what a server sent may need, and where in the input each applied.
//!
//! Servers send text that breaks the standards in small, known ways. Reading such text repairs
//! or accepts it, and each repair is described here as data, so that the caller can record each
//! tolerance rather than have it disappear.

/// A position in the input, counted in bytes from its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteOffset(usize);

impl ByteOffset {
    /// The position `offset` bytes from the start of the input.
    #[must_use]
    pub const fn new(offset: usize) -> Self {
        Self(offset)
    }

    /// The number of bytes from the start of the input.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

/// A departure from a standard that reading a server's input repaired or accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tolerance {
    /// White space before or after the value was removed.
    SurroundingWhiteSpace,
    /// A dot at the end of a domain name was removed.
    DomainTrailingDot,
    /// A local part longer than RFC 5321 allows was kept as sent.
    LongLocalPart,
    /// A local part with a leading, trailing or doubled dot was kept as sent.
    LocalPartDots,
    /// Text longer than its bound was cut at a grapheme cluster boundary.
    TextCut,
    /// Upper-case letters were lowered.
    Lowered,
}

impl Tolerance {
    /// Whether the repair changes the text, rather than only accepting it as sent.
    ///
    /// Reading a value's own text again must not report a tolerance that changes the text,
    /// since the first reading already made that change.
    #[must_use]
    pub const fn changes_text(self) -> bool {
        match self {
            Self::SurroundingWhiteSpace
            | Self::DomainTrailingDot
            | Self::TextCut
            | Self::Lowered => true,
            Self::LongLocalPart | Self::LocalPartDots => false,
        }
    }
}

/// A tolerance, and where in the input it applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tolerated {
    tolerance: Tolerance,
    offset: ByteOffset,
}

impl Tolerated {
    /// The tolerance `tolerance`, applied at `offset`.
    #[must_use]
    pub const fn new(tolerance: Tolerance, offset: ByteOffset) -> Self {
        Self { tolerance, offset }
    }

    /// What was repaired or accepted.
    #[must_use]
    pub const fn tolerance(self) -> Tolerance {
        self.tolerance
    }

    /// Where in the input it applied.
    #[must_use]
    pub const fn offset(self) -> ByteOffset {
        self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_repairs_that_change_text_say_so() {
        assert!(
            Tolerance::SurroundingWhiteSpace.changes_text(),
            "a trim changes the text"
        );
        assert!(
            Tolerance::DomainTrailingDot.changes_text(),
            "removing a dot changes the text"
        );
        assert!(
            !Tolerance::LongLocalPart.changes_text(),
            "a long local part is kept as sent"
        );
        assert!(
            !Tolerance::LocalPartDots.changes_text(),
            "dots are kept as sent"
        );
        assert!(Tolerance::TextCut.changes_text(), "a cut changes the text");
        assert!(
            Tolerance::Lowered.changes_text(),
            "lowering changes the text"
        );
    }

    #[test]
    fn a_tolerance_keeps_what_it_repaired_and_where() {
        let tolerated = Tolerated::new(Tolerance::Lowered, ByteOffset::new(3));
        assert_eq!(
            tolerated.tolerance(),
            Tolerance::Lowered,
            "the tolerance is kept"
        );
        assert_eq!(tolerated.offset().get(), 3, "the offset is kept");
    }
}
