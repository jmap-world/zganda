// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! One level of a mailbox's name.

use crate::text::name;

/// The most octets one level of a mailbox's name holds, in NFC.
///
/// Far longer than any name a server or a user gives a mailbox, and short enough to keep in
/// every row of the mailbox list.
pub const MAILBOX_NAME_MAX_OCTETS: usize = 1_024;

name! {
    /// One level of a mailbox's name: NFC text, not empty, of at most
    /// [`MAILBOX_NAME_MAX_OCTETS`] octets. The levels above it are its parents' names.
    MailboxName, MAILBOX_NAME_MAX_OCTETS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mailbox_name_text_form() {
        insta::assert_snapshot!(
            "mailbox_name_text_form",
            MailboxName::typed("Archive").unwrap().as_str()
        );
    }
}
