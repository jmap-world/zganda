// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Every statement the store runs, each with its SQL.
//!
//! The SQL comes from a `const fn`, which can return only text written into the program: it
//! cannot format text or read a value made at run time, so no statement can be built from a
//! value. Values are bound to a statement's parameters instead.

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
    /// Writes an account's row, unless a row of its identifier exists.
    InsertAccount,
    /// Rewrites an account's row where any column differs.
    UpdateAccount,
    /// Deletes an account's row.
    DeleteAccount,
    /// An account's row.
    ReadAccount,
    /// Writes a mailbox's row, unless a row of its identifier exists.
    InsertMailbox,
    /// Rewrites a mailbox's row where any column differs.
    UpdateMailbox,
    /// Deletes a mailbox's row.
    DeleteMailbox,
    /// A mailbox's row.
    ReadMailbox,
    /// Writes a thread's row, unless a row of its identifier exists.
    InsertThread,
    /// Rewrites a thread's row where its account differs.
    UpdateThread,
    /// Deletes a thread's row.
    DeleteThread,
    /// A thread's row.
    ReadThread,
    /// Writes an identity's row, unless a row of its identifier exists.
    InsertIdentity,
    /// Rewrites an identity's row where any column differs.
    UpdateIdentity,
    /// Deletes an identity's row.
    DeleteIdentity,
    /// An identity's row.
    ReadIdentity,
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
    /// Writes the cursor of an account, service and scope, replacing the one there.
    WriteCursor,
    /// The cursor of an account, service and scope.
    ReadCursor,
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
            Self::TableNames => {
                "SELECT name FROM pragma_table_list
                 WHERE schema = 'main' AND type = 'table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'"
            }
            Self::InsertMeta => {
                "INSERT INTO store_meta (id, seq, collation_stamp, schema_text) VALUES (1, 0, ?1, ?2)"
            }
            Self::SchemaText => "SELECT schema_text FROM store_meta WHERE id = 1",
            Self::CollationStamp => "SELECT collation_stamp FROM store_meta WHERE id = 1",
            Self::WriteCollationStamp => "UPDATE store_meta SET collation_stamp = ?1 WHERE id = 1",
            Self::ReindexCollation => "REINDEX zganda_root",
            Self::SweepMailboxes => {
                "DELETE FROM id_mailbox WHERE server_ref IS NULL
                 AND NOT EXISTS (SELECT 1 FROM mailbox WHERE mailbox.id = id_mailbox.id)
                 AND NOT EXISTS (
                     SELECT 1 FROM mailbox
                     WHERE mailbox.account = id_mailbox.account AND mailbox.parent = id_mailbox.id
                 )
                 AND NOT EXISTS (
                     SELECT 1 FROM message_mailbox WHERE message_mailbox.mailbox = id_mailbox.id
                 )"
            }
            Self::SweepThreads => {
                "DELETE FROM id_thread WHERE server_ref IS NULL
                 AND NOT EXISTS (SELECT 1 FROM thread WHERE thread.id = id_thread.id)
                 AND NOT EXISTS (
                     SELECT 1 FROM message
                     WHERE message.account = id_thread.account AND message.thread = id_thread.id
                 )"
            }
            Self::SweepMessages => {
                "DELETE FROM id_message WHERE server_ref IS NULL
                 AND NOT EXISTS (SELECT 1 FROM message WHERE message.id = id_message.id)"
            }
            Self::SweepIdentities => {
                "DELETE FROM id_identity WHERE server_ref IS NULL
                 AND NOT EXISTS (SELECT 1 FROM identity WHERE identity.id = id_identity.id)"
            }
            Self::SweepAccounts => {
                "DELETE FROM id_account
                 WHERE NOT EXISTS (SELECT 1 FROM account WHERE account.id = id_account.id)
                 AND NOT EXISTS (SELECT 1 FROM id_mailbox WHERE id_mailbox.account = id_account.id)
                 AND NOT EXISTS (SELECT 1 FROM id_thread WHERE id_thread.account = id_account.id)
                 AND NOT EXISTS (SELECT 1 FROM id_message WHERE id_message.account = id_account.id)
                 AND NOT EXISTS (
                     SELECT 1 FROM id_identity WHERE id_identity.account = id_account.id
                 )
                 AND NOT EXISTS (SELECT 1 FROM cursor WHERE cursor.account = id_account.id)"
            }
            Self::InsertAccount => INSERT_ACCOUNT,
            Self::UpdateAccount => UPDATE_ACCOUNT,
            Self::DeleteAccount => DELETE_ACCOUNT,
            Self::ReadAccount => READ_ACCOUNT,
            Self::InsertMailbox => INSERT_MAILBOX,
            Self::UpdateMailbox => UPDATE_MAILBOX,
            Self::DeleteMailbox => DELETE_MAILBOX,
            Self::ReadMailbox => READ_MAILBOX,
            Self::InsertThread => INSERT_THREAD,
            Self::UpdateThread => UPDATE_THREAD,
            Self::DeleteThread => DELETE_THREAD,
            Self::ReadThread => READ_THREAD,
            Self::InsertIdentity => INSERT_IDENTITY,
            Self::UpdateIdentity => UPDATE_IDENTITY,
            Self::DeleteIdentity => DELETE_IDENTITY,
            Self::ReadIdentity => READ_IDENTITY,
            Self::MessageThread => MESSAGE_THREAD,
            Self::InsertMessage => INSERT_MESSAGE,
            Self::UpdateMessage => UPDATE_MESSAGE,
            Self::DeleteMessage => DELETE_MESSAGE,
            Self::ReadMessage => READ_MESSAGE,
            Self::MessageMailboxes => MESSAGE_MAILBOXES,
            Self::DeleteMessageMailboxes => DELETE_MESSAGE_MAILBOXES,
            Self::InsertMessageMailbox => INSERT_MESSAGE_MAILBOX,
            Self::MessageKeywords => MESSAGE_KEYWORDS,
            Self::DeleteMessageKeywords => DELETE_MESSAGE_KEYWORDS,
            Self::InsertKeyword => INSERT_KEYWORD,
            Self::InsertMessageKeyword => INSERT_MESSAGE_KEYWORD,
            Self::WriteCursor => WRITE_CURSOR,
            Self::ReadCursor => READ_CURSOR,
        }
    }
}

// The SQL of the statements that write and read an entity's rows.

const INSERT_ACCOUNT: &str = "INSERT INTO account (id, name, services) VALUES (?1, ?2, ?3)
     ON CONFLICT (id) DO NOTHING";

const UPDATE_ACCOUNT: &str = "UPDATE account SET name = ?2, services = ?3
     WHERE id = ?1 AND (name IS NOT ?2 OR services IS NOT ?3)";

const DELETE_ACCOUNT: &str = "DELETE FROM account WHERE id = ?1";

const READ_ACCOUNT: &str = "SELECT name, services FROM account WHERE id = ?1";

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

const INSERT_THREAD: &str =
    "INSERT INTO thread (id, account) VALUES (?1, ?2) ON CONFLICT (id) DO NOTHING";

const UPDATE_THREAD: &str = "UPDATE thread SET account = ?2 WHERE id = ?1 AND account IS NOT ?2";

const DELETE_THREAD: &str = "DELETE FROM thread WHERE id = ?1";

const READ_THREAD: &str = "SELECT account FROM thread WHERE id = ?1";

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
