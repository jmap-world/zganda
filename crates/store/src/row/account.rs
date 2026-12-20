// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An account's row.

use zganda_domain::entity::{Account, AccountParts};
use zganda_domain::id::Id;
use zganda_domain::text::AccountName;

use super::code::{id_column, services_bits, services_of};
use super::{Wrote, insert_or_update, never_assigned, readable};
use crate::db::statement::Statement;
use crate::db::{Db, Row, Value};
use crate::error::StoreError;

/// Writes `account` to its row.
///
/// # Errors
///
/// `BatchRefused` for an identifier SQLite cannot hold; `Database` when SQLite fails, with
/// class `Constraint` when the identifier was never assigned.
pub(crate) fn write(db: &Db, account: &Account) -> Result<Wrote, StoreError> {
    let id = id_column(account.id()).ok_or_else(never_assigned)?;
    insert_or_update(
        db,
        Statement::InsertAccount,
        Statement::UpdateAccount,
        &[
            Value::Integer(id),
            Value::Text(account.name().as_str()),
            Value::Integer(services_bits(account.services())),
        ],
    )
}

/// Deletes the row of account `id`, and says whether there was one.
///
/// # Errors
///
/// `Database` when SQLite fails.
pub(crate) fn delete(db: &Db, id: Id<Account>) -> Result<bool, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(false);
    };
    Ok(db.execute(Statement::DeleteAccount, &[Value::Integer(column)])? > 0)
}

/// The account `id`, or none when it has no row.
///
/// # Errors
///
/// `Unreadable` when the row is not a valid account; `Database` when SQLite fails.
pub(crate) fn read(db: &Db, id: Id<Account>) -> Result<Option<Account>, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(None);
    };
    db.query_row(Statement::ReadAccount, &[Value::Integer(column)], |row| {
        entity(id, row)
    })
}

/// The accounts of `ids`, in their order, one answer for each.
///
/// # Errors
///
/// `Database` when SQLite fails as a whole; an unreadable row is that account's answer.
pub(crate) fn read_many(
    db: &Db,
    ids: &[Id<Account>],
) -> Result<Vec<Result<Option<Account>, StoreError>>, StoreError> {
    super::read_many(
        db,
        Statement::ReadAccounts,
        2,
        ids,
        entity,
        |_id, account| Ok(account),
    )
}

/// The account `id` that a row read by `ReadAccount` or `ReadAccounts` holds.
fn entity(id: Id<Account>, row: &Row<'_>) -> Result<Account, StoreError> {
    let account = name_of(row.text(0)?)
        .zip(services_of(row.integer(1)?))
        .and_then(|(name, services)| Account::new(AccountParts { id, name, services }).ok());
    readable(id, account)
}

/// The name of stored text, when the domain keeps that text as it is.
fn name_of(text: &str) -> Option<AccountName> {
    let name = AccountName::received(text).ok()?.into_value();
    (name.as_str() == text).then_some(name)
}

#[cfg(test)]
mod tests {
    use zganda_domain::service::{Service, Services};

    use super::*;
    use crate::row::fixture::{database, id, past_sql};

    fn smallest() -> Account {
        Account::new(AccountParts {
            id: id(1),
            name: AccountName::typed("a").unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap()
    }

    fn fullest() -> Account {
        Account::new(AccountParts {
            id: id(1),
            name: AccountName::typed("حساب 账户").unwrap(),
            services: Services::all(),
        })
        .unwrap()
    }

    #[test]
    fn an_account_round_trips() {
        for sample in [smallest(), fullest()] {
            let (_directory, db) = database();
            assert_eq!(write(&db, &sample), Ok(Wrote::Created), "a new row");
            assert_eq!(
                read(&db, sample.id()),
                Ok(Some(sample.clone())),
                "read back"
            );
            assert_eq!(write(&db, &sample), Ok(Wrote::Unchanged), "written again");

            let changes = [
                AccountParts {
                    name: AccountName::typed("another").unwrap(),
                    ..parts(&sample)
                },
                AccountParts {
                    services: Services::only(Service::Submission),
                    ..parts(&sample)
                },
            ];
            for change in changes {
                let other = Account::new(change).unwrap();
                assert_eq!(write(&db, &other), Ok(Wrote::Updated), "one field changed");
                assert_eq!(read(&db, other.id()), Ok(Some(other)), "the change is kept");
                assert_eq!(write(&db, &sample), Ok(Wrote::Updated), "changed back");
            }

            assert_eq!(delete(&db, sample.id()), Ok(true), "the row is deleted");
            assert_eq!(delete(&db, sample.id()), Ok(false), "no row is left");
            assert_eq!(read(&db, sample.id()), Ok(None), "absent");
        }
    }

    fn parts(account: &Account) -> AccountParts {
        AccountParts {
            id: account.id(),
            name: account.name().clone(),
            services: account.services(),
        }
    }

    #[test]
    fn an_identifier_past_sql_is_never_assigned_and_absent() {
        let (_directory, db) = database();
        let account = Account::new(AccountParts {
            id: past_sql(),
            ..parts(&smallest())
        })
        .unwrap();
        assert_eq!(write(&db, &account), Err(never_assigned()), "refused");
        assert_eq!(read(&db, past_sql()), Ok(None), "absent");
        assert_eq!(delete(&db, past_sql()), Ok(false), "nothing to delete");
    }

    #[test]
    fn a_damaged_row_is_unreadable() {
        let (_directory, db) = database();
        let _: Wrote = write(&db, &smallest()).unwrap();
        db.run_script("UPDATE account SET name = hex(zeroblob(1000)) WHERE id = 1")
            .unwrap();
        assert_eq!(
            read(&db, id(1)),
            Err(StoreError::Unreadable {
                kind: zganda_domain::kind::Kind::Account,
                id: 1
            }),
            "a name of 2,000 octets"
        );
    }
}
