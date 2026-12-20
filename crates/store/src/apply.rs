// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Committing a batch: its operations in order, the checks, its cursors, and the change set, in
//! one transaction that changes nothing when any part of it fails.

mod check;
mod record;

use zganda_domain::entity::{Account, Mailbox, Thread};
use zganda_domain::id::Id;

use self::check::{Destroyed, parent_cycles, still_named};
use self::record::Record;
use crate::batch::{Batch, Operation};
use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::{DatabaseClass, Refusal, StoreError};
use crate::row::code::id_column;
use crate::row::{account, cursor, identity, mailbox, message, thread};
use crate::seq::Seq;
use crate::writer::Committed;

/// SQLite's extended result code for a foreign key that names no row. A deferred key is
/// checked by `COMMIT`, which fails with it.
const SQLITE_CONSTRAINT_FOREIGNKEY: i32 = 787;

/// Commits `batch` as one transaction and returns its number and what it changed.
///
/// The transaction is flushed to the disk before it returns when the batch is forced, and not
/// otherwise; a test build can force every commit. The level is set before every transaction,
/// since other writes on the connection set their own.
///
/// # Errors
///
/// `BatchRefused` when an operation breaks a rule of the store, with the operation's position
/// where one operation is the cause; `Database` when SQLite fails. Either way the batch is
/// rolled back, and the commit number is as it was.
pub(crate) fn commit(db: &Db, batch: &Batch) -> Result<Committed, StoreError> {
    let (forced_by_test, unflushed_by_test) = cfg_select! {
        any(test, feature = "testing") => (db.forces_every_commit(), db.skips_flush()),
        _ => (false, false),
    };
    let level = if batch.forced() || forced_by_test {
        Statement::SynchronousFull
    } else {
        Statement::SynchronousNormal
    };
    // A test store that never flushes keeps the level it was given when it was opened.
    if !unflushed_by_test {
        let _: usize = db.execute(level, &[])?;
    }
    let mut committing = false;
    let written = db.write_transaction(|| {
        let seq = next_seq(db)?;
        let mut run = Run::new();
        // A batch holds at most `BATCH_OPERATIONS_MOST` operations, so each position fits the
        // `u16` that reports it.
        for (index, operation) in (0..=u16::MAX).zip(batch.operations()) {
            run.apply(db, index, operation)
                .map_err(|error| at_operation(index, error))?;
        }
        run.record.threads_joined_or_left(db)?;
        still_named(db, &run.destroyed)?;
        parent_cycles(db, &run.mailboxes)?;
        for (key, value) in batch.cursors() {
            cursor::write(db, key, value)?;
        }
        committing = true;
        Ok((seq, run.record))
    });
    let (seq, record) =
        written.map_err(|error| if committing { at_commit(error) } else { error })?;
    Ok(Committed {
        seq,
        changes: record.into_change_set(),
    })
}

/// Adds one to the commit number and returns the new number.
fn next_seq(db: &Db) -> Result<Seq, StoreError> {
    db.query_row(Statement::NextSeq, &[], |row| row.integer(0))?
        .and_then(|raw| u64::try_from(raw).ok())
        .map(Seq::new)
        .ok_or(StoreError::Database {
            class: DatabaseClass::Corrupt,
            code: 0_i32,
        })
}

/// A refusal that a row's write made without knowing the operation, given the position of the
/// operation that made it.
const fn at_operation(index: u16, error: StoreError) -> StoreError {
    if let StoreError::BatchRefused {
        index: None,
        reason,
    } = error
    {
        return StoreError::BatchRefused {
            index: Some(index),
            reason,
        };
    }
    error
}

/// The error of a failed `COMMIT`: a deferred foreign key that names no row is an entity naming
/// an identifier not assigned, which no single operation is the cause of.
const fn at_commit(error: StoreError) -> StoreError {
    if let StoreError::Database {
        class: _,
        code: SQLITE_CONSTRAINT_FOREIGNKEY,
    } = error
    {
        return StoreError::BatchRefused {
            index: None,
            reason: Refusal::NamesUnassigned,
        };
    }
    error
}

/// What the operations of a batch have done so far: the change set, and what the checks before
/// the commit look at.
struct Run {
    record: Record,
    /// Each destroyed identifier that a row could still name, with its operation's position.
    destroyed: Vec<(u16, Destroyed)>,
    /// Each mailbox put, with its operation's position.
    mailboxes: Vec<(u16, i64)>,
}

impl Run {
    const fn new() -> Self {
        Self {
            record: Record::new(),
            destroyed: Vec::new(),
            mailboxes: Vec::new(),
        }
    }

    /// Applies the operation at `index`.
    ///
    /// A destroy is recorded only when the entity had a row: an identifier that was assigned
    /// but never put stood for nothing a subscriber could have seen. Its identifier row is
    /// deleted all the same, and checked for what still names it.
    fn apply(&mut self, db: &Db, index: u16, operation: &Operation) -> Result<(), StoreError> {
        match operation {
            Operation::PutAccount(value) => {
                account_assigned(db, index, value.id())?;
                let wrote = account::write(db, value)?;
                self.record.accounts.wrote(value.id(), wrote);
            }
            Operation::PutMailbox(value) => {
                let id = assigned(
                    db,
                    index,
                    Statement::MailboxIdAccount,
                    value.id(),
                    value.account(),
                )?;
                let wrote = mailbox::write(db, value)?;
                self.record.mailboxes.wrote(value.id(), wrote);
                self.mailboxes.push((index, id));
            }
            Operation::PutThread(value) => {
                let _: i64 = assigned(
                    db,
                    index,
                    Statement::ThreadIdAccount,
                    value.id(),
                    value.account(),
                )?;
                let wrote = thread::write(db, value)?;
                self.record.threads.wrote(value.id(), wrote);
            }
            Operation::PutMessage(value) => {
                let _: i64 = assigned(
                    db,
                    index,
                    Statement::MessageIdAccount,
                    value.id(),
                    value.account(),
                )?;
                let (wrote, before) = message::write(db, value)?;
                self.record
                    .message_wrote(value.id(), wrote, before, value.thread());
            }
            Operation::PutIdentity(value) => {
                let _: i64 = assigned(
                    db,
                    index,
                    Statement::IdentityIdAccount,
                    value.id(),
                    value.account(),
                )?;
                let wrote = identity::write(db, value)?;
                self.record.identities.wrote(value.id(), wrote);
            }
            Operation::DestroyAccount(id) => self.destroy_account(db, index, *id)?,
            Operation::DestroyMailbox(id) => self.destroy_mailbox(db, index, *id)?,
            Operation::DestroyThread(id) => self.destroy_thread(db, index, *id)?,
            Operation::DestroyMessage(id) => {
                let left = message::delete(db, *id)?;
                let _: Option<i64> = delete_id(db, Statement::DeleteMessageId, *id)?;
                if let Some(thread) = left {
                    self.record.message_destroyed(*id, thread);
                }
            }
            Operation::DestroyIdentity(id) => {
                let existed = identity::delete(db, *id)?;
                let _: Option<i64> = delete_id(db, Statement::DeleteIdentityId, *id)?;
                if existed {
                    self.record.identities.destroyed(*id);
                }
            }
        }
        Ok(())
    }

    /// Destroys account `id`, the operation at `index`, and keeps it for the check of what
    /// still names it.
    fn destroy_account(&mut self, db: &Db, index: u16, id: Id<Account>) -> Result<(), StoreError> {
        let existed = account::delete(db, id)?;
        if let Some(column) = delete_id(db, Statement::DeleteAccountId, id)? {
            if existed {
                self.record.accounts.destroyed(id);
            }
            self.destroyed
                .push((index, Destroyed::Account { id: column }));
        }
        Ok(())
    }

    /// Destroys mailbox `id`, the operation at `index`, and keeps it for the check of what
    /// still names it.
    fn destroy_mailbox(&mut self, db: &Db, index: u16, id: Id<Mailbox>) -> Result<(), StoreError> {
        let existed = mailbox::delete(db, id)?;
        if let Some((account, column)) = delete_id_of(db, Statement::DeleteMailboxId, id)? {
            if existed {
                self.record.mailboxes.destroyed(id);
            }
            let destroyed = Destroyed::Mailbox {
                account,
                id: column,
            };
            self.destroyed.push((index, destroyed));
        }
        Ok(())
    }

    /// Destroys thread `id`, the operation at `index`, and keeps it for the check of what still
    /// names it.
    fn destroy_thread(&mut self, db: &Db, index: u16, id: Id<Thread>) -> Result<(), StoreError> {
        let existed = thread::delete(db, id)?;
        if let Some((account, column)) = delete_id_of(db, Statement::DeleteThreadId, id)? {
            if existed {
                self.record.threads.destroyed(id);
            }
            let destroyed = Destroyed::Thread {
                account,
                id: column,
            };
            self.destroyed.push((index, destroyed));
        }
        Ok(())
    }
}

/// Refuses the put at `index` of account `id` unless its identifier is assigned.
///
/// The entity's row would be refused by its foreign key as well, but as a failure of the
/// database that names no operation.
fn account_assigned(db: &Db, index: u16, id: Id<Account>) -> Result<(), StoreError> {
    let refused = StoreError::BatchRefused {
        index: Some(index),
        reason: Refusal::NeverAssigned,
    };
    let Some(column) = id_column(id) else {
        return Err(refused);
    };
    db.query_row(
        Statement::AccountAssigned,
        &[Value::Integer(column)],
        |_| Ok(()),
    )?
    .ok_or(refused)
}

/// Refuses the put at `index` of entity `id` unless its identifier is assigned, to `account`,
/// and returns the identifier's column. `statement` reads the account of an identifier of the
/// entity's kind.
fn assigned<K>(
    db: &Db,
    index: u16,
    statement: Statement,
    id: Id<K>,
    account: Id<Account>,
) -> Result<i64, StoreError> {
    let refused = |reason| StoreError::BatchRefused {
        index: Some(index),
        reason,
    };
    let Some(column) = id_column(id) else {
        return Err(refused(Refusal::NeverAssigned));
    };
    let owner = db
        .query_row(statement, &[Value::Integer(column)], |row| row.integer(0))?
        .ok_or_else(|| refused(Refusal::NeverAssigned))?;
    if Some(owner) == id_column(account) {
        Ok(column)
    } else {
        Err(refused(Refusal::OtherAccount))
    }
}

/// Deletes identifier `id` with `statement`, which returns the identifier's account, or the
/// identifier itself for an account. None when it was not assigned.
fn delete_id<K>(db: &Db, statement: Statement, id: Id<K>) -> Result<Option<i64>, StoreError> {
    Ok(delete_id_of(db, statement, id)?.map(|(returned, _column)| returned))
}

/// Deletes identifier `id` with `statement`, as `delete_id` does, and returns with what the
/// statement returned the identifier's column.
fn delete_id_of<K>(
    db: &Db,
    statement: Statement,
    id: Id<K>,
) -> Result<Option<(i64, i64)>, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(None);
    };
    let returned = db.query_row(statement, &[Value::Integer(column)], |row| row.integer(0))?;
    Ok(returned.map(|value| (value, column)))
}

#[cfg(test)]
mod tests {
    use zganda_domain::change::ChangeSet;
    use zganda_domain::cursor::{Cursor, CursorKey, CursorScope};
    use zganda_domain::entity::{AccountParts, ThreadParts};
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::AccountName;

    use super::*;
    use crate::migrate::MIGRATIONS;
    use crate::open::open_writer_connection;
    use crate::row::fixture::id;

    /// A store's database, as opening makes it, with account 1 and its thread 20 assigned.
    fn database() -> (tempfile::TempDir, Db) {
        let directory = tempfile::tempdir().unwrap();
        let (db, _opened) = open_writer_connection(directory.path(), MIGRATIONS).unwrap();
        db.run_script(
            "INSERT INTO id_account (id) VALUES (1);
             INSERT INTO id_thread (id, account) VALUES (20, 1);",
        )
        .unwrap();
        (directory, db)
    }

    fn put_account() -> Operation {
        Operation::PutAccount(
            Account::new(AccountParts {
                id: id(1),
                name: AccountName::typed("a").unwrap(),
                services: Services::only(Service::MailStore),
            })
            .unwrap(),
        )
    }

    fn put_thread(raw: u64) -> Operation {
        Operation::PutThread(Thread::new(ThreadParts {
            id: id(raw),
            account: id(1),
        }))
    }

    fn key_in(account: u64, scope: &str) -> CursorKey {
        CursorKey::new(
            id(account),
            Service::MailStore,
            CursorScope::from_bytes(scope.as_bytes()).unwrap(),
        )
    }

    fn key(scope: &str) -> CursorKey {
        key_in(1, scope)
    }

    fn value(text: &str) -> Cursor {
        Cursor::from_bytes(text.as_bytes()).unwrap()
    }

    fn batch(operations: Vec<Operation>, cursors: Vec<(CursorKey, Cursor)>) -> Batch {
        Batch::new(operations, cursors).unwrap()
    }

    fn seq(db: &Db) -> Vec<i64> {
        db.test_integers("SELECT seq FROM store_meta").unwrap()
    }

    fn synchronous(db: &Db) -> Vec<i64> {
        db.test_integers("PRAGMA synchronous").unwrap()
    }

    // The level a transaction ran at stays set on the connection after it, so reading it after
    // the commit reads the level the commit used.
    #[test]
    fn an_account_batch_is_forced_and_a_mail_batch_is_not() {
        let (_directory, db) = database();
        let _: usize = db.execute(Statement::SynchronousNormal, &[]).unwrap();
        drop(commit(&db, &batch(vec![put_account()], Vec::new())).unwrap());
        assert_eq!(
            synchronous(&db),
            [2],
            "FULL for a batch that puts an account"
        );
        drop(commit(&db, &batch(vec![put_thread(20)], Vec::new())).unwrap());
        assert_eq!(synchronous(&db), [1], "NORMAL for a batch of mail");
    }

    #[test]
    fn a_cursor_commits_with_its_batch() {
        let (_directory, db) = database();
        drop(
            commit(
                &db,
                &batch(vec![put_thread(20)], vec![(key("Email"), value("s1"))]),
            )
            .unwrap(),
        );
        assert_eq!(cursor::read(&db, &key("Email")), Ok(Some(value("s1"))));
    }

    #[test]
    fn a_refused_batch_leaves_the_cursor() {
        let (_directory, db) = database();
        let first = commit(&db, &batch(Vec::new(), vec![(key("Email"), value("s1"))])).unwrap();
        assert_eq!(
            commit(
                &db,
                &batch(vec![put_thread(99)], vec![(key("Email"), value("s2"))])
            ),
            Err(StoreError::BatchRefused {
                index: Some(0),
                reason: Refusal::NeverAssigned
            }),
            "an operation refused"
        );
        assert_eq!(
            commit(
                &db,
                &batch(
                    Vec::new(),
                    vec![
                        (key("Email"), value("s2")),
                        (key_in(7, "Email"), value("s2"))
                    ]
                )
            ),
            Err(StoreError::BatchRefused {
                index: None,
                reason: Refusal::NamesUnassigned
            }),
            "a cursor of an account never assigned, refused at commit"
        );
        assert_eq!(cursor::read(&db, &key("Email")), Ok(Some(value("s1"))));
        assert_eq!(
            seq(&db),
            [i64::try_from(first.seq.get()).unwrap()],
            "no number taken"
        );
    }

    #[test]
    fn sixteen_cursors_in_one_batch() {
        let (_directory, db) = database();
        let cursors: Vec<_> = (0..16_u8)
            .map(|n| (key(&format!("scope-{n}")), value(&format!("state-{n}"))))
            .collect();
        drop(commit(&db, &batch(Vec::new(), cursors.clone())).unwrap());
        for (written_key, written) in cursors {
            assert_eq!(cursor::read(&db, &written_key), Ok(Some(written)));
        }
    }

    #[test]
    fn a_batch_of_cursors_alone() {
        let (_directory, db) = database();
        let before = seq(&db);
        let committed = commit(&db, &batch(Vec::new(), vec![(key("Email"), value("s1"))])).unwrap();
        assert_eq!(committed.changes, ChangeSet::default(), "no entity changed");
        assert_eq!(
            before.iter().map(|number| number + 1).collect::<Vec<_>>(),
            seq(&db),
            "it took a number"
        );
        assert_eq!(cursor::read(&db, &key("Email")), Ok(Some(value("s1"))));
    }
}
