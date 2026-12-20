// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A mailbox's row.

use zganda_domain::entity::{Mailbox, MailboxParts};
use zganda_domain::id::Id;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_domain::number::SortOrder;
use zganda_domain::text::MailboxName;

use super::code::{
    id_column, id_of, ordered_column, ordered_of, rights_bits, rights_of, subscription_code,
    subscription_of,
};
use super::{Wrote, insert_or_update, never_assigned, readable};
use crate::db::statement::Statement;
use crate::db::{Db, Row, Value};
use crate::error::StoreError;

/// Writes `mailbox` to its row.
///
/// # Errors
///
/// `BatchRefused` for an identifier SQLite cannot hold; `Database` when SQLite fails, with
/// class `Constraint` when the mailbox's own identifier was never assigned or is another
/// account's.
pub(crate) fn write(db: &Db, mailbox: &Mailbox) -> Result<Wrote, StoreError> {
    let id = id_column(mailbox.id()).ok_or_else(never_assigned)?;
    let account = id_column(mailbox.account()).ok_or_else(never_assigned)?;
    let parent = match mailbox.parent() {
        Some(parent) => Value::Integer(id_column(parent).ok_or_else(never_assigned)?),
        None => Value::Null,
    };
    insert_or_update(
        db,
        Statement::InsertMailbox,
        Statement::UpdateMailbox,
        &[
            Value::Integer(id),
            Value::Integer(account),
            parent,
            Value::Text(mailbox.name().as_str()),
            mailbox
                .role()
                .map_or(Value::Null, |role| Value::Text(role.as_str())),
            Value::Integer(ordered_column(mailbox.sort_order().get())),
            Value::Integer(rights_bits(mailbox.rights())),
            Value::Integer(subscription_code(mailbox.subscription())),
        ],
    )
}

/// Deletes the row of mailbox `id`, and says whether there was one.
///
/// # Errors
///
/// `Database` when SQLite fails.
pub(crate) fn delete(db: &Db, id: Id<Mailbox>) -> Result<bool, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(false);
    };
    Ok(db.execute(Statement::DeleteMailbox, &[Value::Integer(column)])? > 0)
}

/// The mailbox `id`, or none when it has no row.
///
/// # Errors
///
/// `Unreadable` when the row is not a valid mailbox; `Database` when SQLite fails.
pub(crate) fn read(db: &Db, id: Id<Mailbox>) -> Result<Option<Mailbox>, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(None);
    };
    db.query_row(Statement::ReadMailbox, &[Value::Integer(column)], |row| {
        entity(id, row)
    })
}

/// The mailboxes of `ids`, in their order, one answer for each.
///
/// # Errors
///
/// `Database` when SQLite fails as a whole; an unreadable row is that mailbox's answer.
pub(crate) fn read_many(
    db: &Db,
    ids: &[Id<Mailbox>],
) -> Result<Vec<Result<Option<Mailbox>, StoreError>>, StoreError> {
    super::read_many(
        db,
        Statement::ReadMailboxes,
        7,
        ids,
        entity,
        |_id, mailbox| Ok(mailbox),
    )
}

/// The mailbox `id` that a row read by `ReadMailbox` or `ReadMailboxes` holds.
fn entity(id: Id<Mailbox>, row: &Row<'_>) -> Result<Mailbox, StoreError> {
    let mailbox = parts(id, row)?.and_then(|parts| Mailbox::new(parts).ok());
    readable(id, mailbox)
}

/// The parts of a mailbox's row, or none when a column holds what the domain refuses.
fn parts(id: Id<Mailbox>, row: &Row<'_>) -> Result<Option<MailboxParts>, StoreError> {
    let Some(account) = id_of(row.integer(0)?) else {
        return Ok(None);
    };
    let parent = match row.optional_integer(1)? {
        Some(column) => {
            let Some(parent) = id_of(column) else {
                return Ok(None);
            };
            Some(parent)
        }
        None => None,
    };
    let Some(name) = name_of(row.text(2)?) else {
        return Ok(None);
    };
    let role = match row.optional_text(3)? {
        Some(text) => {
            let Some(role) = role_of(text) else {
                return Ok(None);
            };
            Some(role)
        }
        None => None,
    };
    let sort_order = SortOrder::new(ordered_of(row.integer(4)?));
    let Some(rights) = rights_of(row.integer(5)?) else {
        return Ok(None);
    };
    let Some(subscription) = subscription_of(row.integer(6)?) else {
        return Ok(None);
    };
    Ok(Some(MailboxParts {
        id,
        account,
        parent,
        name,
        role,
        sort_order,
        rights,
        subscription,
    }))
}

/// The name of stored text, when the domain keeps that text as it is.
fn name_of(text: &str) -> Option<MailboxName> {
    let name = MailboxName::received(text).ok()?.into_value();
    (name.as_str() == text).then_some(name)
}

/// The role of stored text, when the domain reads it as that text.
fn role_of(text: &str) -> Option<MailboxRole> {
    let role = MailboxRole::received(text).ok()?.into_value();
    (role.as_str() == text).then_some(role)
}

#[cfg(test)]
mod tests {
    use zganda_domain::entity::Subscription;
    use zganda_domain::kind::Kind;
    use zganda_domain::mailbox_right::{MailboxRight, MailboxRights};

    use super::*;
    use crate::row::fixture::{database, id, is_constraint, past_sql};

    fn smallest() -> Mailbox {
        Mailbox::new(MailboxParts {
            id: id(10),
            account: id(1),
            parent: None,
            name: MailboxName::typed("a").unwrap(),
            role: None,
            sort_order: SortOrder::new(0),
            rights: MailboxRights::empty(),
            subscription: Subscription::Unsubscribed,
        })
        .unwrap()
    }

    fn fullest() -> Mailbox {
        Mailbox::new(MailboxParts {
            id: id(10),
            account: id(1),
            parent: Some(id(11)),
            name: MailboxName::typed("صندوق 邮箱").unwrap(),
            role: Some(MailboxRole::typed("inbox").unwrap()),
            sort_order: SortOrder::new(u64::MAX),
            rights: MailboxRights::all(),
            subscription: Subscription::Subscribed,
        })
        .unwrap()
    }

    fn parts_of(mailbox: &Mailbox) -> MailboxParts {
        MailboxParts {
            id: mailbox.id(),
            account: mailbox.account(),
            parent: mailbox.parent(),
            name: mailbox.name().clone(),
            role: mailbox.role().cloned(),
            sort_order: mailbox.sort_order(),
            rights: mailbox.rights(),
            subscription: mailbox.subscription(),
        }
    }

    #[test]
    fn a_mailbox_round_trips() {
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
                MailboxParts {
                    parent: if base.parent.is_some() {
                        None
                    } else {
                        Some(id(12))
                    },
                    ..base.clone()
                },
                MailboxParts {
                    name: MailboxName::typed("another").unwrap(),
                    ..base.clone()
                },
                MailboxParts {
                    role: if base.role.is_some() {
                        None
                    } else {
                        Some(MailboxRole::typed("x-custom").unwrap())
                    },
                    ..base.clone()
                },
                MailboxParts {
                    sort_order: SortOrder::new(7),
                    ..base.clone()
                },
                MailboxParts {
                    rights: MailboxRights::only(MailboxRight::MaySubmit),
                    ..base.clone()
                },
                MailboxParts {
                    subscription: match base.subscription {
                        Subscription::Subscribed => Subscription::Unsubscribed,
                        Subscription::Unsubscribed => Subscription::Subscribed,
                    },
                    ..base
                },
            ];
            for change in changes {
                let other = Mailbox::new(change).unwrap();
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
        let moved = Mailbox::new(MailboxParts {
            account: id(2),
            ..parts_of(&smallest())
        })
        .unwrap();
        assert!(
            is_constraint(&write(&db, &moved)),
            "mailbox 10 is account 1's"
        );
        let _: Wrote = write(&db, &smallest()).unwrap();
        assert!(
            is_constraint(&write(&db, &moved)),
            "a row cannot move to another account"
        );
    }

    #[test]
    fn an_identifier_past_sql_is_never_assigned_and_absent() {
        let (_directory, db) = database();
        for refused in [
            MailboxParts {
                id: past_sql(),
                ..parts_of(&smallest())
            },
            MailboxParts {
                parent: Some(past_sql()),
                ..parts_of(&smallest())
            },
        ] {
            let mailbox = Mailbox::new(refused).unwrap();
            assert_eq!(write(&db, &mailbox), Err(never_assigned()), "refused");
        }
        assert_eq!(read(&db, past_sql()), Ok(None), "absent");
        assert_eq!(delete(&db, past_sql()), Ok(false), "nothing to delete");
    }

    #[test]
    fn a_damaged_row_is_unreadable() {
        let (_directory, db) = database();
        let _: Wrote = write(&db, &smallest()).unwrap();
        db.run_script("UPDATE mailbox SET role = hex(zeroblob(150)) WHERE id = 10")
            .unwrap();
        assert_eq!(
            read(&db, id(10)),
            Err(StoreError::Unreadable {
                kind: Kind::Mailbox,
                id: 10
            }),
            "a role of 300 octets"
        );
    }
}
