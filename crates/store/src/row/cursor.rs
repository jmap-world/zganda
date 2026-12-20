// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The row of a cursor: the state a server last reported for an account, a service and a scope.

use zganda_domain::cursor::{Cursor, CursorKey};

use super::code::{id_column, service_code};
use super::never_assigned;
use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::{DatabaseClass, StoreError};

/// Writes `cursor` as the cursor of `key`, replacing the one there.
///
/// # Errors
///
/// `BatchRefused` for an account identifier SQLite cannot hold; `Database` when SQLite fails.
pub(crate) fn write(db: &Db, key: &CursorKey, cursor: &Cursor) -> Result<(), StoreError> {
    let account = id_column(key.account()).ok_or_else(never_assigned)?;
    let _: usize = db.execute(
        Statement::WriteCursor,
        &[
            Value::Integer(account),
            Value::Integer(service_code(key.service())),
            Value::Blob(key.scope().as_bytes()),
            Value::Blob(cursor.as_bytes()),
        ],
    )?;
    Ok(())
}

/// The cursor of `key`, or none when there is none.
///
/// # Errors
///
/// `Database` when SQLite fails, with class `Corrupt` when the stored value is not a cursor,
/// which only a file changed by another program holds.
pub(crate) fn read(db: &Db, key: &CursorKey) -> Result<Option<Cursor>, StoreError> {
    let Some(account) = id_column(key.account()) else {
        return Ok(None);
    };
    db.query_row(
        Statement::ReadCursor,
        &[
            Value::Integer(account),
            Value::Integer(service_code(key.service())),
            Value::Blob(key.scope().as_bytes()),
        ],
        |row| {
            Cursor::from_bytes(row.blob(0)?).map_err(|_refused| StoreError::Database {
                class: DatabaseClass::Corrupt,
                code: 0_i32,
            })
        },
    )
}

#[cfg(test)]
mod tests {
    use zganda_domain::cursor::CursorScope;
    use zganda_domain::service::Service;

    use super::*;
    use crate::row::fixture::{database, id, past_sql};

    fn key(service: Service, scope: &[u8]) -> CursorKey {
        CursorKey::new(id(1), service, CursorScope::from_bytes(scope).unwrap())
    }

    #[test]
    fn a_cursor_is_written_replaced_and_read() {
        let (_directory, db) = database();
        let mail = key(Service::MailStore, b"Email");
        let first = Cursor::from_bytes(b"state-1").unwrap();
        let second = Cursor::from_bytes(&[0, 0xFF, 7]).unwrap();
        assert_eq!(read(&db, &mail), Ok(None), "none yet");
        write(&db, &mail, &first).unwrap();
        assert_eq!(read(&db, &mail), Ok(Some(first)), "read back");
        write(&db, &mail, &second).unwrap();
        assert_eq!(read(&db, &mail), Ok(Some(second)), "replaced");
        for other in [
            key(Service::Submission, b"Email"),
            key(Service::MailStore, b"Mailbox"),
        ] {
            assert_eq!(
                read(&db, &other),
                Ok(None),
                "another key has its own cursor"
            );
        }
    }

    #[test]
    fn an_account_past_sql_is_never_assigned_and_absent() {
        let (_directory, db) = database();
        let far = CursorKey::new(
            past_sql(),
            Service::MailStore,
            CursorScope::from_bytes(b"Email").unwrap(),
        );
        let cursor = Cursor::from_bytes(b"state").unwrap();
        assert_eq!(write(&db, &far, &cursor), Err(never_assigned()), "refused");
        assert_eq!(read(&db, &far), Ok(None), "absent");
    }
}
