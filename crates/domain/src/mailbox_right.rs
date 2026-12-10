// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! What the user may do with a mailbox and its messages.
//!
//! The rights are those of `myRights` in RFC 8621 §2. A mailbox's rights are a set of them,
//! rather than one boolean per right, so that a right added later changes the type of every
//! decision that lists them.

/// One thing the user may do with a mailbox, named as in RFC 8621 §2.
#[derive(
    Debug,
    PartialOrd,
    Ord,
    Hash,
    enumset::EnumSetType,
    strum::Display,
    strum::EnumString,
    strum::EnumIter,
)]
#[strum(serialize_all = "camelCase")]
pub enum MailboxRight {
    /// Read the messages in the mailbox.
    MayReadItems,
    /// Add messages to the mailbox.
    MayAddItems,
    /// Remove messages from the mailbox.
    MayRemoveItems,
    /// Set or clear the `$seen` keyword on messages in the mailbox.
    MaySetSeen,
    /// Set or clear any other keyword on messages in the mailbox.
    MaySetKeywords,
    /// Create a mailbox below this one.
    MayCreateChild,
    /// Rename the mailbox or move it to another parent.
    MayRename,
    /// Delete the mailbox.
    MayDelete,
    /// Send messages with the mailbox as their source.
    MaySubmit,
}

/// The rights the user has on one mailbox.
pub type MailboxRights = enumset::EnumSet<MailboxRight>;

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator as _;

    use super::*;

    #[test]
    fn the_nine_rights_read_back_from_their_text() {
        let names = [
            "mayReadItems",
            "mayAddItems",
            "mayRemoveItems",
            "maySetSeen",
            "maySetKeywords",
            "mayCreateChild",
            "mayRename",
            "mayDelete",
            "maySubmit",
        ];
        let rights: Vec<MailboxRight> = MailboxRight::iter().collect();
        assert_eq!(rights.len(), names.len(), "nine rights");
        assert_eq!(MailboxRights::all().len(), 9, "the set holds all nine");
        for (name, right) in names.into_iter().zip(rights) {
            assert_eq!(right.to_string(), name, "the text is RFC 8621's");
            assert_eq!(
                name.parse::<MailboxRight>(),
                Ok(right),
                "the text reads back"
            );
        }
    }

    #[test]
    fn mailbox_right_text_form() {
        let text = MailboxRight::iter()
            .map(|right| right.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("mailbox_right_text_form", text);
    }
}
