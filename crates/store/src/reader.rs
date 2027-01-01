// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Reading committed states. Each reader owns a read-only connection, and every read happens
//! inside a snapshot: a read transaction that lasts one call's work.
//!
//! A reader never holds a transaction between calls. While a read transaction is open, SQLite
//! cannot copy the log past the commit that transaction sees, so a reader left open would let
//! the log grow without bound. A snapshot borrows its reader, so it cannot outlive the reader,
//! and a reader holds one snapshot at a time. Dropping a snapshot ends its transaction; holding
//! it no longer than one call's work is the duty of its owner.

#[cfg(feature = "testing")]
use std::collections::BTreeMap;
use std::path::Path;

use zganda_domain::cursor::{Cursor, CursorKey};
use zganda_domain::entity::{Account, Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_domain::number::Count;
use zganda_domain::server_ref::ServerRef;
use zganda_domain::view::{AggregateDefinition, ListView};

use crate::batch::BatchError;
use crate::bounds::{PAGE_MOST, READ_MOST, READERS_MOST};
use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::{DatabaseClass, StoreError};
use crate::kinds::{__private, Stored, Synced, page_statement, reference_statements, synced_kind};
use crate::row::code::{id_column, id_of};
use crate::row::{count, cursor, view};
use crate::seq::{Seq, last_seq};
use crate::sync::Arc;
#[cfg(feature = "testing")]
use crate::sync::Mutex;
use crate::sync::atomic::{AtomicUsize, Ordering};
use crate::views::sent::RowFault;
use crate::views::source::{Frame, Rows, Source};

/// The identifiers to read in one call: at most [`READ_MOST`]. An identifier may appear more
/// than once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdList<K>(Vec<Id<K>>);

impl<K> IdList<K> {
    /// The list of `ids`, in their order.
    ///
    /// # Errors
    ///
    /// [`BatchError::TooManyIdentifiers`] when there are more than [`READ_MOST`].
    pub fn new(ids: Vec<Id<K>>) -> Result<Self, BatchError> {
        if ids.len() > READ_MOST {
            return Err(BatchError::TooManyIdentifiers);
        }
        Ok(Self(ids))
    }

    /// The identifiers, in their order.
    #[must_use]
    pub fn as_slice(&self) -> &[Id<K>] {
        &self.0
    }
}

/// One of the store's read connections. Dropping it closes the connection and frees its place,
/// so that another reader can be opened.
#[derive(Debug)]
pub struct Reader {
    // Dropped before the place, so that a freed place never stands for an open connection.
    db: Db,
    _place: Place,
}

impl Reader {
    /// Opens a reader on the database file at `path`, in the place `place`.
    pub(crate) fn open(path: &Path, place: Place) -> Result<Self, StoreError> {
        Ok(Self {
            db: Db::open_reader(path)?,
            _place: place,
        })
    }

    /// Begins a snapshot: every read through it sees the database as the commit it names left
    /// it, whatever is committed meanwhile.
    ///
    /// # Errors
    ///
    /// A database error when the transaction cannot begin or the commit number cannot be read.
    pub fn snapshot(&mut self) -> Result<Snapshot<'_>, StoreError> {
        Snapshot::begin(&self.db)
    }

    /// Counts every statement the reader runs from now on, and gives the counts.
    #[cfg(feature = "testing")]
    pub(crate) fn count_statements(&self) -> Ran {
        let ran = Ran::default();
        let counts = Arc::clone(&ran);
        self.db.observe_with(Box::new(move |name| {
            let mut held = counts.lock().expect("a count of statements does not panic");
            let count = held.entry(name).or_insert(0_u64);
            *count = count.saturating_add(1);
            drop(held);
        }));
        ran
    }
}

/// How many times each statement ran on a connection, by the statement's name.
#[cfg(feature = "testing")]
pub(crate) type Ran = Arc<Mutex<BTreeMap<&'static str, u64>>>;

/// Each pair of a mailbox and a keyword whose kept count is not the real one.
///
/// A pair is `(mailbox, keyword, kept, real)`, with keyword 0 for the mailbox alone. A pair with
/// no kept row has a kept count of 0, and a kept row that no message gives has a real count of
/// 0. An empty answer means every count is right.
///
/// # Panics
///
/// When the read fails.
#[cfg(feature = "testing")]
#[must_use]
pub fn counts_check(reader: &Reader) -> Vec<(i64, i64, i64, i64)> {
    let mut faults = Vec::new();
    reader
        .db
        .query_each(Statement::CountsCheck, &[], |row| {
            faults.push((
                row.integer(0)?,
                row.integer(1)?,
                row.integer(2)?,
                row.integer(3)?,
            ));
            Ok(())
        })
        .expect("the counts check reads the file");
    faults
}

/// A place among the store's [`READERS_MOST`] read connections, given back when dropped.
#[derive(Debug)]
pub(crate) struct Place {
    open: Arc<AtomicUsize>,
}

impl Place {
    /// Takes a place from `open`, the count of readers open, or none when every place is taken.
    pub(crate) fn take(open: &Arc<AtomicUsize>) -> Option<Self> {
        open.try_update(Ordering::AcqRel, Ordering::Acquire, |count| {
            (count < READERS_MOST).then(|| count.saturating_add(1))
        })
        .ok()
        .map(|_before| Self {
            open: Arc::clone(open),
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _: usize = self.open.fetch_sub(1, Ordering::AcqRel);
    }
}

/// A read transaction on a reader's connection, ended when the snapshot is dropped.
#[derive(Debug)]
pub struct Snapshot<'reader> {
    db: &'reader Db,
    seq: Seq,
}

impl<'reader> Snapshot<'reader> {
    /// Begins a read transaction on `db` and reads the commit number at once. Under WAL the
    /// transaction's view is fixed by its first read, not by `BEGIN`, so the number read is that
    /// of the state every later read sees.
    pub(crate) fn begin(db: &'reader Db) -> Result<Self, StoreError> {
        // A snapshot that was leaked, not dropped, left its transaction open, and `BEGIN` would
        // fail for good.
        if !db.is_autocommit() {
            let _: usize = db.execute(Statement::Rollback, &[])?;
        }
        let _: usize = db.execute(Statement::BeginRead, &[])?;
        match last_seq(db) {
            Ok(seq) => Ok(Self { db, seq }),
            Err(error) => {
                end(db);
                Err(error)
            }
        }
    }

    /// The connection the snapshot reads on, for the row modules.
    pub(crate) const fn db(&self) -> &Db {
        self.db
    }

    /// The number of the last commit the snapshot sees.
    #[must_use]
    pub const fn seq(&self) -> Seq {
        self.seq
    }

    /// The entity `id`, or none when it has no row.
    ///
    /// # Errors
    ///
    /// [`StoreError::Unreadable`] when its rows are not a valid entity; a database error
    /// otherwise.
    pub fn get<K: Stored>(&self, id: Id<K>) -> Result<Option<K>, StoreError> {
        <K as __private::Stored>::read(self, id)
    }

    /// The entity of each of `ids`, in their order: one answer for each, so that an entity whose
    /// rows are not valid is that entry's [`StoreError::Unreadable`] and the others are read.
    ///
    /// # Errors
    ///
    /// A database error when the read fails as a whole.
    pub fn get_many<K: Stored>(
        &self,
        ids: &IdList<K>,
    ) -> Result<Vec<Result<Option<K>, StoreError>>, StoreError> {
        <K as __private::Stored>::read_many(self, &ids.0)
    }

    /// The identifier of the server reference `reference` in `account`, or none when it was
    /// never assigned one.
    ///
    /// # Errors
    ///
    /// A database error.
    pub fn id_of<K: Synced>(
        &self,
        account: Id<Account>,
        reference: &ServerRef<K>,
    ) -> Result<Option<Id<K>>, StoreError> {
        let Some(account_column) = id_column(account) else {
            return Ok(None);
        };
        self.db.query_row(
            reference_statements(synced_kind::<K>()).find,
            &[
                Value::Integer(account_column),
                Value::Blob(reference.as_bytes()),
            ],
            |row| id_of(row.integer(0)?).ok_or_else(corrupt),
        )
    }

    /// The server reference of identifier `id`, or none when it has none: it was made on this
    /// machine, or it is not assigned.
    ///
    /// # Errors
    ///
    /// A database error, with class `Corrupt` when the stored reference is not one.
    pub fn server_ref_of<K: Synced>(&self, id: Id<K>) -> Result<Option<ServerRef<K>>, StoreError> {
        let Some(column) = id_column(id) else {
            return Ok(None);
        };
        let reference = self.db.query_row(
            reference_statements(synced_kind::<K>()).server_ref,
            &[Value::Integer(column)],
            |row| {
                row.optional_blob(0)?
                    .map(|bytes| ServerRef::from_bytes(bytes).map_err(|_refused| corrupt()))
                    .transpose()
            },
        )?;
        Ok(reference.flatten())
    }

    /// The first mailbox of `account` with the role `role`, in the order a mailbox list shows
    /// them, or none when the account has no such mailbox.
    ///
    /// # Errors
    ///
    /// A database error.
    pub fn mailbox_of_role(
        &self,
        account: Id<Account>,
        role: &MailboxRole,
    ) -> Result<Option<Id<Mailbox>>, StoreError> {
        let Some(column) = id_column(account) else {
            return Ok(None);
        };
        self.db.query_row(
            Statement::MailboxOfRole,
            &[Value::Integer(column), Value::Text(role.as_str())],
            |row| id_of(row.integer(0)?).ok_or_else(corrupt),
        )
    }

    /// The cursor of `key`, or none when none was committed.
    ///
    /// # Errors
    ///
    /// A database error, with class `Corrupt` when the stored value is not a cursor.
    pub fn cursor(&self, key: &CursorKey) -> Result<Option<Cursor>, StoreError> {
        cursor::read(self.db, key)
    }

    /// Up to `most` identifiers of the entities of kind `K`, ascending, from the first after
    /// `after`, or from the first of all when it is none. `most` is capped at [`PAGE_MOST`]. An
    /// empty page is the end.
    ///
    /// # Errors
    ///
    /// A database error.
    pub fn ids<K: Stored>(
        &self,
        after: Option<Id<K>>,
        most: u16,
    ) -> Result<Vec<Id<K>>, StoreError> {
        let start = match after.map(id_column) {
            None => 0,
            Some(Some(column)) => column,
            // No identifier SQLite holds comes after one it cannot hold.
            Some(None) => return Ok(Vec::new()),
        };
        let limit = page_limit(most);
        let mut ids = Vec::new();
        self.db.query_each(
            page_statement(K::KIND),
            &[Value::Integer(start), Value::Integer(limit)],
            |row| {
                ids.push(id_of(row.integer(0)?).ok_or_else(corrupt)?);
                Ok(())
            },
        )?;
        Ok(ids)
    }
}

/// A snapshot as the views thread reads it.
///
/// It is a type of its own, not the snapshot, because a snapshot's own `seq`, `get` and
/// `get_many` have the names of the trait's and not all its signatures, and a type with two
/// methods of one name is refused by a lint.
#[derive(Debug)]
pub struct Framed<'reader>(Snapshot<'reader>);

impl Source for Reader {
    type Frame<'a> = Framed<'a>;

    fn begin(&mut self) -> Result<Framed<'_>, StoreError> {
        self.snapshot().map(Framed)
    }
}

impl Frame for Framed<'_> {
    fn seq(&self) -> Seq {
        self.0.seq
    }

    fn get<K: Stored>(&self, id: Id<K>) -> Result<Option<K>, StoreError> {
        self.0.get(id)
    }

    fn get_many<K: Stored>(&self, ids: &IdList<K>) -> Result<Rows<K>, StoreError> {
        let answers = self.0.get_many(ids)?;
        let mut rows = Vec::with_capacity(answers.len());
        for (&asked, answer) in ids.0.iter().zip(answers) {
            match answer {
                Ok(Some(entity)) => rows.push((asked, Ok(entity))),
                Ok(None) => {}
                Err(StoreError::Unreadable { kind, id }) => {
                    rows.push((asked, Err(RowFault { kind, id })));
                }
                Err(error) => return Err(error),
            }
        }
        Ok(rows)
    }

    fn count(&self, count: &AggregateDefinition) -> Result<Count, StoreError> {
        count::read(self.0.db, count)
    }

    fn messages(
        &self,
        view: &ListView<Message>,
        most: usize,
    ) -> Result<Vec<Id<Message>>, StoreError> {
        view::messages(self.0.db, view, most)
    }

    fn matching(
        &self,
        view: &ListView<Message>,
        candidates: &[Id<Message>],
    ) -> Result<Vec<Id<Message>>, StoreError> {
        view::matching(self.0.db, view, candidates)
    }

    fn precedes(
        &self,
        view: &ListView<Message>,
        a: Id<Message>,
        b: Id<Message>,
    ) -> Result<Option<bool>, StoreError> {
        view::precedes(self.0.db, view, a, b)
    }

    fn mailboxes(
        &self,
        view: &ListView<Mailbox>,
        most: usize,
    ) -> Result<Vec<Id<Mailbox>>, StoreError> {
        view::mailboxes(self.0.db, view, most)
    }
}

impl Drop for Snapshot<'_> {
    fn drop(&mut self) {
        end(self.db);
    }
}

/// The number of identifiers to ask for when `most` are wanted: `most`, capped at
/// [`PAGE_MOST`].
fn page_limit(most: u16) -> i64 {
    // The cap is far below `i64::MAX`, so the conversion holds.
    i64::try_from(usize::from(most).min(PAGE_MOST)).unwrap_or(0)
}

/// Ends the read transaction on `db`. Ending a read transaction changes nothing, so a failure
/// is not reported; a transaction left open makes the next snapshot's `BEGIN` fail, so a failed
/// commit is followed by a rollback.
fn end(db: &Db) {
    if db.execute(Statement::Commit, &[]).is_err() {
        let _: Option<usize> = db.execute(Statement::Rollback, &[]).ok();
    }
}

/// The error of an identifier or a server reference in the file that the store never writes,
/// which only a file changed by another program holds.
const fn corrupt() -> StoreError {
    StoreError::Database {
        class: DatabaseClass::Corrupt,
        code: 0_i32,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::mem::ManuallyDrop;

    use jiff::Timestamp;
    use zganda_domain::address::EmailAddress;
    use zganda_domain::change::Changes;
    use zganda_domain::cursor::CursorScope;
    use zganda_domain::entity::{
        AccountParts, Attachments, Correspondents, Envelope, EnvelopeParts, Header, Identity,
        IdentityParts, MailboxParts, MessageMailboxes, MessageParts, Removal, Subscription, Thread,
        ThreadParts,
    };
    use zganda_domain::keyword::Keyword;
    use zganda_domain::kind::Kind;
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::{MessageSize, SortOrder};
    use zganda_domain::service::{Service, Services};
    use zganda_domain::text::{AccountName, MailboxName, Preview};
    use zganda_domain::time::ReceivedAt;
    use zganda_domain::view::{
        Direction, KeywordCondition, MailboxFilter, MailboxSort, MessageFilter, MessageSort,
        MessageSortKey,
    };

    use super::*;
    use crate::assign::AssignList;
    use crate::batch::{Batch, Operation};
    use crate::db::Counters;
    use crate::kinds::SyncedKind;
    use crate::row::count::{self, Filing};
    use crate::row::fixture::{database, id};
    use crate::row::{Wrote, account, identity, mailbox, message, thread};
    use crate::views::place::{Placed, place};
    use crate::{apply, assign};

    fn mailbox_of(raw: u64) -> Mailbox {
        Mailbox::new(MailboxParts {
            id: id(raw),
            account: id(1),
            parent: None,
            name: MailboxName::typed("m").unwrap(),
            role: None,
            sort_order: SortOrder::new(0),
            rights: MailboxRights::empty(),
            subscription: Subscription::Unsubscribed,
        })
        .unwrap()
    }

    #[test]
    fn an_unreadable_row_fails_alone() {
        let (_directory, db) = database();
        db.run_script(
            "INSERT INTO store_meta (id, seq, collation_stamp, schema_text) VALUES (1, 7, '', '')",
        )
        .unwrap();
        for raw in [10, 11, 12] {
            assert_eq!(mailbox::write(&db, &mailbox_of(raw)), Ok(Wrote::Created));
        }
        db.run_script("UPDATE mailbox SET role = hex(zeroblob(150)) WHERE id = 11")
            .unwrap();

        let snapshot = Snapshot::begin(&db).unwrap();
        assert_eq!(snapshot.seq(), Seq::new(7), "the stored number");
        let ids = IdList::new(vec![id(10), id(11), id(12)]).unwrap();
        assert_eq!(
            snapshot.get_many(&ids),
            Ok(vec![
                Ok(Some(mailbox_of(10))),
                Err(StoreError::Unreadable {
                    kind: Kind::Mailbox,
                    id: 11
                }),
                Ok(Some(mailbox_of(12))),
            ]),
            "one answer for each"
        );
    }

    #[test]
    fn a_frame_gives_a_row_for_each_entity_it_can_read() {
        let (_directory, db) = database();
        db.run_script(
            "INSERT INTO store_meta (id, seq, collation_stamp, schema_text) VALUES (1, 7, '', '')",
        )
        .unwrap();
        for raw in [10, 11, 12] {
            assert_eq!(mailbox::write(&db, &mailbox_of(raw)), Ok(Wrote::Created));
        }
        db.run_script("UPDATE mailbox SET role = hex(zeroblob(150)) WHERE id = 11")
            .unwrap();
        let frame = Framed(Snapshot::begin(&db).unwrap());
        assert_eq!(
            Frame::seq(&frame),
            Seq::new(7),
            "the commit the snapshot sees"
        );
        // 99 has no row and 11's row is not a mailbox.
        let asked = IdList::new(vec![id(12), id(99), id(11), id(10)]).unwrap();
        assert_eq!(
            asked.as_slice(),
            [id(12), id(99), id(11), id(10)],
            "the order asked for is kept",
        );
        assert_eq!(
            Frame::get_many(&frame, &asked),
            Ok(vec![
                (id(12), Ok(mailbox_of(12))),
                (
                    id(11),
                    Err(RowFault {
                        kind: Kind::Mailbox,
                        id: 11
                    })
                ),
                (id(10), Ok(mailbox_of(10))),
            ]),
            "a row for each that exists, in the order asked; the unreadable one is its own fault"
        );
    }

    #[test]
    fn a_dropped_snapshot_leaves_no_transaction() {
        let (_directory, db) = database();
        db.run_script(
            "INSERT INTO store_meta (id, seq, collation_stamp, schema_text) VALUES (1, 0, '', '')",
        )
        .unwrap();
        drop(Snapshot::begin(&db).unwrap());
        drop(Snapshot::begin(&db).unwrap());
        assert!(
            db.execute(Statement::BeginRead, &[]).is_ok(),
            "none is open"
        );
    }

    #[test]
    fn a_leaked_snapshot_does_not_break_the_next() {
        let (_directory, db) = database();
        db.run_script(
            "INSERT INTO store_meta (id, seq, collation_stamp, schema_text) VALUES (1, 4, '', '')",
        )
        .unwrap();
        let leaked = ManuallyDrop::new(Snapshot::begin(&db).unwrap());
        assert_eq!(leaked.seq(), Seq::new(4), "the first snapshot reads");
        assert!(!db.is_autocommit(), "the leaked transaction is open");
        let next = Snapshot::begin(&db).unwrap();
        assert_eq!(next.seq(), Seq::new(4), "the next snapshot reads");
        drop(next);
        assert!(db.is_autocommit(), "and ends its own transaction");
    }

    #[test]
    fn a_page_is_capped_at_the_most() {
        let cap = i64::try_from(PAGE_MOST).unwrap();
        assert_eq!(page_limit(0), 0, "none asked");
        assert_eq!(page_limit(10), 10, "below the cap");
        assert_eq!(
            page_limit(u16::try_from(PAGE_MOST).unwrap()),
            cap,
            "the cap"
        );
        assert_eq!(page_limit(u16::MAX), cap, "above the cap");
    }

    #[test]
    fn a_failed_begin_leaves_no_transaction() {
        let (_directory, db) = database();
        assert_eq!(
            Snapshot::begin(&db).map(|snapshot| snapshot.seq()),
            Err(StoreError::OtherLayout),
            "no commit number"
        );
        assert!(
            db.execute(Statement::BeginRead, &[]).is_ok(),
            "none is open"
        );
    }

    #[test]
    fn the_most_identifiers_are_accepted_and_one_more_refused() {
        let ids = |count: u64| (1..=count).map(id::<Mailbox>).collect::<Vec<_>>();
        let most = u64::try_from(READ_MOST).unwrap();
        assert!(IdList::new(ids(most)).is_ok(), "the most");
        assert_eq!(
            IdList::new(ids(most + 1)),
            Err(BatchError::TooManyIdentifiers),
            "one more"
        );
    }

    fn identity_of() -> Identity {
        Identity::new(IdentityParts {
            id: id(40),
            account: id(1),
            name: None,
            address: EmailAddress::typed("me@example.com").unwrap(),
            reply_to: Correspondents::new(Vec::new()).unwrap(),
            bcc: Correspondents::new(Vec::new()).unwrap(),
            removal: Removal::Refused,
        })
    }

    const MESSAGES: u64 = 2_000;
    const FIRST_MESSAGE: u64 = 1_000;

    fn message_of(raw: u64) -> Message {
        let mailbox = raw
            .checked_rem(4)
            .map_or(10, |rest| rest.saturating_add(10));
        let keywords = if raw.is_multiple_of(3) {
            BTreeSet::from([Keyword::typed("$seen").unwrap()])
        } else {
            BTreeSet::new()
        };
        Message::new(MessageParts {
            id: id(raw),
            account: id(1),
            thread: id(raw
                .checked_rem(2)
                .map_or(20, |rest| rest.saturating_add(20))),
            mailboxes: MessageMailboxes::new(id(mailbox)),
            keywords,
            size: MessageSize::new(raw),
            received_at: ReceivedAt::new(
                Timestamp::from_second(i64::try_from(raw).unwrap()).unwrap(),
            ),
            attachments: Attachments::Absent,
            preview: Preview::typed("").unwrap(),
            envelope: Envelope::new(EnvelopeParts {
                from: Header::Absent,
                sender: Header::Absent,
                reply_to: Header::Absent,
                to: Header::Absent,
                cc: Header::Absent,
                bcc: Header::Absent,
                subject: Header::Absent,
                sent_at: Header::Absent,
                message_id: Header::Absent,
                in_reply_to: Header::Absent,
                references: Header::Absent,
            }),
        })
        .unwrap()
    }

    /// Asserts that `statements`, run by `work`, scanned no table, sorted nothing and built no
    /// index of their own. The counts are read before and after, so that only `work` is judged.
    fn assert_no_scan(db: &Db, statements: &[Statement], what: &str, work: impl FnOnce()) {
        for statement in statements {
            let _: Counters = db.counters(*statement).unwrap();
        }
        work();
        for statement in statements {
            let counted = db.counters(*statement).unwrap();
            assert!(
                counted.vm_steps > 0_i32,
                "{what}: {statement:?} did not run"
            );
            assert_eq!(
                Counters {
                    vm_steps: 0,
                    ..counted
                },
                Counters {
                    full_scan_steps: 0,
                    sorts: 0,
                    automatic_index_rows: 0,
                    vm_steps: 0,
                },
                "{what}: {statement:?}"
            );
        }
    }

    /// Asserts that each of `statements`, run by `work`, found its rows by search: no table
    /// scanned, no index of its own built, and one sort, of the few candidates it is given. The
    /// values are those the plan is read with.
    fn assert_searches_then_sorts_candidates(
        db: &Db,
        statements: &[(Statement, Vec<Value<'_>>)],
        what: &str,
        work: impl FnOnce(),
    ) {
        for (statement, _values) in statements {
            let _: Counters = db.counters(*statement).unwrap();
        }
        work();
        for (listed, values) in statements {
            let statement = *listed;
            let counted = db.counters(statement).unwrap();
            assert!(
                counted.vm_steps > 0_i32,
                "{what}: {statement:?} did not run"
            );
            assert_eq!(
                (
                    counted.full_scan_steps,
                    counted.automatic_index_rows,
                    counted.sorts
                ),
                (0_i32, 0_i32, 1_i32),
                "{what}: {statement:?}"
            );
            let plan = db.plan(statement, values).unwrap();
            assert!(
                plan.iter()
                    .all(|step| !step.starts_with("SCAN") || step.contains("VIRTUAL TABLE")),
                "{what}: {statement:?} scans a table: {plan:?}"
            );
            assert!(
                plan.iter()
                    .any(|step| step
                        .contains("message_mailbox_by_message (message=? AND mailbox=?)")),
                "{what}: {statement:?} finds no candidate by its key: {plan:?}"
            );
            assert!(
                plan.iter()
                    .any(|step| step.contains("USE TEMP B-TREE FOR ORDER BY")),
                "{what}: {statement:?} sorts the candidates: {plan:?}"
            );
        }
    }

    /// Asserts that each of `statements`, run by `work`, read an index in its own order: no sort
    /// and no index of its own built, and a plan that names the index.
    fn assert_scans_its_index_without_sorting(
        db: &Db,
        statements: &[(Statement, Vec<Value<'_>>)],
        what: &str,
        work: impl FnOnce(),
    ) {
        for (statement, _values) in statements {
            let _: Counters = db.counters(*statement).unwrap();
        }
        work();
        for (listed, values) in statements {
            let statement = *listed;
            let counted = db.counters(statement).unwrap();
            assert!(
                counted.vm_steps > 0_i32,
                "{what}: {statement:?} did not run"
            );
            assert_eq!(
                (counted.sorts, counted.automatic_index_rows),
                (0_i32, 0_i32),
                "{what}: {statement:?}"
            );
            let plan = db.plan(statement, values).unwrap();
            assert!(
                plan.iter().any(|step| {
                    step.contains("message_mailbox USING PRIMARY KEY")
                        || step.contains("mailbox_by_display")
                }),
                "{what}: {statement:?} reads no index of the order: {plan:?}"
            );
            assert!(
                plan.iter().all(|step| !step.contains("TEMP B-TREE")),
                "{what}: {statement:?} sorts: {plan:?}"
            );
        }
    }

    fn list_of(
        mailbox: u64,
        keyword: Option<KeywordCondition>,
        direction: Direction,
    ) -> ListView<Message> {
        ListView::new(
            MessageFilter::new(id(mailbox), keyword),
            MessageSort::new(MessageSortKey::ReceivedAt, direction),
        )
    }

    fn seen() -> KeywordCondition {
        KeywordCondition::Has(Keyword::typed("$seen").unwrap())
    }

    fn not_seen() -> KeywordCondition {
        KeywordCondition::Lacks(Keyword::typed("$seen").unwrap())
    }

    /// The statements a list view runs, each held to its kind of plan.
    fn assert_lists_search(db: &Db) {
        let snapshot = &Framed(Snapshot::begin(db).unwrap());
        assert_places_by_search(db, snapshot);
        assert_listings_scan_their_index(db, snapshot);
        assert_candidates_are_searched(db, snapshot);
    }

    fn assert_places_by_search(db: &Db, snapshot: &Framed<'_>) {
        let one = |raw: u64| id::<Message>(FIRST_MESSAGE.saturating_add(raw));
        assert_no_scan(db, &[Statement::KeywordId], "a keyword's number", || {
            let list = list_of(10, Some(seen()), Direction::Ascending);
            assert_ne!(snapshot.messages(&list, 5).unwrap().len(), 0_usize, "some");
        });
        assert_no_scan(
            db,
            &[
                Statement::MessagePrecedesAscending,
                Statement::MessagePrecedesDescending,
            ],
            "place a row",
            || {
                for direction in [Direction::Ascending, Direction::Descending] {
                    let list = list_of(10, None, direction);
                    let (a, b) = (one(0), one(4));
                    let before = snapshot.precedes(&list, a, b).unwrap();
                    let ascending = direction == Direction::Ascending;
                    assert_eq!(before, Some(ascending), "the order of two rows");
                    let elsewhere = snapshot.precedes(&list, a, one(1)).unwrap();
                    assert_eq!(elsewhere, None, "one is not filed in the mailbox");
                }
            },
        );
        // Each of the two steps finds its row by the message and the mailbox: the plan that walks
        // the mailbox's rows instead is a search too, and shows no scan.
        for statement in [
            Statement::MessagePrecedesAscending,
            Statement::MessagePrecedesDescending,
        ] {
            let values = [
                Value::Integer(10),
                Value::Integer(1000),
                Value::Integer(1004),
            ];
            let plan = db.plan(statement, &values).unwrap();
            assert_eq!(plan.len(), 2, "{statement:?} has two steps: {plan:?}");
            assert!(
                plan.iter().all(|step| step.contains(
                    "USING COVERING INDEX message_mailbox_by_message (message=? AND mailbox=?)"
                )),
                "{statement:?} finds each row by its message: {plan:?}"
            );
        }
    }

    fn assert_listings_scan_their_index(db: &Db, snapshot: &Framed<'_>) {
        let mailbox = Value::Integer(10);
        let keyword = Value::Integer(1);
        let limit = Value::Integer(20);
        assert_scans_its_index_without_sorting(
            db,
            &[
                (Statement::ListMessagesAscending, vec![mailbox, limit]),
                (Statement::ListMessagesDescending, vec![mailbox, limit]),
                (
                    Statement::ListMessagesHavingAscending,
                    vec![mailbox, keyword, limit],
                ),
                (
                    Statement::ListMessagesHavingDescending,
                    vec![mailbox, keyword, limit],
                ),
                (
                    Statement::ListMessagesLackingAscending,
                    vec![mailbox, keyword, limit],
                ),
                (
                    Statement::ListMessagesLackingDescending,
                    vec![mailbox, keyword, limit],
                ),
            ],
            "list the messages of a view",
            || {
                for direction in [Direction::Ascending, Direction::Descending] {
                    for test in [None, Some(seen()), Some(not_seen())] {
                        let list = list_of(10, test, direction);
                        let listed = snapshot.messages(&list, 9).unwrap();
                        assert_eq!(listed.len(), 10, "one past the bound");
                    }
                }
            },
        );
        assert_scans_its_index_without_sorting(
            db,
            &[(Statement::ListMailboxes, vec![Value::Integer(1), limit])],
            "list the mailboxes",
            || {
                let view =
                    ListView::new(MailboxFilter::new(id(1)), MailboxSort::ServerOrderThenName);
                assert_eq!(snapshot.mailboxes(&view, 10).unwrap().len(), 3);
            },
        );
    }

    fn assert_candidates_are_searched(db: &Db, snapshot: &Framed<'_>) {
        let one = |raw: u64| id::<Message>(FIRST_MESSAGE.saturating_add(raw));
        let candidates = [one(0), one(4), one(8), one(9)];
        let mailbox = Value::Integer(10);
        let keyword = Value::Integer(1);
        let json = Value::Text("[1000,1004,1008,1009]");
        assert_searches_then_sorts_candidates(
            db,
            &[
                (Statement::MatchingMessagesAscending, vec![mailbox, json]),
                (Statement::MatchingMessagesDescending, vec![mailbox, json]),
                (
                    Statement::MatchingMessagesHavingAscending,
                    vec![mailbox, keyword, json],
                ),
                (
                    Statement::MatchingMessagesHavingDescending,
                    vec![mailbox, keyword, json],
                ),
                (
                    Statement::MatchingMessagesLackingAscending,
                    vec![mailbox, keyword, json],
                ),
                (
                    Statement::MatchingMessagesLackingDescending,
                    vec![mailbox, keyword, json],
                ),
            ],
            "pick the candidates in a view",
            || {
                for direction in [Direction::Ascending, Direction::Descending] {
                    for test in [None, Some(seen()), Some(not_seen())] {
                        let list = list_of(10, test, direction);
                        let found = snapshot.matching(&list, &candidates).unwrap();
                        assert_ne!(found.len(), 0_usize, "some are in the view");
                    }
                }
            },
        );
    }

    /// A database of 2,000 messages in 4 mailboxes, with one entity of every other kind and a
    /// cursor. The store never gathers statistics for the planner, so none exist yet.
    fn filled() -> (tempfile::TempDir, Db) {
        let (directory, db) = database();
        db.run_script(
            "INSERT INTO store_meta (id, seq, collation_stamp, schema_text) VALUES (1, 1, '', '');
             INSERT INTO id_mailbox (id, account) VALUES (13, 1);
             WITH RECURSIVE n (i) AS (SELECT 1000 UNION ALL SELECT i + 1 FROM n WHERE i < 2999)
             INSERT INTO id_message (id, account, server_ref)
             SELECT i, 1, CAST('ref' || i AS BLOB) FROM n",
        )
        .unwrap();
        db.write_transaction(|| {
            let _: Wrote = account::write(
                &db,
                &Account::new(AccountParts {
                    id: id(1),
                    name: AccountName::typed("a").unwrap(),
                    services: Services::only(Service::MailStore),
                })
                .unwrap(),
            )?;
            let _: Wrote = thread::write(
                &db,
                &Thread::new(ThreadParts {
                    id: id(20),
                    account: id(1),
                }),
            )?;
            let _: Wrote = identity::write(&db, &identity_of())?;
            for raw in 10..=12 {
                let _: Wrote = mailbox::write(&db, &mailbox_of(raw))?;
            }
            for raw in FIRST_MESSAGE..FIRST_MESSAGE + MESSAGES {
                let _: (Wrote, Option<Id<Thread>>) = message::write(&db, &message_of(raw))?;
            }
            let key = CursorKey::new(
                id(1),
                Service::MailStore,
                CursorScope::from_bytes(b"Mailbox").unwrap(),
            );
            cursor::write(&db, &key, &Cursor::from_bytes(b"state").unwrap())
        })
        .unwrap();
        (directory, db)
    }

    /// Files messages 1 to 2,000 in mailbox 10, received in the order of their numbers, with the
    /// keyword `$seen` on every thousandth.
    fn one_seen_in_a_thousand() -> (tempfile::TempDir, Db) {
        let (directory, db) = database();
        db.run_script(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO store_meta (id, seq, collation_stamp, schema_text) VALUES (1, 1, '', '');
             INSERT INTO keyword (id, name) VALUES (1, '$seen');
             WITH RECURSIVE n (i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000)
             INSERT INTO message_mailbox (mailbox, received_s, received_ns, message, account)
             SELECT 10, i, 0, i, 1 FROM n;
             INSERT INTO message_keyword (message, keyword) VALUES (1000, 1), (2000, 1)",
        )
        .unwrap();
        (directory, db)
    }

    /// The steps SQLite takes to place the one message that a change names in `view`, which the
    /// change brings into a list that held the others.
    fn steps_to_place(db: &Db, view: &ListView<Message>, changed: u64) -> i32 {
        const ASKED: [Statement; 4] = [
            Statement::KeywordId,
            Statement::MatchingMessagesAscending,
            Statement::MatchingMessagesHavingAscending,
            Statement::MessagePrecedesAscending,
        ];
        let frame = Framed(Snapshot::begin(db).unwrap());
        let now = frame.messages(view, 5000).unwrap();
        let held: Vec<Id<Message>> = now
            .iter()
            .filter(|each| **each != id(changed))
            .copied()
            .collect();
        for statement in ASKED {
            let _: Counters = db.counters(statement).unwrap();
        }
        let updated = Changes::new(
            BTreeSet::new(),
            BTreeSet::from([id(changed)]),
            BTreeSet::new(),
        )
        .unwrap();
        let Placed::Edit(_, placed) = place(&frame, view, &held, &updated, 1).unwrap() else {
            panic!("one message is placed");
        };
        assert_eq!(placed, now, "the new list is the listing");
        ASKED
            .into_iter()
            .map(|statement| db.counters(statement).unwrap().vm_steps)
            .sum()
    }

    #[test]
    fn placing_never_walks_the_messages_a_filter_leaves_out() {
        let (_directory, db) = one_seen_in_a_thousand();
        let plain = steps_to_place(&db, &list_of(10, None, Direction::Ascending), 1000);
        let filtered = steps_to_place(&db, &list_of(10, Some(seen()), Direction::Ascending), 1000);
        assert!(plain > 0_i32, "placing runs statements");
        assert!(
            filtered <= plain,
            "two rows of two thousand pass the filter: {filtered} steps against {plain}"
        );
        assert!(
            plain < 2000_i32,
            "a comparison reads two rows, so placing costs less than a step a row: {plain}"
        );
    }

    fn inbox() -> MailboxRole {
        MailboxRole::typed("inbox").unwrap()
    }

    /// Writes mailbox `raw` of account `account` with the role inbox, `order` and `name`.
    fn write_inbox(db: &Db, raw: u64, account: u64, order: u64, name: &str) {
        let mailbox = Mailbox::new(MailboxParts {
            id: id(raw),
            account: id(account),
            parent: None,
            name: MailboxName::typed(name).unwrap(),
            role: Some(inbox()),
            sort_order: SortOrder::new(order),
            rights: MailboxRights::empty(),
            subscription: Subscription::Unsubscribed,
        })
        .unwrap();
        let _: Wrote = mailbox::write(db, &mailbox).unwrap();
    }

    #[test]
    fn the_mailbox_of_a_role_is_the_first_in_display_order() {
        let (_directory, db) = filled();
        write_inbox(&db, 10, 1, 2, "a");
        write_inbox(&db, 11, 1, 1, "b");
        let snapshot = Snapshot::begin(&db).unwrap();
        assert_eq!(snapshot.mailbox_of_role(id(1), &inbox()), Ok(Some(id(11))));
    }

    #[test]
    fn the_mailbox_of_a_role_is_the_first_by_name_at_one_sort_order() {
        let (_directory, db) = filled();
        write_inbox(&db, 10, 1, 1, "b");
        write_inbox(&db, 11, 1, 1, "a");
        let snapshot = Snapshot::begin(&db).unwrap();
        assert_eq!(snapshot.mailbox_of_role(id(1), &inbox()), Ok(Some(id(11))));
    }

    #[test]
    fn an_account_without_the_role_has_none() {
        let (_directory, db) = filled();
        let snapshot = Snapshot::begin(&db).unwrap();
        assert_eq!(snapshot.mailbox_of_role(id(1), &inbox()), Ok(None));
    }

    #[test]
    fn another_account_s_mailbox_is_not_found() {
        let (_directory, db) = filled();
        let _: Wrote = account::write(
            &db,
            &Account::new(AccountParts {
                id: id(2),
                name: AccountName::typed("b").unwrap(),
                services: Services::only(Service::MailStore),
            })
            .unwrap(),
        )
        .unwrap();
        write_inbox(&db, 50, 2, 0, "m");
        let snapshot = Snapshot::begin(&db).unwrap();
        assert_eq!(snapshot.mailbox_of_role(id(2), &inbox()), Ok(Some(id(50))));
        assert_eq!(snapshot.mailbox_of_role(id(1), &inbox()), Ok(None));
    }

    #[test]
    fn hot_statements_search_and_never_scan() {
        let (_directory, db) = filled();
        // The state of a store, which gathers no statistics.
        assert_reads_search(&db);
        assert_writes_search(&db);
        // The plans chosen once the planner has the statistics `ANALYZE` makes, as they would
        // be if a later change gathered them.
        db.run_script("ANALYZE").unwrap();
        assert_reads_search(&db);
        assert_writes_search(&db);
    }

    fn assert_reads_search(db: &Db) {
        assert_lists_search(db);
        let snapshot = Snapshot::begin(db).unwrap();
        let one = |raw: u64| id::<Message>(FIRST_MESSAGE.saturating_add(raw));

        assert_no_scan(db, &[Statement::ReadAccount], "get an account", || {
            assert!(snapshot.get::<Account>(id(1)).unwrap().is_some());
        });
        assert_no_scan(db, &[Statement::ReadMailbox], "get a mailbox", || {
            assert!(snapshot.get::<Mailbox>(id(10)).unwrap().is_some());
        });
        assert_no_scan(
            db,
            &[Statement::MailboxOfRole],
            "the mailbox of a role",
            || {
                assert_eq!(snapshot.mailbox_of_role(id(1), &inbox()), Ok(None));
            },
        );
        assert_no_scan(db, &[Statement::ReadThread], "get a thread", || {
            assert!(snapshot.get::<Thread>(id(20)).unwrap().is_some());
        });
        assert_no_scan(db, &[Statement::ReadIdentity], "get an identity", || {
            assert!(snapshot.get::<Identity>(id(40)).unwrap().is_some());
        });
        assert_no_scan(
            db,
            &[
                Statement::ReadMessage,
                Statement::MessageMailboxes,
                Statement::MessageKeywords,
            ],
            "get a message",
            || {
                for raw in [0, 1, 2] {
                    assert!(snapshot.get(one(raw)).unwrap().is_some());
                }
            },
        );
        let many = IdList::new((0..512).map(one).collect()).unwrap();
        assert_no_scan(
            db,
            &[
                Statement::ReadMessages,
                Statement::MessageMailboxes,
                Statement::MessageKeywords,
            ],
            "get 512 messages",
            || {
                let answers = snapshot.get_many(&many).unwrap();
                assert!(answers.iter().all(|answer| matches!(answer, Ok(Some(_)))));
            },
        );
        let reference = ServerRef::<Message>::from_bytes(b"ref1500").unwrap();
        assert_no_scan(db, &[Statement::FindMessageId], "id_of", || {
            assert_eq!(snapshot.id_of(id(1), &reference), Ok(Some(id(1500))));
        });
        assert_no_scan(db, &[Statement::MessageServerRef], "server_ref_of", || {
            assert_eq!(
                snapshot.server_ref_of(id::<Message>(1500)),
                Ok(Some(reference.clone()))
            );
        });
        let key = CursorKey::new(
            id(1),
            Service::MailStore,
            CursorScope::from_bytes(b"Mailbox").unwrap(),
        );
        assert_no_scan(db, &[Statement::ReadCursor], "cursor", || {
            assert!(snapshot.cursor(&key).unwrap().is_some());
        });
        let filter =
            |keyword| AggregateDefinition::MessageCount(MessageFilter::new(id(10), keyword));
        assert_no_scan(
            db,
            &[Statement::ReadMailboxCount, Statement::ReadKeywordCount],
            "the counts a view reads",
            || {
                let seen = KeywordCondition::Has(Keyword::typed("$seen").unwrap());
                assert!(count::read(db, &filter(None)).unwrap().get() > 0);
                assert!(count::read(db, &filter(Some(seen))).unwrap().get() > 0);
            },
        );
        assert_no_scan(
            db,
            &[Statement::MessageIds],
            "a page of identifiers",
            || {
                assert_eq!(
                    snapshot.ids::<Message>(Some(one(99)), 50).unwrap().len(),
                    50
                );
            },
        );
    }

    fn assert_writes_search(db: &Db) {
        // What a put and an assignment ask before they write: a put of each kind of entity,
        // written again unchanged, and an assignment of references known and new.
        let account = Account::new(AccountParts {
            id: id(1),
            name: AccountName::typed("a").unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap();
        let batch = Batch::new(
            vec![
                Operation::PutAccount(account),
                Operation::PutMailbox(mailbox_of(10)),
                Operation::PutThread(Thread::new(ThreadParts {
                    id: id(20),
                    account: id(1),
                })),
                Operation::PutMessage(Box::new(message_of(FIRST_MESSAGE + 7))),
                Operation::PutIdentity(identity_of()),
            ],
            Vec::new(),
        )
        .unwrap();
        assert_no_scan(
            db,
            &[
                Statement::AccountAssigned,
                Statement::MailboxIdAccount,
                Statement::ThreadIdAccount,
                Statement::MessageIdAccount,
                Statement::IdentityIdAccount,
            ],
            "the lookups of a put",
            || {
                drop(apply::commit(db, &batch).unwrap());
            },
        );
        // A message filed in a mailbox that has no counts yet, and out again: the second time
        // each count is one, so each statement that lowers or deletes one runs.
        let filing = Filing {
            mailboxes: BTreeSet::from([14]),
            keywords: BTreeSet::from(["$seen".to_owned()]),
        };
        let nothing = Filing {
            mailboxes: BTreeSet::new(),
            keywords: BTreeSet::new(),
        };
        assert_no_scan(
            db,
            &[
                Statement::RaiseMailboxCount,
                Statement::LowerMailboxCount,
                Statement::DeleteMailboxCount,
                Statement::RaiseKeywordCount,
                Statement::LowerKeywordCount,
                Statement::DeleteKeywordCount,
            ],
            "the counts a write keeps",
            || {
                for (before, after) in [
                    (&nothing, &filing),
                    (&nothing, &filing),
                    (&filing, &nothing),
                    (&filing, &nothing),
                ] {
                    db.write_transaction(|| count::keep(db, before, after))
                        .unwrap();
                }
            },
        );
        let references = AssignList::<Message>::new(vec![
            ServerRef::from_bytes(b"ref1999").unwrap(),
            ServerRef::from_bytes(b"new").unwrap(),
        ])
        .unwrap()
        .octets();
        assert_no_scan(
            db,
            &[Statement::AccountAssigned, Statement::FindMessageId],
            "the lookups of an assignment",
            || {
                drop(assign::assign(db, SyncedKind::Message, 1, &references).unwrap());
            },
        );
    }

    #[cfg(feature = "testing")]
    #[test]
    fn the_counts_check_lists_each_count_that_is_not_real() {
        // The reader's place is a shuttle primitive, which only a shuttle run can take.
        shuttle::check_random(
            || {
                let (directory, db) = filled();
                let path = directory.path().join("zganda.sqlite3");
                let open = Arc::new(AtomicUsize::new(0));
                let reader = Reader::open(&path, Place::take(&open).unwrap()).unwrap();
                assert_eq!(counts_check(&reader), vec![], "counts the writes kept");
                db.run_script(
                    "UPDATE mailbox_count SET messages = messages + 1
                         WHERE mailbox = 10 AND keyword = 0;
                     DELETE FROM mailbox_count WHERE mailbox = 11 AND keyword = 0;
                     INSERT INTO mailbox_count (mailbox, keyword, messages) VALUES (12, 77, 3)",
                )
                .unwrap();
                let mut faults = counts_check(&reader);
                faults.sort_unstable();
                // The fixture files 500 messages in each of mailboxes 10 and 11.
                assert_eq!(
                    faults,
                    vec![(10, 0, 501, 500), (11, 0, 0, 500), (12, 77, 3, 0)],
                    "a count too high, a count missing and a count nothing gives"
                );
            },
            1,
        );
    }

    #[test]
    fn places_are_taken_up_to_the_most_and_given_back() {
        shuttle::check_random(
            || {
                let open = Arc::new(AtomicUsize::new(0));
                let taken: Vec<Place> = core::iter::repeat_with(|| Place::take(&open).unwrap())
                    .take(READERS_MOST)
                    .collect();
                assert!(Place::take(&open).is_none(), "every place is taken");
                drop(taken);
                assert_eq!(open.load(Ordering::Acquire), 0, "every place is given back");
                assert!(Place::take(&open).is_some(), "a place is free again");
            },
            1,
        );
    }
}
