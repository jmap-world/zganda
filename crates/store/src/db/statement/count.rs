// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The statements that keep and read the counts of a mailbox's messages.
//!
//! A group of statements is an enum of its own, held by one variant of `Statement`, so that
//! `Statement::sql` stays short. To add a group: write its enum here beside this one, with
//! `Default` (see below), `Clone`, `Copy`, `strum::VariantArray` and `strum::IntoStaticStr`; give
//! `Statement` a variant that holds it; and add the group's arm to `Statement::sql`, which the
//! compiler asks for, and a branch for it to `Statement::name` and `Statement::members`, which
//! only the tests ask for: they refuse a group that `members` leaves unlisted, and two
//! statements that `name` gives one name.

/// A statement of the counts.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, strum::VariantArray, strum::IntoStaticStr)]
pub enum CountStatement {
    /// Adds one to the count of the messages a mailbox holds, writing its row when it has none.
    // The default, which `strum::EnumIter` puts in the variant of `Statement` that holds the group
    // when it lists the others; `Statement::members` replaces it with every statement of the group.
    #[default]
    RaiseMailboxCount,
    /// Takes one from the count of a mailbox, where more than one message is counted.
    LowerMailboxCount,
    /// Deletes the row of a mailbox that counts one message.
    DeleteMailboxCount,
    /// Adds one to the count of a mailbox's messages that carry a keyword of a text, which
    /// `InsertKeyword` wrote, writing the row when there is none.
    RaiseKeywordCount,
    /// Takes one from the count of a mailbox and keyword, where more than one is counted.
    LowerKeywordCount,
    /// Deletes the row of a mailbox and keyword that counts one message.
    DeleteKeywordCount,
    /// The count of the messages a mailbox holds, no row when it holds none.
    ReadMailboxCount,
    /// The count of a mailbox's messages that carry a keyword of a text, no row when none does
    /// or the text is no keyword's.
    ReadKeywordCount,
    /// Each pair of a mailbox and keyword whose kept count differs from the one the message rows
    /// give, with the kept count and the real one; a missing row is a kept count of 0.
    #[cfg(any(test, feature = "testing"))]
    CountsCheck,
}

impl CountStatement {
    /// The statement's SQL.
    #[must_use]
    pub const fn sql(self) -> &'static str {
        match self {
            Self::RaiseMailboxCount => RAISE_MAILBOX_COUNT,
            Self::LowerMailboxCount => LOWER_MAILBOX_COUNT,
            Self::DeleteMailboxCount => DELETE_MAILBOX_COUNT,
            Self::RaiseKeywordCount => RAISE_KEYWORD_COUNT,
            Self::LowerKeywordCount => LOWER_KEYWORD_COUNT,
            Self::DeleteKeywordCount => DELETE_KEYWORD_COUNT,
            Self::ReadMailboxCount => READ_MAILBOX_COUNT,
            Self::ReadKeywordCount => READ_KEYWORD_COUNT,
            #[cfg(any(test, feature = "testing"))]
            Self::CountsCheck => COUNTS_CHECK,
        }
    }
}

// The counts of a mailbox and of a keyword in it. A keyword is named by its text, as when a
// message is given a keyword, and a text no keyword has finds no row.

const RAISE_MAILBOX_COUNT: &str = "INSERT INTO mailbox_count (mailbox, keyword, messages)
     VALUES (?1, 0, 1)
     ON CONFLICT (mailbox, keyword) DO UPDATE SET messages = messages + 1";

const LOWER_MAILBOX_COUNT: &str = "UPDATE mailbox_count SET messages = messages - 1
     WHERE mailbox = ?1 AND keyword = 0 AND messages > 1";

const DELETE_MAILBOX_COUNT: &str =
    "DELETE FROM mailbox_count WHERE mailbox = ?1 AND keyword = 0 AND messages = 1";

// SQLite reads `ON CONFLICT` after an insert from a select as the insert's only when the select
// has a `WHERE`.
const RAISE_KEYWORD_COUNT: &str = "INSERT INTO mailbox_count (mailbox, keyword, messages)
     SELECT ?1, id, 1 FROM keyword WHERE name = ?2
     ON CONFLICT (mailbox, keyword) DO UPDATE SET messages = messages + 1";

const LOWER_KEYWORD_COUNT: &str = "UPDATE mailbox_count SET messages = messages - 1
     WHERE mailbox = ?1 AND keyword = (SELECT id FROM keyword WHERE name = ?2)
     AND messages > 1";

const DELETE_KEYWORD_COUNT: &str = "DELETE FROM mailbox_count
     WHERE mailbox = ?1 AND keyword = (SELECT id FROM keyword WHERE name = ?2)
     AND messages = 1";

const READ_MAILBOX_COUNT: &str =
    "SELECT messages FROM mailbox_count WHERE mailbox = ?1 AND keyword = 0";

const READ_KEYWORD_COUNT: &str = "SELECT messages FROM mailbox_count
     WHERE mailbox = ?1 AND keyword = (SELECT id FROM keyword WHERE name = ?2)";

// Counts the messages of each mailbox and of each mailbox and keyword from the rows of the
// messages, and lists each pair where the kept count is another number or has no row, then each
// kept row that no message gives.
#[cfg(any(test, feature = "testing"))]
const COUNTS_CHECK: &str = "WITH real (mailbox, keyword, messages) AS (
         SELECT mailbox, 0, count(*) FROM message_mailbox GROUP BY mailbox
         UNION ALL
         SELECT message_mailbox.mailbox, message_keyword.keyword, count(*)
         FROM message_mailbox
         JOIN message_keyword ON message_keyword.message = message_mailbox.message
         GROUP BY message_mailbox.mailbox, message_keyword.keyword
     )
     SELECT real.mailbox, real.keyword, coalesce(mailbox_count.messages, 0), real.messages
     FROM real
     LEFT JOIN mailbox_count
         ON mailbox_count.mailbox = real.mailbox AND mailbox_count.keyword = real.keyword
     WHERE coalesce(mailbox_count.messages, 0) <> real.messages
     UNION ALL
     SELECT mailbox, keyword, messages, 0 FROM mailbox_count
     WHERE NOT EXISTS (
         SELECT 1 FROM real
         WHERE real.mailbox = mailbox_count.mailbox AND real.keyword = mailbox_count.keyword
     )";
