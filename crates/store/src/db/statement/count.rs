// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The SQL of the statements that keep and read the counts of a mailbox's messages. `Statement`
//! names each and picks its text.

// The counts of a mailbox and of a keyword in it. A keyword is named by its text, as when a
// message is given a keyword, and a text no keyword has finds no row.

pub(super) const RAISE_MAILBOX_COUNT: &str =
    "INSERT INTO mailbox_count (mailbox, keyword, messages)
     VALUES (?1, 0, 1)
     ON CONFLICT (mailbox, keyword) DO UPDATE SET messages = messages + 1";

pub(super) const LOWER_MAILBOX_COUNT: &str = "UPDATE mailbox_count SET messages = messages - 1
     WHERE mailbox = ?1 AND keyword = 0 AND messages > 1";

pub(super) const DELETE_MAILBOX_COUNT: &str =
    "DELETE FROM mailbox_count WHERE mailbox = ?1 AND keyword = 0 AND messages = 1";

// SQLite reads `ON CONFLICT` after an insert from a select as the insert's only when the select
// has a `WHERE`.
pub(super) const RAISE_KEYWORD_COUNT: &str =
    "INSERT INTO mailbox_count (mailbox, keyword, messages)
     SELECT ?1, id, 1 FROM keyword WHERE name = ?2
     ON CONFLICT (mailbox, keyword) DO UPDATE SET messages = messages + 1";

pub(super) const LOWER_KEYWORD_COUNT: &str = "UPDATE mailbox_count SET messages = messages - 1
     WHERE mailbox = ?1 AND keyword = (SELECT id FROM keyword WHERE name = ?2)
     AND messages > 1";

pub(super) const DELETE_KEYWORD_COUNT: &str = "DELETE FROM mailbox_count
     WHERE mailbox = ?1 AND keyword = (SELECT id FROM keyword WHERE name = ?2)
     AND messages = 1";

pub(super) const READ_MAILBOX_COUNT: &str =
    "SELECT messages FROM mailbox_count WHERE mailbox = ?1 AND keyword = 0";

pub(super) const READ_KEYWORD_COUNT: &str = "SELECT messages FROM mailbox_count
     WHERE mailbox = ?1 AND keyword = (SELECT id FROM keyword WHERE name = ?2)";

// Counts the messages of each mailbox and of each mailbox and keyword from the rows of the
// messages, and lists each pair where the kept count is another number or has no row, then each
// kept row that no message gives.
#[cfg(any(test, feature = "testing"))]
pub(super) const COUNTS_CHECK: &str = "WITH real (mailbox, keyword, messages) AS (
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
