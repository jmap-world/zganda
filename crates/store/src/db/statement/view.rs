// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The SQL of the statements that list a view's rows, pick out those of a few candidates, and
//! compare two rows in a view's order.
//!
//! A message list is ordered by `(received_s, received_ns, message)`, all ascending or all
//! descending, which is the key of `message_mailbox` after the mailbox. Every statement here that
//! speaks of that order writes the three columns in that order, so that the order has one
//! definition in SQL: listing a view and placing a row in it cannot disagree. Each direction and
//! each keyword test is a statement of its own, since SQL text is never built from a value.
//!
//! A keyword is named by its number in the `keyword` table, which `KeywordId` reads. No row of
//! `message_keyword` holds the number 0, so 0 stands for a keyword no message ever carried.

// A list reads the key of `message_mailbox` in one direction and stops at the bound in `?` last,
// which a caller sets one above the most it keeps, so that it learns of a list that is too long
// without reading it whole. The keyword test is a probe of `message_keyword`'s key for each row
// listed.

pub(super) const LIST_MESSAGES_ASCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     ORDER BY received_s, received_ns, message
     LIMIT ?2";

pub(super) const LIST_MESSAGES_DESCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     ORDER BY received_s DESC, received_ns DESC, message DESC
     LIMIT ?2";

pub(super) const LIST_MESSAGES_HAVING_ASCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     AND EXISTS (
         SELECT 1 FROM message_keyword
         WHERE message_keyword.message = message_mailbox.message AND message_keyword.keyword = ?2
     )
     ORDER BY received_s, received_ns, message
     LIMIT ?3";

pub(super) const LIST_MESSAGES_HAVING_DESCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     AND EXISTS (
         SELECT 1 FROM message_keyword
         WHERE message_keyword.message = message_mailbox.message AND message_keyword.keyword = ?2
     )
     ORDER BY received_s DESC, received_ns DESC, message DESC
     LIMIT ?3";

pub(super) const LIST_MESSAGES_LACKING_ASCENDING: &str = "SELECT message FROM message_mailbox
     WHERE mailbox = ?1
     AND NOT EXISTS (
         SELECT 1 FROM message_keyword
         WHERE message_keyword.message = message_mailbox.message AND message_keyword.keyword = ?2
     )
     ORDER BY received_s, received_ns, message
     LIMIT ?3";

pub(super) const LIST_MESSAGES_LACKING_DESCENDING: &str = "SELECT message FROM message_mailbox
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

pub(super) const MATCHING_MESSAGES_ASCENDING: &str = "SELECT mm.message
     FROM json_each(?2) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     ORDER BY mm.received_s, mm.received_ns, mm.message";

pub(super) const MATCHING_MESSAGES_DESCENDING: &str = "SELECT mm.message
     FROM json_each(?2) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     ORDER BY mm.received_s DESC, mm.received_ns DESC, mm.message DESC";

pub(super) const MATCHING_MESSAGES_HAVING_ASCENDING: &str = "SELECT mm.message
     FROM json_each(?3) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     AND EXISTS (
         SELECT 1 FROM message_keyword AS k WHERE k.message = mm.message AND k.keyword = ?2
     )
     ORDER BY mm.received_s, mm.received_ns, mm.message";

pub(super) const MATCHING_MESSAGES_HAVING_DESCENDING: &str = "SELECT mm.message
     FROM json_each(?3) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     AND EXISTS (
         SELECT 1 FROM message_keyword AS k WHERE k.message = mm.message AND k.keyword = ?2
     )
     ORDER BY mm.received_s DESC, mm.received_ns DESC, mm.message DESC";

pub(super) const MATCHING_MESSAGES_LACKING_ASCENDING: &str = "SELECT mm.message
     FROM json_each(?3) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     AND NOT EXISTS (
         SELECT 1 FROM message_keyword AS k WHERE k.message = mm.message AND k.keyword = ?2
     )
     ORDER BY mm.received_s, mm.received_ns, mm.message";

pub(super) const MATCHING_MESSAGES_LACKING_DESCENDING: &str = "SELECT mm.message
     FROM json_each(?3) AS c CROSS JOIN message_mailbox AS mm
         ON mm.message = c.value AND mm.mailbox = ?1
     AND NOT EXISTS (
         SELECT 1 FROM message_keyword AS k WHERE k.message = mm.message AND k.keyword = ?2
     )
     ORDER BY mm.received_s DESC, mm.received_ns DESC, mm.message DESC";

// Two searches of `message_mailbox_by_message`, which holds the received time as the rest of the
// table's key, and one comparison of the two keys by SQLite.

pub(super) const MESSAGE_PRECEDES_ASCENDING: &str = "SELECT
         (before.received_s, before.received_ns, before.message)
         < (after.received_s, after.received_ns, after.message)
     FROM message_mailbox AS before, message_mailbox AS after
     WHERE before.mailbox = ?1 AND before.message = ?2
     AND after.mailbox = ?1 AND after.message = ?3";

pub(super) const MESSAGE_PRECEDES_DESCENDING: &str = "SELECT
         (before.received_s, before.received_ns, before.message)
         > (after.received_s, after.received_ns, after.message)
     FROM message_mailbox AS before, message_mailbox AS after
     WHERE before.mailbox = ?1 AND before.message = ?2
     AND after.mailbox = ?1 AND after.message = ?3";

// The index `mailbox_by_display` holds the three columns, then the row's number, which is the
// identifier, so the last key of the order is free.
pub(super) const LIST_MAILBOXES: &str = "SELECT id FROM mailbox
     WHERE account = ?1
     ORDER BY sort_order, name COLLATE zganda_root, id
     LIMIT ?2";
