// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Every statement the store runs, each with its SQL.
//!
//! The SQL comes from a `const fn`, which can return only text written into the program: it
//! cannot format text or read a value made at run time, so no statement can be built from a
//! value. Values are bound to a statement's parameters instead.

mod count;
mod view;

/// A statement the store runs. The set is closed: a statement the store needs is a new variant
/// here, and a test prepares every variant on a new database.
#[derive(Clone, Copy, PartialEq, Eq, Debug, strum::VariantArray, strum::IntoStaticStr)]
pub(crate) enum Statement {
    /// Begins the write transaction, taking the write lock at once, so that a transaction that
    /// has begun cannot fail later for want of the lock.
    BeginImmediate,
    /// Begins a read transaction, whose snapshot is taken at its first read.
    BeginRead,
    /// Commits the transaction.
    Commit,
    /// Rolls the transaction back.
    Rollback,
    /// A commit waits until the log is on the disk.
    SynchronousFull,
    /// A commit does not wait for the disk; a checkpoint still does.
    SynchronousNormal,
    /// Lets SQLite refresh the statistics its query planner reads, where they are out of date.
    Optimize,
    /// Copies the log into the database file and empties the log. It returns one row: whether
    /// it was blocked, the pages in the log, and the pages copied.
    CheckpointTruncate,
    /// Turns foreign keys off. SQLite ignores it inside a transaction.
    ForeignKeysOff,
    /// Turns foreign keys on. SQLite ignores it inside a transaction.
    ForeignKeysOn,
    /// One row for each foreign key that names no row: the table, its row, the table named and
    /// the key's number.
    ForeignKeyCheck,
    /// One row, `ok`, for a sound file; otherwise one row for each fault found.
    IntegrityCheck,
    /// The application id the file holds, 0 in a new file.
    ApplicationId,
    /// The schema number the file holds, 0 in a new file.
    UserVersion,
    /// The number of tables in the file.
    TableCount,
    /// The name of every table in the main database that is not SQLite's own.
    TableNames,
    /// The number of the last commit.
    ReadSeq,
    /// Writes the one row of `store_meta` into a new file: the commit number 0, the collation's
    /// stamp and the schema text.
    InsertMeta,
    /// The schema text the file was made from.
    SchemaText,
    /// The stamp of the collation the file's indexes were built with.
    CollationStamp,
    /// Writes the stamp of the collation the indexes were just built with.
    WriteCollationStamp,
    /// Builds again every index that uses the display order of names.
    ReindexCollation,
    /// Deletes every mailbox identifier with no server reference that nothing uses: no mailbox
    /// row, no mailbox naming it as parent, no message filed in it.
    SweepMailboxes,
    /// Deletes every thread identifier with no server reference that nothing uses: no thread
    /// row and no message in the thread.
    SweepThreads,
    /// Deletes every message identifier with no server reference and no message row. Every
    /// other table that names a message needs its row.
    SweepMessages,
    /// Deletes every identity identifier with no server reference and no identity row.
    SweepIdentities,
    /// Deletes every account identifier with no account row that no other identifier and no
    /// cursor names. Account identifiers have no server reference.
    SweepAccounts,
    /// One row when an account's identifier is assigned, none otherwise.
    AccountAssigned,
    /// Assigns a new account identifier and returns it.
    InsertAccountId,
    /// The mailbox identifier of an account and a server reference.
    FindMailboxId,
    /// Assigns a new mailbox identifier to an account and a server reference, and returns it.
    InsertMailboxId,
    /// The thread identifier of an account and a server reference.
    FindThreadId,
    /// Assigns a new thread identifier to an account and a server reference, and returns it.
    InsertThreadId,
    /// The message identifier of an account and a server reference.
    FindMessageId,
    /// Assigns a new message identifier to an account and a server reference, and returns it.
    InsertMessageId,
    /// The identity identifier of an account and a server reference.
    FindIdentityId,
    /// The server reference of a mailbox identifier, `NULL` when it has none.
    MailboxServerRef,
    /// The server reference of a thread identifier, `NULL` when it has none.
    ThreadServerRef,
    /// The server reference of a message identifier, `NULL` when it has none.
    MessageServerRef,
    /// The server reference of an identity identifier, `NULL` when it has none.
    IdentityServerRef,
    /// Assigns a new identity identifier to an account and a server reference, and returns it.
    InsertIdentityId,
    /// Writes an account's row, unless a row of its identifier exists.
    InsertAccount,
    /// Rewrites an account's row where any column differs.
    UpdateAccount,
    /// Deletes an account's row.
    DeleteAccount,
    /// An account's row.
    ReadAccount,
    /// The rows of the accounts whose identifiers a JSON array holds, each with its identifier
    /// last.
    ReadAccounts,
    /// One page of account identifiers, ascending, after a given one.
    AccountIds,
    /// Writes a mailbox's row, unless a row of its identifier exists.
    InsertMailbox,
    /// Rewrites a mailbox's row where any column differs.
    UpdateMailbox,
    /// Deletes a mailbox's row.
    DeleteMailbox,
    /// A mailbox's row.
    ReadMailbox,
    /// The rows of the mailboxes whose identifiers a JSON array holds, each with its identifier
    /// last.
    ReadMailboxes,
    /// One page of mailbox identifiers, ascending, after a given one.
    MailboxIds,
    /// The first mailbox of an account with a role, in the display order.
    MailboxOfRole,
    /// Writes a thread's row, unless a row of its identifier exists.
    InsertThread,
    /// Rewrites a thread's row where its account differs.
    UpdateThread,
    /// Deletes a thread's row.
    DeleteThread,
    /// A thread's row.
    ReadThread,
    /// The rows of the threads whose identifiers a JSON array holds, each with its identifier
    /// last.
    ReadThreads,
    /// One page of thread identifiers, ascending, after a given one.
    ThreadIds,
    /// Writes an identity's row, unless a row of its identifier exists.
    InsertIdentity,
    /// Rewrites an identity's row where any column differs.
    UpdateIdentity,
    /// Deletes an identity's row.
    DeleteIdentity,
    /// An identity's row.
    ReadIdentity,
    /// The rows of the identities whose identifiers a JSON array holds, each with its identifier
    /// last.
    ReadIdentities,
    /// One page of identity identifiers, ascending, after a given one.
    IdentityIds,
    /// The thread of a message's row.
    MessageThread,
    /// Writes a message's row, unless a row of its identifier exists.
    InsertMessage,
    /// Rewrites a message's row where any column differs.
    UpdateMessage,
    /// Deletes a message's row. Its mailbox and keyword rows are deleted first.
    DeleteMessage,
    /// A message's row.
    ReadMessage,
    /// The rows of the messages whose identifiers a JSON array holds, each with its identifier
    /// last.
    ReadMessages,
    /// One page of message identifiers, ascending, after a given one.
    MessageIds,
    /// The mailboxes a message is filed in, each with the received time repeated there.
    MessageMailboxes,
    /// Deletes every mailbox row of a message.
    DeleteMessageMailboxes,
    /// Files a message in a mailbox.
    InsertMessageMailbox,
    /// The text of each keyword of a message.
    MessageKeywords,
    /// Deletes every keyword row of a message.
    DeleteMessageKeywords,
    /// Writes a keyword's text, unless it is there already.
    InsertKeyword,
    /// Gives a message the keyword of a text, which `InsertKeyword` wrote.
    InsertMessageKeyword,
    /// Adds one to the count of the messages a mailbox holds, writing its row when it has none.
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
    /// The number of the keyword of a text, no row when no message was ever given it.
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
    /// Writes the cursor of an account, service and scope, replacing the one there.
    WriteCursor,
    /// The cursor of an account, service and scope.
    ReadCursor,
    /// Adds one to the commit number and returns the new number.
    NextSeq,
    /// The account of a mailbox identifier, none when it is not assigned.
    MailboxIdAccount,
    /// The account of a thread identifier, none when it is not assigned.
    ThreadIdAccount,
    /// The account of a message identifier, none when it is not assigned.
    MessageIdAccount,
    /// The account of an identity identifier, none when it is not assigned.
    IdentityIdAccount,
    /// Deletes an account identifier, and returns it when there was one.
    DeleteAccountId,
    /// Deletes a mailbox identifier, and returns its account when there was one.
    DeleteMailboxId,
    /// Deletes a thread identifier, and returns its account when there was one.
    DeleteThreadId,
    /// Deletes a message identifier, and returns its account when there was one.
    DeleteMessageId,
    /// Deletes an identity identifier, and returns its account when there was one.
    DeleteIdentityId,
    /// One row when an identifier or a cursor still names an account, none otherwise.
    AccountStillNamed,
    /// One row when a mailbox names a mailbox identifier as its parent, or a message is filed
    /// in it; none otherwise.
    MailboxStillNamed,
    /// One row when a message names a thread identifier, none otherwise.
    ThreadStillNamed,
    /// One row when the chain of a mailbox's parents comes back to the mailbox, none
    /// otherwise.
    MailboxParentCycle,
}

impl Statement {
    /// The statement's SQL.
    pub(crate) const fn sql(self) -> &'static str {
        match self {
            Self::BeginImmediate => "BEGIN IMMEDIATE",
            Self::BeginRead => "BEGIN DEFERRED",
            Self::Commit => "COMMIT",
            Self::Rollback => "ROLLBACK",
            Self::SynchronousFull => "PRAGMA synchronous = FULL",
            Self::SynchronousNormal => "PRAGMA synchronous = NORMAL",
            Self::Optimize => "PRAGMA optimize",
            Self::CheckpointTruncate => "PRAGMA wal_checkpoint(TRUNCATE)",
            Self::ForeignKeysOff => "PRAGMA foreign_keys = OFF",
            Self::ForeignKeysOn => "PRAGMA foreign_keys = ON",
            Self::ForeignKeyCheck => "PRAGMA foreign_key_check",
            Self::IntegrityCheck => "PRAGMA integrity_check",
            Self::ApplicationId => "PRAGMA application_id",
            Self::UserVersion => "PRAGMA user_version",
            Self::TableCount => "SELECT count(*) FROM sqlite_schema WHERE type = 'table'",
            Self::TableNames => TABLE_NAMES,
            Self::ReadSeq => "SELECT seq FROM store_meta WHERE id = 1",
            Self::InsertMeta => INSERT_META,
            Self::SchemaText => "SELECT schema_text FROM store_meta WHERE id = 1",
            Self::CollationStamp => "SELECT collation_stamp FROM store_meta WHERE id = 1",
            Self::WriteCollationStamp => "UPDATE store_meta SET collation_stamp = ?1 WHERE id = 1",
            Self::ReindexCollation => "REINDEX zganda_root",
            Self::SweepMailboxes => SWEEP_MAILBOXES,
            Self::SweepThreads => SWEEP_THREADS,
            Self::SweepMessages => SWEEP_MESSAGES,
            Self::SweepIdentities => SWEEP_IDENTITIES,
            Self::SweepAccounts => SWEEP_ACCOUNTS,
            Self::AccountAssigned => "SELECT 1 FROM id_account WHERE id = ?1",
            Self::InsertAccountId => "INSERT INTO id_account DEFAULT VALUES RETURNING id",
            Self::FindMailboxId => FIND_MAILBOX_ID,
            Self::InsertMailboxId => INSERT_MAILBOX_ID,
            Self::FindThreadId => FIND_THREAD_ID,
            Self::InsertThreadId => INSERT_THREAD_ID,
            Self::FindMessageId => FIND_MESSAGE_ID,
            Self::InsertMessageId => INSERT_MESSAGE_ID,
            Self::FindIdentityId => FIND_IDENTITY_ID,
            Self::MailboxServerRef => "SELECT server_ref FROM id_mailbox WHERE id = ?1",
            Self::ThreadServerRef => "SELECT server_ref FROM id_thread WHERE id = ?1",
            Self::MessageServerRef => "SELECT server_ref FROM id_message WHERE id = ?1",
            Self::IdentityServerRef => "SELECT server_ref FROM id_identity WHERE id = ?1",
            Self::InsertIdentityId => INSERT_IDENTITY_ID,
            Self::InsertAccount => INSERT_ACCOUNT,
            Self::UpdateAccount => UPDATE_ACCOUNT,
            Self::DeleteAccount => DELETE_ACCOUNT,
            Self::ReadAccount => READ_ACCOUNT,
            Self::ReadAccounts => READ_ACCOUNTS,
            Self::AccountIds => ACCOUNT_IDS,
            Self::InsertMailbox => INSERT_MAILBOX,
            Self::UpdateMailbox => UPDATE_MAILBOX,
            Self::DeleteMailbox => DELETE_MAILBOX,
            Self::ReadMailbox => READ_MAILBOX,
            Self::ReadMailboxes => READ_MAILBOXES,
            Self::MailboxIds => MAILBOX_IDS,
            Self::MailboxOfRole => MAILBOX_OF_ROLE,
            Self::InsertThread => INSERT_THREAD,
            Self::UpdateThread => UPDATE_THREAD,
            Self::DeleteThread => DELETE_THREAD,
            Self::ReadThread => READ_THREAD,
            Self::ReadThreads => READ_THREADS,
            Self::ThreadIds => THREAD_IDS,
            Self::InsertIdentity => INSERT_IDENTITY,
            Self::UpdateIdentity => UPDATE_IDENTITY,
            Self::DeleteIdentity => DELETE_IDENTITY,
            Self::ReadIdentity => READ_IDENTITY,
            Self::ReadIdentities => READ_IDENTITIES,
            Self::IdentityIds => IDENTITY_IDS,
            Self::MessageThread => MESSAGE_THREAD,
            Self::InsertMessage => INSERT_MESSAGE,
            Self::UpdateMessage => UPDATE_MESSAGE,
            Self::DeleteMessage => DELETE_MESSAGE,
            Self::ReadMessage => READ_MESSAGE,
            Self::ReadMessages => READ_MESSAGES,
            Self::MessageIds => MESSAGE_IDS,
            Self::MessageMailboxes => MESSAGE_MAILBOXES,
            Self::DeleteMessageMailboxes => DELETE_MESSAGE_MAILBOXES,
            Self::InsertMessageMailbox => INSERT_MESSAGE_MAILBOX,
            Self::MessageKeywords => MESSAGE_KEYWORDS,
            Self::DeleteMessageKeywords => DELETE_MESSAGE_KEYWORDS,
            Self::InsertKeyword => INSERT_KEYWORD,
            Self::InsertMessageKeyword => INSERT_MESSAGE_KEYWORD,
            Self::RaiseMailboxCount => count::RAISE_MAILBOX_COUNT,
            Self::LowerMailboxCount => count::LOWER_MAILBOX_COUNT,
            Self::DeleteMailboxCount => count::DELETE_MAILBOX_COUNT,
            Self::RaiseKeywordCount => count::RAISE_KEYWORD_COUNT,
            Self::LowerKeywordCount => count::LOWER_KEYWORD_COUNT,
            Self::DeleteKeywordCount => count::DELETE_KEYWORD_COUNT,
            Self::ReadMailboxCount => count::READ_MAILBOX_COUNT,
            Self::ReadKeywordCount => count::READ_KEYWORD_COUNT,
            #[cfg(any(test, feature = "testing"))]
            Self::CountsCheck => count::COUNTS_CHECK,
            Self::KeywordId => "SELECT id FROM keyword WHERE name = ?1",
            Self::ListMessagesAscending => view::LIST_MESSAGES_ASCENDING,
            Self::ListMessagesDescending => view::LIST_MESSAGES_DESCENDING,
            Self::ListMessagesHavingAscending => view::LIST_MESSAGES_HAVING_ASCENDING,
            Self::ListMessagesHavingDescending => view::LIST_MESSAGES_HAVING_DESCENDING,
            Self::ListMessagesLackingAscending => view::LIST_MESSAGES_LACKING_ASCENDING,
            Self::ListMessagesLackingDescending => view::LIST_MESSAGES_LACKING_DESCENDING,
            Self::MatchingMessagesAscending => view::MATCHING_MESSAGES_ASCENDING,
            Self::MatchingMessagesDescending => view::MATCHING_MESSAGES_DESCENDING,
            Self::MatchingMessagesHavingAscending => view::MATCHING_MESSAGES_HAVING_ASCENDING,
            Self::MatchingMessagesHavingDescending => view::MATCHING_MESSAGES_HAVING_DESCENDING,
            Self::MatchingMessagesLackingAscending => view::MATCHING_MESSAGES_LACKING_ASCENDING,
            Self::MatchingMessagesLackingDescending => view::MATCHING_MESSAGES_LACKING_DESCENDING,
            Self::MessagePrecedesAscending => view::MESSAGE_PRECEDES_ASCENDING,
            Self::MessagePrecedesDescending => view::MESSAGE_PRECEDES_DESCENDING,
            Self::ListMailboxes => view::LIST_MAILBOXES,
            Self::WriteCursor => WRITE_CURSOR,
            Self::ReadCursor => READ_CURSOR,
            Self::NextSeq => "UPDATE store_meta SET seq = seq + 1 RETURNING seq",
            Self::MailboxIdAccount => "SELECT account FROM id_mailbox WHERE id = ?1",
            Self::ThreadIdAccount => "SELECT account FROM id_thread WHERE id = ?1",
            Self::MessageIdAccount => "SELECT account FROM id_message WHERE id = ?1",
            Self::IdentityIdAccount => "SELECT account FROM id_identity WHERE id = ?1",
            Self::DeleteAccountId => "DELETE FROM id_account WHERE id = ?1 RETURNING id",
            Self::DeleteMailboxId => "DELETE FROM id_mailbox WHERE id = ?1 RETURNING account",
            Self::DeleteThreadId => "DELETE FROM id_thread WHERE id = ?1 RETURNING account",
            Self::DeleteMessageId => "DELETE FROM id_message WHERE id = ?1 RETURNING account",
            Self::DeleteIdentityId => "DELETE FROM id_identity WHERE id = ?1 RETURNING account",
            Self::AccountStillNamed => ACCOUNT_STILL_NAMED,
            Self::MailboxStillNamed => MAILBOX_STILL_NAMED,
            Self::ThreadStillNamed => THREAD_STILL_NAMED,
            Self::MailboxParentCycle => MAILBOX_PARENT_CYCLE,
        }
    }
}

// The SQL of the statements that open the database.

const TABLE_NAMES: &str = "SELECT name FROM pragma_table_list
     WHERE schema = 'main' AND type = 'table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'";

const INSERT_META: &str = "INSERT INTO store_meta (id, seq, collation_stamp, schema_text)
     VALUES (1, 0, ?1, ?2)";

const SWEEP_MAILBOXES: &str = "DELETE FROM id_mailbox WHERE server_ref IS NULL
     AND NOT EXISTS (SELECT 1 FROM mailbox WHERE mailbox.id = id_mailbox.id)
     AND NOT EXISTS (
         SELECT 1 FROM mailbox
         WHERE mailbox.account = id_mailbox.account AND mailbox.parent = id_mailbox.id
     )
     AND NOT EXISTS (
         SELECT 1 FROM message_mailbox WHERE message_mailbox.mailbox = id_mailbox.id
     )";

const SWEEP_THREADS: &str = "DELETE FROM id_thread WHERE server_ref IS NULL
     AND NOT EXISTS (SELECT 1 FROM thread WHERE thread.id = id_thread.id)
     AND NOT EXISTS (
         SELECT 1 FROM message
         WHERE message.account = id_thread.account AND message.thread = id_thread.id
     )";

const SWEEP_MESSAGES: &str = "DELETE FROM id_message WHERE server_ref IS NULL
     AND NOT EXISTS (SELECT 1 FROM message WHERE message.id = id_message.id)";

const SWEEP_IDENTITIES: &str = "DELETE FROM id_identity WHERE server_ref IS NULL
     AND NOT EXISTS (SELECT 1 FROM identity WHERE identity.id = id_identity.id)";

const SWEEP_ACCOUNTS: &str = "DELETE FROM id_account
     WHERE NOT EXISTS (SELECT 1 FROM account WHERE account.id = id_account.id)
     AND NOT EXISTS (SELECT 1 FROM id_mailbox WHERE id_mailbox.account = id_account.id)
     AND NOT EXISTS (SELECT 1 FROM id_thread WHERE id_thread.account = id_account.id)
     AND NOT EXISTS (SELECT 1 FROM id_message WHERE id_message.account = id_account.id)
     AND NOT EXISTS (SELECT 1 FROM id_identity WHERE id_identity.account = id_account.id)
     AND NOT EXISTS (SELECT 1 FROM cursor WHERE cursor.account = id_account.id)";

// The SQL of the statements that assign identifiers. Each finds a reference through the
// `UNIQUE (account, server_ref)` index of its table.

const FIND_MAILBOX_ID: &str = "SELECT id FROM id_mailbox WHERE account = ?1 AND server_ref = ?2";

const INSERT_MAILBOX_ID: &str =
    "INSERT INTO id_mailbox (account, server_ref) VALUES (?1, ?2) RETURNING id";

const FIND_THREAD_ID: &str = "SELECT id FROM id_thread WHERE account = ?1 AND server_ref = ?2";

const INSERT_THREAD_ID: &str =
    "INSERT INTO id_thread (account, server_ref) VALUES (?1, ?2) RETURNING id";

const FIND_MESSAGE_ID: &str = "SELECT id FROM id_message WHERE account = ?1 AND server_ref = ?2";

const INSERT_MESSAGE_ID: &str =
    "INSERT INTO id_message (account, server_ref) VALUES (?1, ?2) RETURNING id";

const FIND_IDENTITY_ID: &str = "SELECT id FROM id_identity WHERE account = ?1 AND server_ref = ?2";

const INSERT_IDENTITY_ID: &str =
    "INSERT INTO id_identity (account, server_ref) VALUES (?1, ?2) RETURNING id";

// The SQL of the statements that write and read an entity's rows.

const INSERT_ACCOUNT: &str = "INSERT INTO account (id, name, services) VALUES (?1, ?2, ?3)
     ON CONFLICT (id) DO NOTHING";

const UPDATE_ACCOUNT: &str = "UPDATE account SET name = ?2, services = ?3
     WHERE id = ?1 AND (name IS NOT ?2 OR services IS NOT ?3)";

const DELETE_ACCOUNT: &str = "DELETE FROM account WHERE id = ?1";

const READ_ACCOUNT: &str = "SELECT name, services FROM account WHERE id = ?1";

const READ_ACCOUNTS: &str = "SELECT name, services, id FROM account
     WHERE id IN (SELECT value FROM json_each(?1))";

const ACCOUNT_IDS: &str = "SELECT id FROM account WHERE id > ?1 ORDER BY id LIMIT ?2";

const INSERT_MAILBOX: &str = "INSERT INTO mailbox
     (id, account, parent, name, role, sort_order, rights, subscription)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
     ON CONFLICT (id) DO NOTHING";

const UPDATE_MAILBOX: &str = "UPDATE mailbox SET account = ?2, parent = ?3, name = ?4, role = ?5,
     sort_order = ?6, rights = ?7, subscription = ?8
     WHERE id = ?1 AND (
         account IS NOT ?2 OR parent IS NOT ?3 OR name IS NOT ?4 OR role IS NOT ?5
         OR sort_order IS NOT ?6 OR rights IS NOT ?7 OR subscription IS NOT ?8
     )";

const DELETE_MAILBOX: &str = "DELETE FROM mailbox WHERE id = ?1";

const READ_MAILBOX: &str = "SELECT account, parent, name, role, sort_order, rights, subscription
     FROM mailbox WHERE id = ?1";

const READ_MAILBOXES: &str =
    "SELECT account, parent, name, role, sort_order, rights, subscription, id
     FROM mailbox WHERE id IN (SELECT value FROM json_each(?1))";

const MAILBOX_IDS: &str = "SELECT id FROM mailbox WHERE id > ?1 ORDER BY id LIMIT ?2";

// `mailbox_by_display` gives the account's rows in this order, so the first with the role ends
// the search.
const MAILBOX_OF_ROLE: &str = "SELECT id FROM mailbox WHERE account = ?1 AND role = ?2
     ORDER BY sort_order, name COLLATE zganda_root, id LIMIT 1";

const INSERT_THREAD: &str =
    "INSERT INTO thread (id, account) VALUES (?1, ?2) ON CONFLICT (id) DO NOTHING";

const UPDATE_THREAD: &str = "UPDATE thread SET account = ?2 WHERE id = ?1 AND account IS NOT ?2";

const DELETE_THREAD: &str = "DELETE FROM thread WHERE id = ?1";

const READ_THREAD: &str = "SELECT account FROM thread WHERE id = ?1";

const READ_THREADS: &str =
    "SELECT account, id FROM thread WHERE id IN (SELECT value FROM json_each(?1))";

const THREAD_IDS: &str = "SELECT id FROM thread WHERE id > ?1 ORDER BY id LIMIT ?2";

const INSERT_IDENTITY: &str =
    "INSERT INTO identity (id, account, name, address, reply_to, bcc, removal)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
     ON CONFLICT (id) DO NOTHING";

const UPDATE_IDENTITY: &str =
    "UPDATE identity SET account = ?2, name = ?3, address = ?4, reply_to = ?5,
     bcc = ?6, removal = ?7
     WHERE id = ?1 AND (
         account IS NOT ?2 OR name IS NOT ?3 OR address IS NOT ?4
         OR reply_to IS NOT ?5 OR bcc IS NOT ?6 OR removal IS NOT ?7
     )";

const DELETE_IDENTITY: &str = "DELETE FROM identity WHERE id = ?1";

const READ_IDENTITY: &str =
    "SELECT account, name, address, reply_to, bcc, removal FROM identity WHERE id = ?1";

const READ_IDENTITIES: &str = "SELECT account, name, address, reply_to, bcc, removal, id
     FROM identity WHERE id IN (SELECT value FROM json_each(?1))";

const IDENTITY_IDS: &str = "SELECT id FROM identity WHERE id > ?1 ORDER BY id LIMIT ?2";

const MESSAGE_THREAD: &str = "SELECT thread FROM message WHERE id = ?1";

const INSERT_MESSAGE: &str = "INSERT INTO message (
         id, account, thread, size, received_s, received_ns, attachments, preview,
         from_header, sender_header, reply_to_header, to_header, cc_header,
         bcc_header, subject_form, subject, sent_form, sent_s, sent_ns,
         message_id_form, message_id, in_reply_to_header, references_header
     ) VALUES (
         ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
         ?17, ?18, ?19, ?20, ?21, ?22, ?23
     )
     ON CONFLICT (id) DO NOTHING";

const UPDATE_MESSAGE: &str = "UPDATE message SET
         account = ?2, thread = ?3, size = ?4, received_s = ?5, received_ns = ?6,
         attachments = ?7, preview = ?8, from_header = ?9, sender_header = ?10,
         reply_to_header = ?11, to_header = ?12, cc_header = ?13, bcc_header = ?14,
         subject_form = ?15, subject = ?16, sent_form = ?17, sent_s = ?18,
         sent_ns = ?19, message_id_form = ?20, message_id = ?21,
         in_reply_to_header = ?22, references_header = ?23
     WHERE id = ?1 AND (
         account IS NOT ?2 OR thread IS NOT ?3 OR size IS NOT ?4
         OR received_s IS NOT ?5 OR received_ns IS NOT ?6 OR attachments IS NOT ?7
         OR preview IS NOT ?8 OR from_header IS NOT ?9 OR sender_header IS NOT ?10
         OR reply_to_header IS NOT ?11 OR to_header IS NOT ?12
         OR cc_header IS NOT ?13 OR bcc_header IS NOT ?14
         OR subject_form IS NOT ?15 OR subject IS NOT ?16 OR sent_form IS NOT ?17
         OR sent_s IS NOT ?18 OR sent_ns IS NOT ?19 OR message_id_form IS NOT ?20
         OR message_id IS NOT ?21 OR in_reply_to_header IS NOT ?22
         OR references_header IS NOT ?23
     )";

const DELETE_MESSAGE: &str = "DELETE FROM message WHERE id = ?1";

const READ_MESSAGE: &str =
    "SELECT account, thread, size, received_s, received_ns, attachments, preview,
     from_header, sender_header, reply_to_header, to_header, cc_header, bcc_header,
     subject_form, subject, sent_form, sent_s, sent_ns, message_id_form, message_id,
     in_reply_to_header, references_header
     FROM message WHERE id = ?1";

const READ_MESSAGES: &str =
    "SELECT account, thread, size, received_s, received_ns, attachments, preview,
     from_header, sender_header, reply_to_header, to_header, cc_header, bcc_header,
     subject_form, subject, sent_form, sent_s, sent_ns, message_id_form, message_id,
     in_reply_to_header, references_header, id
     FROM message WHERE id IN (SELECT value FROM json_each(?1))";

const MESSAGE_IDS: &str = "SELECT id FROM message WHERE id > ?1 ORDER BY id LIMIT ?2";

const MESSAGE_MAILBOXES: &str =
    "SELECT mailbox, received_s, received_ns FROM message_mailbox WHERE message = ?1";

const DELETE_MESSAGE_MAILBOXES: &str = "DELETE FROM message_mailbox WHERE message = ?1";

const INSERT_MESSAGE_MAILBOX: &str =
    "INSERT INTO message_mailbox (mailbox, received_s, received_ns, message, account)
     VALUES (?1, ?2, ?3, ?4, ?5)";

const MESSAGE_KEYWORDS: &str = "SELECT keyword.name FROM message_keyword
     JOIN keyword ON keyword.id = message_keyword.keyword
     WHERE message_keyword.message = ?1";

const DELETE_MESSAGE_KEYWORDS: &str = "DELETE FROM message_keyword WHERE message = ?1";

const INSERT_KEYWORD: &str = "INSERT INTO keyword (name) VALUES (?1) ON CONFLICT (name) DO NOTHING";

const INSERT_MESSAGE_KEYWORD: &str = "INSERT INTO message_keyword (message, keyword)
     SELECT ?1, id FROM keyword WHERE name = ?2";

const WRITE_CURSOR: &str =
    "INSERT INTO cursor (account, service, scope, value) VALUES (?1, ?2, ?3, ?4)
     ON CONFLICT (account, service, scope) DO UPDATE SET value = excluded.value";

const READ_CURSOR: &str =
    "SELECT value FROM cursor WHERE account = ?1 AND service = ?2 AND scope = ?3";

// The SQL of the checks a batch passes before it commits. Each finds its rows through an index:
// an identifier table's `UNIQUE (account, id)`, the cursor's key, `mailbox_by_parent`,
// `message_mailbox`'s key, `message_by_thread`, and the mailbox's own key at each step of the
// chain of parents.

const ACCOUNT_STILL_NAMED: &str = "SELECT 1 FROM id_mailbox WHERE account = ?1
     UNION ALL SELECT 1 FROM id_thread WHERE account = ?1
     UNION ALL SELECT 1 FROM id_message WHERE account = ?1
     UNION ALL SELECT 1 FROM id_identity WHERE account = ?1
     UNION ALL SELECT 1 FROM cursor WHERE account = ?1
     LIMIT 1";

const MAILBOX_STILL_NAMED: &str = "SELECT 1 FROM mailbox WHERE account = ?1 AND parent = ?2
     UNION ALL SELECT 1 FROM message_mailbox WHERE mailbox = ?2
     LIMIT 1";

const THREAD_STILL_NAMED: &str = "SELECT 1 FROM message WHERE account = ?1 AND thread = ?2 LIMIT 1";

// `UNION`, not `UNION ALL`: a mailbox already in the chain is not added again, so the walk ends
// even where a cycle that does not pass through the first mailbox was already stored.
const MAILBOX_PARENT_CYCLE: &str = "WITH RECURSIVE chain (id) AS (
         SELECT parent FROM mailbox WHERE id = ?1 AND parent IS NOT NULL
         UNION
         SELECT mailbox.parent FROM mailbox JOIN chain ON mailbox.id = chain.id
         WHERE mailbox.parent IS NOT NULL
     )
     SELECT 1 FROM chain WHERE id = ?1 LIMIT 1";
