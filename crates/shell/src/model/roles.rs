// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The roles of a message row: the numbers Qt asks `data` for, the names QML delegates read them
//! under, and each role's value for a message or a placeholder.
//!
//! A role's value has one Qt type whether the row is loaded or not, so that a delegate's
//! `required property` never meets a value of another type.

use cxx_qt_lib::{ItemDataRole, QByteArray, QDateTime, QString, QTimeZone, QVariant};
use zganda_domain::entity::{Attachments, CorrespondentAddress, Header, Message};
use zganda_domain::keyword::{Keyword, KnownKeyword};
use zganda_models::list::Lookup;

use crate::model::row::MessageRow;

/// The role number after `role`.
const fn after(role: i32) -> i32 {
    role.checked_add(1)
        .expect("role numbers are far below the largest int")
}

// The role numbers, from the one after `Qt::UserRole`, the first Qt leaves to applications. Each
// is named once and used both as the variant's value and by `Role::qt`, which needs no cast.
const SENDER: i32 = after(ItemDataRole::UserRole.repr);
const SUBJECT: i32 = after(SENDER);
const RECEIVED: i32 = after(SUBJECT);
const UNREAD: i32 = after(RECEIVED);
const FLAGGED: i32 = after(UNREAD);
const ATTACHMENTS: i32 = after(FLAGGED);
const LOADED: i32 = after(ATTACHMENTS);
const DAMAGED: i32 = after(LOADED);

/// What a delegate reads of a message row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Role {
    /// The first sender's display name, else its address as text; empty when there is none.
    Sender = SENDER,
    /// The subject; empty when absent or unreadable.
    Subject = SUBJECT,
    /// When the server received the message, as a point in time QML formats by locale.
    Received = RECEIVED,
    /// Whether the message lacks the `$seen` keyword.
    Unread = UNREAD,
    /// Whether the message has the `$flagged` keyword.
    Flagged = FLAGGED,
    /// Whether the message has attachments.
    Attachments = ATTACHMENTS,
    /// Whether the row shows a message rather than a placeholder.
    Loaded = LOADED,
    /// Whether the row's message could not be read from the store. Every other role is then
    /// empty.
    Damaged = DAMAGED,
}

impl Role {
    /// Every role, in order of number.
    pub const ALL: [Self; 8] = [
        Self::Sender,
        Self::Subject,
        Self::Received,
        Self::Unread,
        Self::Flagged,
        Self::Attachments,
        Self::Loaded,
        Self::Damaged,
    ];

    /// The role's number, as Qt passes it to `data`.
    #[must_use]
    pub const fn qt(self) -> i32 {
        match self {
            Self::Sender => SENDER,
            Self::Subject => SUBJECT,
            Self::Received => RECEIVED,
            Self::Unread => UNREAD,
            Self::Flagged => FLAGGED,
            Self::Attachments => ATTACHMENTS,
            Self::Loaded => LOADED,
            Self::Damaged => DAMAGED,
        }
    }

    /// The role numbered `number`, if any.
    #[must_use]
    pub fn from_qt(number: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.qt() == number)
    }

    /// The name a QML delegate reads the role under.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sender => "sender",
            Self::Subject => "subject",
            Self::Received => "received",
            Self::Unread => "unread",
            Self::Flagged => "flagged",
            Self::Attachments => "attachments",
            Self::Loaded => "loaded",
            Self::Damaged => "damaged",
        }
    }

    /// The role's name as Qt's `roleNames` holds it.
    #[must_use]
    pub fn qt_name(self) -> QByteArray {
        QByteArray::from(self.name())
    }

    /// The role's value at a row the list shows as `lookup`: the row's for a loaded row and for
    /// a stale one, whose old content stays on show; the role's empty value for a placeholder;
    /// and none for a row the list does not have. A damaged row has the empty value of every
    /// role but [`Role::Damaged`].
    #[must_use]
    pub fn value(self, lookup: &Lookup<'_, MessageRow>) -> Value {
        match *lookup {
            Lookup::Loaded(row) | Lookup::Stale(row) => match &row.0 {
                Ok(message) => self.of(Some(message)),
                Err(_) if self == Self::Damaged => Value::Flag(true),
                Err(_) => self.of(None),
            },
            Lookup::Placeholder => self.of(None),
            Lookup::Outside => Value::Invalid,
        }
    }

    /// The role's value for `message`, or its empty value for a placeholder.
    fn of(self, message: Option<&Message>) -> Value {
        match self {
            Self::Sender => Value::Text(message.map_or_else(String::new, sender)),
            Self::Subject => Value::Text(message.map_or("", subject).to_owned()),
            Self::Received => Value::Time(message.map(received)),
            Self::Unread => {
                Value::Flag(message.is_some_and(|shown| !has(shown, KnownKeyword::Seen)))
            }
            Self::Flagged => {
                Value::Flag(message.is_some_and(|shown| has(shown, KnownKeyword::Flagged)))
            }
            Self::Attachments => Value::Flag(
                message.is_some_and(|shown| shown.attachments() == Attachments::Present),
            ),
            Self::Loaded => Value::Flag(message.is_some()),
            // A message that was read is not damaged, and neither is a placeholder.
            Self::Damaged => Value::Flag(false),
        }
    }
}

/// A role's value, read from a model's state as plain Rust and made a Qt value only after the
/// state is released: no Qt function runs while the state is borrowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Text, given to QML as a string.
    Text(String),
    /// Milliseconds since the Unix epoch, given to QML as a point in time; `None` gives an
    /// invalid one, which a placeholder shows.
    Time(Option<i64>),
    /// A boolean.
    Flag(bool),
    /// A whole number, given to QML as an `int`.
    Number(i32),
    /// No value: an invalid variant.
    Invalid,
}

impl Value {
    /// The value as Qt's variant.
    #[must_use]
    pub fn to_qt(&self) -> QVariant {
        match self {
            Self::Text(text) => QVariant::from(&QString::from(text.as_str())),
            // In local time. A QML binding compiled to C++ hands Qt's locale the value as it
            // is, and a locale writes a time in the zone the value carries; the interpreter
            // makes it a JavaScript date first, which is always in local time. A value in
            // local time reads the same through both.
            Self::Time(milliseconds) => QVariant::from(&milliseconds.map_or_else(
                QDateTime::default,
                |since_epoch| {
                    QDateTime::from_msecs_since_epoch(since_epoch, &QTimeZone::utc())
                        .to_local_time()
                },
            )),
            Self::Flag(flag) => QVariant::from(flag),
            Self::Number(number) => QVariant::from(number),
            Self::Invalid => QVariant::default(),
        }
    }
}

/// The first `from` correspondent's name, else its address as text; empty when there is none.
fn sender(message: &Message) -> String {
    let Header::Present(from) = message.envelope().from() else {
        return String::new();
    };
    from.iter().next().map_or_else(String::new, |first| {
        first.name().map_or_else(
            || match first.address() {
                CorrespondentAddress::Valid(address) => address.to_text(),
                CorrespondentAddress::Unreadable(text) => text.as_str().to_owned(),
            },
            |name| name.as_str().to_owned(),
        )
    })
}

/// The subject, or empty text when it is absent or unreadable.
#[must_use]
pub fn subject(message: &Message) -> &str {
    match message.envelope().subject() {
        Header::Present(subject) => subject.as_str(),
        Header::Absent | Header::Unreadable => "",
    }
}

/// When the server received the message, in milliseconds since the Unix epoch.
fn received(message: &Message) -> i64 {
    message.received_at().timestamp().as_millisecond()
}

/// Whether `message` carries the keyword `known`.
fn has(message: &Message, known: KnownKeyword) -> bool {
    message.keywords().contains(&Keyword::Known(known))
}
