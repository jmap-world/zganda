-- SPDX-License-Identifier: MPL-2.0
-- SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- The store's tables. Every table is STRICT, so a value of the wrong type is refused when it is
-- written. No foreign key cascades and no trigger runs: each statement the store sends does all
-- that it does.
--
-- Stored forms:
-- - A time is two integers, <name>_s, the whole seconds since the Unix epoch, and <name>_ns, the
--   rest in nanoseconds with the same sign, so ordering by the pair is ordering by the time.
-- - A closed set is a small integer from 1; a set of its members is one bit per member. Which
--   number or bit stands for which member is the store's code, and the checks here hold the
--   range.
-- - A message size or a server order, which may be any unsigned 64-bit number, is the signed
--   integer with the same order: the number minus 2^63.
-- - A header field read into one value has a form, 1 absent, 2 unreadable, 3 present, and a
--   value that is NULL unless present. A list of addresses or of message identifiers is one JSON
--   text that holds the whole field.

-- One row: the commit number, the stamp of the collation the indexes were built with, and the
-- schema text the file was created from.
CREATE TABLE store_meta (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    seq INTEGER NOT NULL CHECK (seq >= 0),
    collation_stamp TEXT NOT NULL,
    schema_text TEXT NOT NULL
) STRICT;

-- The identifier tables, one per kind. The store assigns every identifier here, and
-- AUTOINCREMENT never gives a number twice, even after the highest row is deleted. An entity
-- whose identifier row is deleted is gone, and a server reference seen again after that is a
-- new entity.
CREATE TABLE id_account (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK (id > 0)
) STRICT;

-- An identifier is of one account, and so is everything an entity names: every foreign key to
-- an identifier table names the account and the identifier together. The account is checked at
-- commit, as accounts and what they hold may arrive in one batch in any order.
CREATE TABLE id_mailbox (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK (id > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    server_ref BLOB CHECK (length(server_ref) BETWEEN 1 AND 1024),
    UNIQUE (account, id),
    UNIQUE (account, server_ref),
    FOREIGN KEY (account) REFERENCES id_account (id) DEFERRABLE INITIALLY DEFERRED
) STRICT;

CREATE TABLE id_thread (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK (id > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    server_ref BLOB CHECK (length(server_ref) BETWEEN 1 AND 1024),
    UNIQUE (account, id),
    UNIQUE (account, server_ref),
    FOREIGN KEY (account) REFERENCES id_account (id) DEFERRABLE INITIALLY DEFERRED
) STRICT;

CREATE TABLE id_message (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK (id > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    server_ref BLOB CHECK (length(server_ref) BETWEEN 1 AND 1024),
    UNIQUE (account, id),
    UNIQUE (account, server_ref),
    FOREIGN KEY (account) REFERENCES id_account (id) DEFERRABLE INITIALLY DEFERRED
) STRICT;

CREATE TABLE id_identity (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK (id > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    server_ref BLOB CHECK (length(server_ref) BETWEEN 1 AND 1024),
    UNIQUE (account, id),
    UNIQUE (account, server_ref),
    FOREIGN KEY (account) REFERENCES id_account (id) DEFERRABLE INITIALLY DEFERRED
) STRICT;

-- An entity's row refers to its own identifier row at once, so writing an entity whose
-- identifier was never assigned, or was destroyed, fails at that statement. What an entity names
-- is checked at commit: the identifier must exist, but the row it stands for may come later or
-- never.

-- services: one bit for each of the two services; an account binds at least one.
CREATE TABLE account (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    name TEXT NOT NULL,
    services INTEGER NOT NULL CHECK (services BETWEEN 1 AND 3),
    FOREIGN KEY (id) REFERENCES id_account (id)
) STRICT;

CREATE TABLE thread (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    FOREIGN KEY (account, id) REFERENCES id_thread (account, id)
) STRICT;

-- role: the role's text as the domain keeps it. rights: one bit for each of the nine rights.
CREATE TABLE mailbox (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    parent INTEGER CHECK (parent > 0 AND parent <> id),
    name TEXT NOT NULL,
    role TEXT,
    sort_order INTEGER NOT NULL,
    rights INTEGER NOT NULL CHECK (rights BETWEEN 0 AND 511),
    subscription INTEGER NOT NULL CHECK (subscription BETWEEN 1 AND 2),
    FOREIGN KEY (account, id) REFERENCES id_mailbox (account, id),
    FOREIGN KEY (account, parent) REFERENCES id_mailbox (account, id)
    DEFERRABLE INITIALLY DEFERRED
) STRICT;

-- Serves the check at commit when a mailbox identifier is deleted, and finding a mailbox's
-- children.
CREATE INDEX mailbox_by_parent ON mailbox (account, parent);

-- The order a mailbox list is shown in. No key and no unique index uses the collation, so a
-- collation whose order changed never makes a write fail.
CREATE INDEX mailbox_by_display ON mailbox (account, sort_order, name COLLATE zganda_root);

-- The *_header columns hold a whole header field as JSON.
CREATE TABLE message (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    thread INTEGER NOT NULL CHECK (thread > 0),
    size INTEGER NOT NULL,
    received_s INTEGER NOT NULL,
    received_ns INTEGER NOT NULL CHECK (
        received_ns BETWEEN -999999999 AND 999999999
        AND (received_s >= 0 AND received_ns >= 0 OR received_s <= 0 AND received_ns <= 0)
    ),
    attachments INTEGER NOT NULL CHECK (attachments BETWEEN 1 AND 2),
    preview TEXT NOT NULL,
    from_header TEXT NOT NULL,
    sender_header TEXT NOT NULL,
    reply_to_header TEXT NOT NULL,
    to_header TEXT NOT NULL,
    cc_header TEXT NOT NULL,
    bcc_header TEXT NOT NULL,
    subject_form INTEGER NOT NULL CHECK (subject_form BETWEEN 1 AND 3),
    subject TEXT CHECK ((subject IS NOT NULL) = (subject_form = 3)),
    sent_form INTEGER NOT NULL CHECK (sent_form BETWEEN 1 AND 3),
    sent_s INTEGER CHECK ((sent_s IS NOT NULL) = (sent_form = 3)),
    sent_ns INTEGER CHECK (
        (sent_ns IS NOT NULL) = (sent_form = 3)
        AND sent_ns BETWEEN -999999999 AND 999999999
        AND (sent_s >= 0 AND sent_ns >= 0 OR sent_s <= 0 AND sent_ns <= 0)
    ),
    message_id_form INTEGER NOT NULL CHECK (message_id_form BETWEEN 1 AND 3),
    message_id TEXT CHECK ((message_id IS NOT NULL) = (message_id_form = 3)),
    in_reply_to_header TEXT NOT NULL,
    references_header TEXT NOT NULL,
    FOREIGN KEY (account, id) REFERENCES id_message (account, id),
    FOREIGN KEY (account, thread) REFERENCES id_thread (account, id)
    DEFERRABLE INITIALLY DEFERRED
) STRICT;

-- Serves the check at commit when a thread identifier is deleted, and finding a thread's
-- messages.
CREATE INDEX message_by_thread ON message (account, thread);

-- The mailboxes a message is in. The received time is repeated from the message row, so that a
-- mailbox's messages in received order are a scan of this table's key that reads no message row.
-- The message's account is named with the message as well as with the mailbox, so that a
-- message is never filed in another account's mailbox.
CREATE TABLE message_mailbox (
    mailbox INTEGER NOT NULL CHECK (mailbox > 0),
    received_s INTEGER NOT NULL,
    received_ns INTEGER NOT NULL CHECK (
        received_ns BETWEEN -999999999 AND 999999999
        AND (received_s >= 0 AND received_ns >= 0 OR received_s <= 0 AND received_ns <= 0)
    ),
    message INTEGER NOT NULL CHECK (message > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    PRIMARY KEY (mailbox, received_s, received_ns, message),
    FOREIGN KEY (message) REFERENCES message (id),
    FOREIGN KEY (account, message) REFERENCES id_message (account, id),
    FOREIGN KEY (account, mailbox) REFERENCES id_mailbox (account, id)
    DEFERRABLE INITIALLY DEFERRED
) STRICT, WITHOUT ROWID;

-- Finds a message's mailboxes, and serves the check when a message row is deleted.
CREATE INDEX message_mailbox_by_message ON message_mailbox (message, mailbox);

-- Each keyword's text once, as the domain keeps it. Distinct keywords are few, so a row is
-- never deleted.
CREATE TABLE keyword (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    name TEXT NOT NULL UNIQUE
) STRICT;

CREATE TABLE message_keyword (
    message INTEGER NOT NULL CHECK (message > 0),
    keyword INTEGER NOT NULL CHECK (keyword > 0),
    PRIMARY KEY (message, keyword),
    FOREIGN KEY (message) REFERENCES message (id),
    FOREIGN KEY (keyword) REFERENCES keyword (id)
) STRICT, WITHOUT ROWID;

-- How many messages each mailbox holds (keyword 0) and how many of them carry each keyword. A
-- pair with no row counts nothing, so a row that would reach zero is deleted. There is no foreign
-- key: 0 names no keyword, and a mailbox's rows are gone before the mailbox can be destroyed, as
-- the last message filed in it leaves.
CREATE TABLE mailbox_count (
    mailbox INTEGER NOT NULL CHECK (mailbox > 0),
    keyword INTEGER NOT NULL CHECK (keyword >= 0),
    messages INTEGER NOT NULL CHECK (messages > 0),
    PRIMARY KEY (mailbox, keyword)
) STRICT, WITHOUT ROWID;

-- reply_to and bcc hold a list of correspondents as JSON.
CREATE TABLE identity (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    account INTEGER NOT NULL CHECK (account > 0),
    name TEXT,
    address TEXT NOT NULL,
    reply_to TEXT NOT NULL,
    bcc TEXT NOT NULL,
    removal INTEGER NOT NULL CHECK (removal BETWEEN 1 AND 2),
    FOREIGN KEY (account, id) REFERENCES id_identity (account, id)
) STRICT;

-- The state a server last reported, for each account, service and scope.
CREATE TABLE cursor (
    account INTEGER NOT NULL CHECK (account > 0),
    service INTEGER NOT NULL CHECK (service BETWEEN 1 AND 2),
    scope BLOB NOT NULL CHECK (length(scope) BETWEEN 1 AND 1024),
    value BLOB NOT NULL CHECK (length(value) BETWEEN 1 AND 4096),
    PRIMARY KEY (account, service, scope),
    FOREIGN KEY (account) REFERENCES id_account (id) DEFERRABLE INITIALLY DEFERRED
) STRICT, WITHOUT ROWID;
