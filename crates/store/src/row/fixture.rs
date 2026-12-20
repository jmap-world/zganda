// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the row modules' tests share: a new database whose identifier tables hold the
//! identifiers the samples use, and the samples' parts.

use std::fs::File;

use tempfile::TempDir;
use zganda_domain::address::EmailAddress;
use zganda_domain::entity::{
    Correspondent, CorrespondentAddress, Correspondents, MessageIdList, MessageIdValue,
};
use zganda_domain::id::Id;
use zganda_domain::text::DisplayName;

use crate::db::Db;
use crate::error::{DatabaseClass, StoreError};

/// The identifiers assigned in a new fixture database: accounts 1 and 2; in account 1,
/// mailboxes 10 to 12, threads 20 and 21, message 30 and identity 40; in account 2, mailbox 50.
const IDENTIFIERS: &str = "
    INSERT INTO id_account (id) VALUES (1), (2);
    INSERT INTO id_mailbox (id, account) VALUES (10, 1), (11, 1), (12, 1), (50, 2);
    INSERT INTO id_thread (id, account) VALUES (20, 1), (21, 1);
    INSERT INTO id_message (id, account) VALUES (30, 1);
    INSERT INTO id_identity (id, account) VALUES (40, 1);
";

/// A new database made from the schema, with the fixture's identifiers assigned.
pub(crate) fn database() -> (TempDir, Db) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("zganda.sqlite3");
    drop(File::create(&path).unwrap());
    let db = Db::open_writer(&path).unwrap();
    // Nothing here tests what survives a power failure, and a flush costs milliseconds that
    // every other test that flushes waits for, so nothing the fixture writes waits for the disk.
    db.run_script(
        "PRAGMA synchronous = OFF; PRAGMA fullfsync = OFF; PRAGMA checkpoint_fullfsync = OFF",
    )
    .unwrap();
    db.set_file_settings().unwrap();
    db.run_script(include_str!("../schema.sql")).unwrap();
    db.run_script(IDENTIFIERS).unwrap();
    (directory, db)
}

/// The identifier `raw`.
pub(crate) fn id<K>(raw: u64) -> Id<K> {
    Id::from_raw(raw).unwrap()
}

/// The largest identifier, which SQLite cannot hold.
pub(crate) fn past_sql<K>() -> Id<K> {
    id(u64::MAX)
}

/// Whether `result` is a refusal by one of the schema's constraints.
pub(crate) const fn is_constraint<T>(result: &Result<T, StoreError>) -> bool {
    matches!(
        *result,
        Err(StoreError::Database {
            class: DatabaseClass::Constraint,
            code: _,
        })
    )
}

/// Two correspondents, with names in Arabic and Han.
pub(crate) fn two_correspondents() -> Correspondents {
    Correspondents::new(vec![
        Correspondent::new(
            Some(DisplayName::typed("سارا").unwrap()),
            CorrespondentAddress::Valid(EmailAddress::typed("sara@example.com").unwrap()),
        ),
        Correspondent::new(
            Some(DisplayName::typed("李明").unwrap()),
            CorrespondentAddress::Valid(EmailAddress::typed("li@example.org").unwrap()),
        ),
    ])
    .unwrap()
}

/// One correspondent.
pub(crate) fn one_correspondent() -> Correspondents {
    Correspondents::new(vec![Correspondent::new(
        None,
        CorrespondentAddress::Valid(EmailAddress::typed("one@example.com").unwrap()),
    )])
    .unwrap()
}

/// Two message identifiers.
pub(crate) fn two_message_ids() -> MessageIdList {
    MessageIdList::new(vec![
        MessageIdValue::new("first@example.com").unwrap(),
        MessageIdValue::new("second@example.com").unwrap(),
    ])
    .unwrap()
}
