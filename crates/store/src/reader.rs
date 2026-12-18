// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Reading committed states. Each reader owns a read-only connection, and every read happens
//! inside a snapshot: a read transaction that lasts one call's work.
//!
//! A reader never holds a transaction between calls. While a read transaction is open, SQLite
//! cannot copy the log past the commit that transaction sees, so a reader left open would let
//! the log grow without bound. A snapshot borrows its reader, so it cannot outlive the call
//! that took it, and dropping it ends the transaction.

use std::path::Path;

use zganda_domain::cursor::{Cursor, CursorKey};
use zganda_domain::entity::Account;
use zganda_domain::id::Id;
use zganda_domain::server_ref::ServerRef;

use crate::batch::BatchError;
use crate::bounds::{PAGE_MOST, READ_MOST, READERS_MOST};
use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::{DatabaseClass, StoreError};
use crate::kinds::{__private, Stored, Synced, page_statement, reference_statements, synced_kind};
use crate::row::code::{id_column, id_of};
use crate::row::cursor;
use crate::seq::{Seq, last_seq};
use crate::sync::Arc;
use crate::sync::atomic::{AtomicUsize, Ordering};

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
        // The cap is far below `i64::MAX`, so the conversion holds.
        let limit = i64::try_from(usize::from(most).min(PAGE_MOST)).unwrap_or(0);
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

impl Drop for Snapshot<'_> {
    fn drop(&mut self) {
        end(self.db);
    }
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
    use zganda_domain::entity::{Mailbox, MailboxParts, Subscription};
    use zganda_domain::kind::Kind;
    use zganda_domain::mailbox_right::MailboxRights;
    use zganda_domain::number::SortOrder;
    use zganda_domain::text::MailboxName;

    use super::*;
    use crate::row::fixture::{database, id};
    use crate::row::{Wrote, mailbox};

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
