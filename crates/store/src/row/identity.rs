// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An identity's row.

use zganda_domain::entity::{Identity, IdentityParts};
use zganda_domain::id::Id;

use super::code::{id_column, id_of, removal_code, removal_of};
use super::json::{
    decode_correspondents, display_name_of, email_address_of, encode_correspondents,
};
use super::{Wrote, insert_or_update, never_assigned, readable};
use crate::db::statement::Statement;
use crate::db::{Db, Row, Value};
use crate::error::StoreError;

/// Writes `identity` to its row.
///
/// # Errors
///
/// `BatchRefused` for an identifier SQLite cannot hold; `Database` when SQLite fails, with
/// class `Constraint` when the identifier was never assigned or is another account's.
pub(crate) fn write(db: &Db, identity: &Identity) -> Result<Wrote, StoreError> {
    let id = id_column(identity.id()).ok_or_else(never_assigned)?;
    let account = id_column(identity.account()).ok_or_else(never_assigned)?;
    let address = identity.address().to_text();
    let reply_to = encode_correspondents(identity.reply_to());
    let bcc = encode_correspondents(identity.bcc());
    insert_or_update(
        db,
        Statement::InsertIdentity,
        Statement::UpdateIdentity,
        &[
            Value::Integer(id),
            Value::Integer(account),
            identity
                .name()
                .map_or(Value::Null, |name| Value::Text(name.as_str())),
            Value::Text(&address),
            Value::Text(&reply_to),
            Value::Text(&bcc),
            Value::Integer(removal_code(identity.removal())),
        ],
    )
}

/// Deletes the row of identity `id`, and says whether there was one.
///
/// # Errors
///
/// `Database` when SQLite fails.
pub(crate) fn delete(db: &Db, id: Id<Identity>) -> Result<bool, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(false);
    };
    Ok(db.execute(Statement::DeleteIdentity, &[Value::Integer(column)])? > 0)
}

/// The identity `id`, or none when it has no row.
///
/// # Errors
///
/// `Unreadable` when the row is not a valid identity; `Database` when SQLite fails.
pub(crate) fn read(db: &Db, id: Id<Identity>) -> Result<Option<Identity>, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(None);
    };
    db.query_row(Statement::ReadIdentity, &[Value::Integer(column)], |row| {
        entity(id, row)
    })
}

/// The identities of `ids`, in their order, one answer for each.
///
/// # Errors
///
/// `Database` when SQLite fails as a whole; an unreadable row is that identity's answer.
pub(crate) fn read_many(
    db: &Db,
    ids: &[Id<Identity>],
) -> Result<Vec<Result<Option<Identity>, StoreError>>, StoreError> {
    super::read_many(
        db,
        Statement::ReadIdentities,
        6,
        ids,
        entity,
        |_id, identity| Ok(identity),
    )
}

/// The identity `id` that a row read by `ReadIdentity` or `ReadIdentities` holds.
fn entity(id: Id<Identity>, row: &Row<'_>) -> Result<Identity, StoreError> {
    readable(id, parts(id, row)?.map(Identity::new))
}

/// The parts of an identity's row, or none when a column holds what the domain refuses.
fn parts(id: Id<Identity>, row: &Row<'_>) -> Result<Option<IdentityParts>, StoreError> {
    let Some(account) = id_of(row.integer(0)?) else {
        return Ok(None);
    };
    let name = match row.optional_text(1)? {
        Some(text) => {
            let Some(name) = display_name_of(text) else {
                return Ok(None);
            };
            Some(name)
        }
        None => None,
    };
    let Some(address) = email_address_of(row.text(2)?) else {
        return Ok(None);
    };
    let Some(reply_to) = decode_correspondents(row.text(3)?) else {
        return Ok(None);
    };
    let Some(bcc) = decode_correspondents(row.text(4)?) else {
        return Ok(None);
    };
    let Some(removal) = removal_of(row.integer(5)?) else {
        return Ok(None);
    };
    Ok(Some(IdentityParts {
        id,
        account,
        name,
        address,
        reply_to,
        bcc,
        removal,
    }))
}

#[cfg(test)]
mod tests {
    use zganda_domain::address::EmailAddress;
    use zganda_domain::entity::{Correspondents, Removal};
    use zganda_domain::kind::Kind;
    use zganda_domain::text::DisplayName;

    use super::*;
    use crate::row::fixture::{
        database, id, is_constraint, one_correspondent, past_sql, two_correspondents,
    };

    fn smallest() -> Identity {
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

    fn fullest() -> Identity {
        Identity::new(IdentityParts {
            id: id(40),
            account: id(1),
            name: Some(DisplayName::typed("هویت 身份").unwrap()),
            address: EmailAddress::typed("我@例子.example").unwrap(),
            reply_to: two_correspondents(),
            bcc: two_correspondents(),
            removal: Removal::Allowed,
        })
    }

    fn parts_of(identity: &Identity) -> IdentityParts {
        IdentityParts {
            id: identity.id(),
            account: identity.account(),
            name: identity.name().cloned(),
            address: identity.address().clone(),
            reply_to: identity.reply_to().clone(),
            bcc: identity.bcc().clone(),
            removal: identity.removal(),
        }
    }

    #[test]
    fn an_identity_round_trips() {
        for sample in [smallest(), fullest()] {
            let (_directory, db) = database();
            assert_eq!(write(&db, &sample), Ok(Wrote::Created), "a new row");
            assert_eq!(
                read(&db, sample.id()),
                Ok(Some(sample.clone())),
                "read back"
            );
            assert_eq!(write(&db, &sample), Ok(Wrote::Unchanged), "written again");

            let base = parts_of(&sample);
            let changes = [
                IdentityParts {
                    name: if base.name.is_some() {
                        None
                    } else {
                        Some(DisplayName::typed("name").unwrap())
                    },
                    ..base.clone()
                },
                IdentityParts {
                    address: EmailAddress::typed("other@example.net").unwrap(),
                    ..base.clone()
                },
                IdentityParts {
                    reply_to: one_correspondent(),
                    ..base.clone()
                },
                IdentityParts {
                    bcc: one_correspondent(),
                    ..base.clone()
                },
                IdentityParts {
                    removal: match base.removal {
                        Removal::Allowed => Removal::Refused,
                        Removal::Refused => Removal::Allowed,
                    },
                    ..base
                },
            ];
            for change in changes {
                let other = Identity::new(change);
                assert_eq!(write(&db, &other), Ok(Wrote::Updated), "one field changed");
                assert_eq!(read(&db, other.id()), Ok(Some(other)), "the change is kept");
                assert_eq!(write(&db, &sample), Ok(Wrote::Updated), "changed back");
            }

            assert_eq!(delete(&db, sample.id()), Ok(true), "the row is deleted");
            assert_eq!(delete(&db, sample.id()), Ok(false), "no row is left");
            assert_eq!(read(&db, sample.id()), Ok(None), "absent");
        }
    }

    #[test]
    fn another_accounts_identifier_is_refused() {
        let (_directory, db) = database();
        let moved = Identity::new(IdentityParts {
            account: id(2),
            ..parts_of(&smallest())
        });
        assert!(
            is_constraint(&write(&db, &moved)),
            "identity 40 is account 1's"
        );
    }

    #[test]
    fn an_identifier_past_sql_is_never_assigned_and_absent() {
        let (_directory, db) = database();
        let identity = Identity::new(IdentityParts {
            id: past_sql(),
            ..parts_of(&smallest())
        });
        assert_eq!(write(&db, &identity), Err(never_assigned()), "refused");
        assert_eq!(read(&db, past_sql()), Ok(None), "absent");
        assert_eq!(delete(&db, past_sql()), Ok(false), "nothing to delete");
    }

    #[test]
    fn a_damaged_row_is_unreadable() {
        let (_directory, db) = database();
        let _: Wrote = write(&db, &smallest()).unwrap();
        db.run_script(r#"UPDATE identity SET reply_to = '{"x":1}' WHERE id = 40"#)
            .unwrap();
        assert_eq!(
            read(&db, id(40)),
            Err(StoreError::Unreadable {
                kind: Kind::Identity,
                id: 40
            }),
            "a list of correspondents that is no list"
        );
    }
}
