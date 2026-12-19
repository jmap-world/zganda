// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The statements that list a view's rows, pick out those of a few candidates, and compare two
//! rows in a view's order.
//!
//! A message list is ordered by `(received_s, received_ns, message)`, all ascending or all
//! descending, which is the key of `message_mailbox` after the mailbox. Every statement here that
//! speaks of that order writes the three columns in that order, so that the order has one
//! definition in SQL: listing a view and placing a row in it cannot disagree. Each direction and
//! each keyword test is a statement of its own, since SQL text is never built from a value.
//!
//! A keyword is named by its number in the `keyword` table, which `KeywordId` reads. No row of
//! `message_keyword` holds the number 0, so 0 stands for a keyword no message ever carried.

/// A statement of a view's lists.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, strum::VariantArray, strum::IntoStaticStr)]
pub enum ViewStatement {
    /// The number of the keyword of a text, no row when no message was ever given it.
    // The default, which `strum::EnumIter` puts in the variant of `Statement` that holds the group
    // when it lists the others; `Statement::members` replaces it with every statement of the group.
    #[default]
    KeywordId,
    /// The messages of a mailbox, oldest first; the bound on the rows is the last parameter.
    ListMessagesAscending,
    /// The messages of a mailbox, newest first.
    ListMessagesDescending,
    /// The messages of a mailbox that carry a keyword, oldest first.
    ListMessagesHavingAscending,
    /// The messages of a mailbox that carry a keyword, newest first.
    ListMessagesHavingDescending,
    /// The messages of a mailbox that do not carry a keyword, oldest first.
    ListMessagesLackingAscending,
    /// The messages of a mailbox that do not carry a keyword, newest first.
    ListMessagesLackingDescending,
    /// Those of the messages of a JSON array that are in a mailbox, oldest first.
    MatchingMessagesAscending,
    /// Those of the messages of a JSON array that are in a mailbox, newest first.
    MatchingMessagesDescending,
    /// Those of the messages of a JSON array that are in a mailbox and carry a keyword, oldest
    /// first.
    MatchingMessagesHavingAscending,
    /// Those of the messages of a JSON array that are in a mailbox and carry a keyword, newest
    /// first.
    MatchingMessagesHavingDescending,
    /// Those of the messages of a JSON array that are in a mailbox and do not carry a keyword,
    /// oldest first.
    MatchingMessagesLackingAscending,
    /// Those of the messages of a JSON array that are in a mailbox and do not carry a keyword,
    /// newest first.
    MatchingMessagesLackingDescending,
    /// One row holding whether the first of two messages comes before the second in a mailbox,
    /// oldest first; no row when either is not filed there.
    MessagePrecedesAscending,
    /// As `MessagePrecedesAscending`, newest first.
    MessagePrecedesDescending,
    /// The mailboxes of an account in display order.
    ListMailboxes,
}

impl ViewStatement {
    /// The statement's SQL.
    #[must_use]
    pub const fn sql(self) -> &'static str {
        match self {
            Self::KeywordId => "SELECT id FROM keyword WHERE name = ?1",
            Self::ListMessagesAscending => LIST_MESSAGES_ASCENDING,
            Self::ListMessagesDescending => LIST_MESSAGES_DESCENDING,
            Self::ListMessagesHavingAscending => LIST_MESSAGES_HAVING_ASCENDING,
            Self::ListMessagesHavingDescending => LIST_MESSAGES_HAVING_DESCENDING,
            Self::ListMessagesLackingAscending => LIST_MESSAGES_LACKING_ASCENDING,
            Self::ListMessagesLackingDescending => LIST_MESSAGES_LACKING_DESCENDING,
            Self::MatchingMessagesAscending => MATCHING_MESSAGES_ASCENDING,
            Self::MatchingMessagesDescending => MATCHING_MESSAGES_DESCENDING,
            Self::MatchingMessagesHavingAscending => MATCHING_MESSAGES_HAVING_ASCENDING,
            Self::MatchingMessagesHavingDescending => MATCHING_MESSAGES_HAVING_DESCENDING,
            Self::MatchingMessagesLackingAscending => MATCHING_MESSAGES_LACKING_ASCENDING,
            Self::MatchingMessagesLackingDescending => MATCHING_MESSAGES_LACKING_DESCENDING,
            Self::MessagePrecedesAscending => MESSAGE_PRECEDES_ASCENDING,
            Self::MessagePrecedesDescending => MESSAGE_PRECEDES_DESCENDING,
            Self::ListMailboxes => LIST_MAILBOXES,
        }
    }
}

// A list reads the key of `message_mailbox` in one direction and stops at the bound in `?` last,
// which a caller sets one above the most it keeps, so that it learns of a list that is too long
// without reading it whole. The keyword test is a probe of `message_keyword`'s key for each row
// listed.

const LIST_MESSAGES_ASCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     ORDER BY received_s, received_ns, message
     LIMIT ?2";

const LIST_MESSAGES_DESCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     ORDER BY received_s DESC, received_ns DESC, message DESC
     LIMIT ?2";

const LIST_MESSAGES_HAVING_ASCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     AND EXISTS (
         SELECT 1 FROM message_keyword
         WHERE message_keyword.message = message_mailbox.message AND message_keyword.keyword = ?2
     )
     ORDER BY received_s, received_ns, message
     LIMIT ?3";

const LIST_MESSAGES_HAVING_DESCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     AND EXISTS (
         SELECT 1 FROM message_keyword
         WHERE message_keyword.message = message_mailbox.message AND message_keyword.keyword = ?2
     )
     ORDER BY received_s DESC, received_ns DESC, message DESC
     LIMIT ?3";

const LIST_MESSAGES_LACKING_ASCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     AND NOT EXISTS (
         SELECT 1 FROM message_keyword
         WHERE message_keyword.message = message_mailbox.message AND message_keyword.keyword = ?2
     )
     ORDER BY received_s, received_ns, message
     LIMIT ?3";

const LIST_MESSAGES_LACKING_DESCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     AND NOT EXISTS (
         SELECT 1 FROM message_keyword
         WHERE message_keyword.message = message_mailbox.message AND message_keyword.keyword = ?2
     )
     ORDER BY received_s DESC, received_ns DESC, message DESC
     LIMIT ?3";

// The candidates of a change are found through `message_mailbox_by_message`, one search for each,
// and only they are sorted, so the work follows their number and not the mailbox's size. `CROSS
// JOIN` makes the candidates the outer loop: left to itself, the planner may instead walk the
// mailbox's rows and test each against the candidates, which the work of a large mailbox grows
// with. A candidate named twice would be found twice, so the caller names each once.

const MATCHING_MESSAGES_ASCENDING: &str = "SELECT mm.message
     FROM json_each(?2) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     ORDER BY mm.received_s, mm.received_ns, mm.message";

const MATCHING_MESSAGES_DESCENDING: &str = "SELECT mm.message
     FROM json_each(?2) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     ORDER BY mm.received_s DESC, mm.received_ns DESC, mm.message DESC";

const MATCHING_MESSAGES_HAVING_ASCENDING: &str = "SELECT mm.message
     FROM json_each(?3) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     AND EXISTS (
         SELECT 1 FROM message_keyword AS k WHERE k.message = mm.message AND k.keyword = ?2
     )
     ORDER BY mm.received_s, mm.received_ns, mm.message";

const MATCHING_MESSAGES_HAVING_DESCENDING: &str = "SELECT mm.message
     FROM json_each(?3) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     AND EXISTS (
         SELECT 1 FROM message_keyword AS k WHERE k.message = mm.message AND k.keyword = ?2
     )
     ORDER BY mm.received_s DESC, mm.received_ns DESC, mm.message DESC";

const MATCHING_MESSAGES_LACKING_ASCENDING: &str = "SELECT mm.message
     FROM json_each(?3) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     AND NOT EXISTS (
         SELECT 1 FROM message_keyword AS k WHERE k.message = mm.message AND k.keyword = ?2
     )
     ORDER BY mm.received_s, mm.received_ns, mm.message";

const MATCHING_MESSAGES_LACKING_DESCENDING: &str = "SELECT mm.message
     FROM json_each(?3) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     AND NOT EXISTS (
         SELECT 1 FROM message_keyword AS k WHERE k.message = mm.message AND k.keyword = ?2
     )
     ORDER BY mm.received_s DESC, mm.received_ns DESC, mm.message DESC";

// Two searches of `message_mailbox_by_message`, which holds the received time as the rest of the
// table's key, and one comparison of the two keys by SQLite.

const MESSAGE_PRECEDES_ASCENDING: &str = "SELECT
         (before.received_s, before.received_ns, before.message)
         < (after.received_s, after.received_ns, after.message)
     FROM message_mailbox AS before, message_mailbox AS after
     WHERE before.mailbox = ?1 AND before.message = ?2
     AND after.mailbox = ?1 AND after.message = ?3";

const MESSAGE_PRECEDES_DESCENDING: &str = "SELECT
         (before.received_s, before.received_ns, before.message)
         > (after.received_s, after.received_ns, after.message)
     FROM message_mailbox AS before, message_mailbox AS after
     WHERE before.mailbox = ?1 AND before.message = ?2
     AND after.mailbox = ?1 AND after.message = ?3";

// The index `mailbox_by_display` holds the three columns, then the row's number, which is the
// identifier, so the last key of the order is free.
const LIST_MAILBOXES: &str = "SELECT id FROM mailbox
     WHERE account = ?1
     ORDER BY sort_order, name COLLATE zganda_root, id
     LIMIT ?2";
