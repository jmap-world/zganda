// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A message's rows: its own row, one row for each mailbox it is filed in, and one for each of
//! its keywords.
//!
//! The mailbox and keyword rows are compared as sets with the stored ones and rewritten only
//! when the sets differ, so that writing an unchanged message writes nothing.

use std::collections::BTreeSet;

use zganda_domain::entity::{Account, Attachments, MessageIdValue};
use zganda_domain::entity::{
    Envelope, EnvelopeParts, Message, MessageMailboxes, MessageParts, Thread,
};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::number::MessageSize;
use zganda_domain::text::{Preview, Subject};
use zganda_domain::time::{ReceivedAt, SentAt};

use super::code::{
    attachments_code, attachments_of, header_form, header_of, id_column, id_of, ordered_column,
    ordered_of, time_columns, time_of,
};
use super::count::{Filing, keep};
use super::json::{
    decode_correspondents_header, decode_message_ids_header, encode_correspondents_header,
    encode_message_ids_header,
};
use super::{Wrote, insert_or_update, never_assigned, readable, unreadable};
use crate::db::statement::Statement;
use crate::db::{Db, Row, Value};
use crate::error::StoreError;

/// Writes `message` to its rows, and returns with what it did the thread its row named before,
/// when it had a row.
///
/// # Errors
///
/// `BatchRefused` for an identifier SQLite cannot hold; `Database` when SQLite fails, with
/// class `Constraint` when the message's own identifier was never assigned or is another
/// account's.
pub(crate) fn write(db: &Db, message: &Message) -> Result<(Wrote, Option<Id<Thread>>), StoreError> {
    let id = id_column(message.id()).ok_or_else(never_assigned)?;
    let account = id_column(message.account()).ok_or_else(never_assigned)?;
    let (seconds, nanoseconds) = time_columns(message.received_at().timestamp());
    let mailboxes = message
        .mailboxes()
        .iter()
        .map(|mailbox| {
            id_column(*mailbox)
                .map(|column| (column, seconds, nanoseconds))
                .ok_or_else(never_assigned)
        })
        .collect::<Result<BTreeSet<(i64, i64, i64)>, StoreError>>()?;
    let thread = id_column(message.thread()).ok_or_else(never_assigned)?;

    let before = previous_thread(db, id)?;
    let headers = Headers::of(message.envelope());
    let row = insert_or_update(
        db,
        Statement::InsertMessage,
        Statement::UpdateMessage,
        &columns(message, [id, account, thread], &headers),
    )?;
    let (filed, filed_before) = write_mailboxes(db, id, account, &mailboxes)?;
    let (tagged, tagged_before) = write_keywords(db, id, message)?;
    if filed || tagged {
        // The keyword rows are written, so the counts can name each keyword.
        keep(
            db,
            &Filing {
                mailboxes: filed_before,
                keywords: tagged_before,
            },
            &Filing {
                mailboxes: mailboxes.iter().map(|&(mailbox, _, _)| mailbox).collect(),
                keywords: message
                    .keywords()
                    .iter()
                    .map(|keyword| keyword.as_str().to_owned())
                    .collect(),
            },
        )?;
    }
    let wrote = if row == Wrote::Unchanged && (filed || tagged) {
        Wrote::Updated
    } else {
        row
    };
    Ok((wrote, before))
}

/// Deletes the rows of message `id`, and returns the thread its row named, or none when it had
/// no row.
///
/// # Errors
///
/// `Database` when SQLite fails.
pub(crate) fn delete(db: &Db, id: Id<Message>) -> Result<Option<Id<Thread>>, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(None);
    };
    let before = previous_thread(db, column)?;
    if before.is_some() {
        let value = [Value::Integer(column)];
        let mut filing = Filing {
            mailboxes: BTreeSet::new(),
            keywords: BTreeSet::new(),
        };
        db.query_each(Statement::MessageMailboxes, &value, |row| {
            let _: bool = filing.mailboxes.insert(row.integer(0)?);
            Ok(())
        })?;
        db.query_each(Statement::MessageKeywords, &value, |row| {
            let _: bool = filing.keywords.insert(row.text(0)?.to_owned());
            Ok(())
        })?;
        keep(
            db,
            &filing,
            &Filing {
                mailboxes: BTreeSet::new(),
                keywords: BTreeSet::new(),
            },
        )?;
        let _: usize = db.execute(Statement::DeleteMessageKeywords, &value)?;
        let _: usize = db.execute(Statement::DeleteMessageMailboxes, &value)?;
        let _: usize = db.execute(Statement::DeleteMessage, &value)?;
    }
    Ok(before)
}

/// The message `id`, or none when it has no row.
///
/// # Errors
///
/// `Unreadable` when the rows are not a valid message; `Database` when SQLite fails.
pub(crate) fn read(db: &Db, id: Id<Message>) -> Result<Option<Message>, StoreError> {
    let Some(column) = id_column(id) else {
        return Ok(None);
    };
    let Some(read_fields) =
        db.query_row(Statement::ReadMessage, &[Value::Integer(column)], fields)?
    else {
        return Ok(None);
    };
    complete(db, id, read_fields).map(Some)
}

/// The messages of `ids`, in their order, one answer for each.
///
/// # Errors
///
/// `Database` when SQLite fails as a whole; an unreadable row is that message's answer.
pub(crate) fn read_many(
    db: &Db,
    ids: &[Id<Message>],
) -> Result<Vec<Result<Option<Message>, StoreError>>, StoreError> {
    super::read_many(
        db,
        Statement::ReadMessages,
        22,
        ids,
        |_id, row| fields(row),
        |id, read_fields| complete(db, id, read_fields),
    )
}

/// The message `id` made of the fields its own row held and of its mailbox and keyword rows.
/// A mailbox row must repeat the message's received time, which orders the mailbox's messages.
fn complete(db: &Db, id: Id<Message>, read_fields: Option<Fields>) -> Result<Message, StoreError> {
    let row_fields = readable(id, read_fields)?;
    // The message had a row, so SQLite holds its identifier.
    let value = [Value::Integer(id_column(id).ok_or_else(|| unreadable(id))?)];
    let received = time_columns(row_fields.received_at.timestamp());

    let mut filed_in = Vec::new();
    db.query_each(Statement::MessageMailboxes, &value, |row| {
        if (row.integer(1)?, row.integer(2)?) != received {
            return Err(unreadable(id));
        }
        filed_in.push(id_of(row.integer(0)?).ok_or_else(|| unreadable(id))?);
        Ok(())
    })?;
    let mut keywords = BTreeSet::new();
    db.query_each(Statement::MessageKeywords, &value, |row| {
        let _: bool = keywords.insert(keyword_of(row.text(0)?).ok_or_else(|| unreadable(id))?);
        Ok(())
    })?;
    let mut filed = filed_in.into_iter();
    let first = filed.next().ok_or_else(|| unreadable(id))?;
    let mut mailboxes = MessageMailboxes::new(first);
    for mailbox in filed {
        let _: bool = mailboxes.insert(mailbox);
    }

    let Fields {
        account,
        thread,
        size,
        received_at,
        attachments,
        preview,
        envelope,
    } = row_fields;
    let message = Message::new(MessageParts {
        id,
        account,
        thread,
        mailboxes,
        keywords,
        size,
        received_at,
        attachments,
        preview,
        envelope,
    });
    readable(id, message.ok())
}

/// The JSON of the envelope's list fields, held while the row is written.
struct Headers {
    from: String,
    sender: String,
    reply_to: String,
    to: String,
    cc: String,
    bcc: String,
    in_reply_to: String,
    references: String,
}

impl Headers {
    fn of(envelope: &Envelope) -> Self {
        Self {
            from: encode_correspondents_header(envelope.from()),
            sender: encode_correspondents_header(envelope.sender()),
            reply_to: encode_correspondents_header(envelope.reply_to()),
            to: encode_correspondents_header(envelope.to()),
            cc: encode_correspondents_header(envelope.cc()),
            bcc: encode_correspondents_header(envelope.bcc()),
            in_reply_to: encode_message_ids_header(envelope.in_reply_to()),
            references: encode_message_ids_header(envelope.references()),
        }
    }
}

/// The values of a message's row, in the order of its insert's and update's parameters.
fn columns<'a>(
    message: &'a Message,
    [id, account, thread]: [i64; 3],
    headers: &'a Headers,
) -> [Value<'a>; 23] {
    let envelope = message.envelope();
    let received = time_columns(message.received_at().timestamp());
    let (subject_form, subject) = header_form(envelope.subject());
    let sent_at = envelope.sent_at();
    let (sent_form, sent) = header_form(&sent_at);
    let sent_columns = sent.map_or((Value::Null, Value::Null), |instant| {
        let (second, nanosecond) = time_columns(instant.timestamp());
        (Value::Integer(second), Value::Integer(nanosecond))
    });
    let (message_id_form, message_id) = header_form(envelope.message_id());
    [
        Value::Integer(id),
        Value::Integer(account),
        Value::Integer(thread),
        Value::Integer(ordered_column(message.size().get())),
        Value::Integer(received.0),
        Value::Integer(received.1),
        Value::Integer(attachments_code(message.attachments())),
        Value::Text(message.preview().as_str()),
        Value::Text(&headers.from),
        Value::Text(&headers.sender),
        Value::Text(&headers.reply_to),
        Value::Text(&headers.to),
        Value::Text(&headers.cc),
        Value::Text(&headers.bcc),
        Value::Integer(subject_form),
        subject.map_or(Value::Null, |text| Value::Text(text.as_str())),
        Value::Integer(sent_form),
        sent_columns.0,
        sent_columns.1,
        Value::Integer(message_id_form),
        message_id.map_or(Value::Null, |value| Value::Text(value.as_str())),
        Value::Text(&headers.in_reply_to),
        Value::Text(&headers.references),
    ]
}

/// The thread the row of message `id` names, or none when it has no row.
fn previous_thread(db: &Db, id: i64) -> Result<Option<Id<Thread>>, StoreError> {
    let thread = db.query_row(Statement::MessageThread, &[Value::Integer(id)], |row| {
        row.integer(0)
    })?;
    Ok(thread.and_then(id_of))
}

/// Files message `id` in `mailboxes`, each with its received time, when the stored rows differ,
/// and says whether they did, with the columns of the mailboxes it was filed in.
fn write_mailboxes(
    db: &Db,
    id: i64,
    account: i64,
    mailboxes: &BTreeSet<(i64, i64, i64)>,
) -> Result<(bool, BTreeSet<i64>), StoreError> {
    let message = [Value::Integer(id)];
    let mut stored = BTreeSet::new();
    db.query_each(Statement::MessageMailboxes, &message, |row| {
        let _: bool = stored.insert((row.integer(0)?, row.integer(1)?, row.integer(2)?));
        Ok(())
    })?;
    let was: BTreeSet<i64> = stored.iter().map(|&(mailbox, _, _)| mailbox).collect();
    if stored == *mailboxes {
        return Ok((false, was));
    }
    let _: usize = db.execute(Statement::DeleteMessageMailboxes, &message)?;
    for &(mailbox, received_s, received_ns) in mailboxes {
        let _: usize = db.execute(
            Statement::InsertMessageMailbox,
            &[
                Value::Integer(mailbox),
                Value::Integer(received_s),
                Value::Integer(received_ns),
                Value::Integer(id),
                Value::Integer(account),
            ],
        )?;
    }
    Ok((true, was))
}

/// Gives message `id` the keywords of `message`, when the stored ones differ, and says whether
/// they did, with the texts of the keywords it had.
fn write_keywords(
    db: &Db,
    id: i64,
    message: &Message,
) -> Result<(bool, BTreeSet<String>), StoreError> {
    let wanted: BTreeSet<&str> = message.keywords().iter().map(Keyword::as_str).collect();
    let value = [Value::Integer(id)];
    let mut stored = BTreeSet::new();
    db.query_each(Statement::MessageKeywords, &value, |row| {
        let _: bool = stored.insert(row.text(0)?.to_owned());
        Ok(())
    })?;
    if stored.iter().map(String::as_str).eq(wanted.iter().copied()) {
        return Ok((false, stored));
    }
    let _: usize = db.execute(Statement::DeleteMessageKeywords, &value)?;
    for keyword in wanted {
        let _: usize = db.execute(Statement::InsertKeyword, &[Value::Text(keyword)])?;
        let _: usize = db.execute(
            Statement::InsertMessageKeyword,
            &[Value::Integer(id), Value::Text(keyword)],
        )?;
    }
    Ok((true, stored))
}

/// What a message's own row holds.
struct Fields {
    account: Id<Account>,
    thread: Id<Thread>,
    size: MessageSize,
    received_at: ReceivedAt,
    attachments: Attachments,
    preview: Preview,
    envelope: Envelope,
}

/// The fields of a message's row, or none when a column holds what the domain refuses.
fn fields(row: &Row<'_>) -> Result<Option<Fields>, StoreError> {
    let Some(account) = id_of(row.integer(0)?) else {
        return Ok(None);
    };
    let Some(thread) = id_of(row.integer(1)?) else {
        return Ok(None);
    };
    let size = MessageSize::new(ordered_of(row.integer(2)?));
    let Some(received) = time_of(row.integer(3)?, row.integer(4)?) else {
        return Ok(None);
    };
    let Some(attachments) = attachments_of(row.integer(5)?) else {
        return Ok(None);
    };
    let Some(preview) = preview_of(row.text(6)?) else {
        return Ok(None);
    };
    let Some(envelope) = envelope(row)? else {
        return Ok(None);
    };
    Ok(Some(Fields {
        account,
        thread,
        size,
        received_at: ReceivedAt::new(received),
        attachments,
        preview,
        envelope,
    }))
}

/// The envelope in columns 7 to 21 of a message's row, or none when a column holds what the
/// domain refuses.
fn envelope(row: &Row<'_>) -> Result<Option<Envelope>, StoreError> {
    let mut lists = Vec::with_capacity(6);
    for column in 7..13 {
        let Some(header) = decode_correspondents_header(row.text(column)?) else {
            return Ok(None);
        };
        lists.push(header);
    }
    let Ok([from, sender, reply_to, to, cc, bcc]) = <[_; 6]>::try_from(lists) else {
        return Ok(None);
    };
    let subject_text = match row.optional_text(14)? {
        Some(text) => {
            let Some(subject) = subject_of(text) else {
                return Ok(None);
            };
            Some(subject)
        }
        None => None,
    };
    let Some(subject) = header_of(row.integer(13)?, subject_text) else {
        return Ok(None);
    };
    let sent = match (row.optional_integer(16)?, row.optional_integer(17)?) {
        (Some(second), Some(nanosecond)) => {
            let Some(timestamp) = time_of(second, nanosecond) else {
                return Ok(None);
            };
            Some(SentAt::new(timestamp))
        }
        (None, None) => None,
        (Some(_), None) | (None, Some(_)) => return Ok(None),
    };
    let Some(sent_at) = header_of(row.integer(15)?, sent) else {
        return Ok(None);
    };
    let message_id_value = match row.optional_text(19)? {
        Some(text) => {
            let Ok(value) = MessageIdValue::new(text) else {
                return Ok(None);
            };
            Some(value)
        }
        None => None,
    };
    let Some(message_id) = header_of(row.integer(18)?, message_id_value) else {
        return Ok(None);
    };
    let Some(in_reply_to) = decode_message_ids_header(row.text(20)?) else {
        return Ok(None);
    };
    let Some(references) = decode_message_ids_header(row.text(21)?) else {
        return Ok(None);
    };
    Ok(Some(Envelope::new(EnvelopeParts {
        from,
        sender,
        reply_to,
        to,
        cc,
        bcc,
        subject,
        sent_at,
        message_id,
        in_reply_to,
        references,
    })))
}

/// The preview of stored text, when the domain keeps that text as it is.
fn preview_of(text: &str) -> Option<Preview> {
    let preview = Preview::received(text).into_value();
    (preview.as_str() == text).then_some(preview)
}

/// The subject of stored text, when the domain keeps that text as it is.
fn subject_of(text: &str) -> Option<Subject> {
    let subject = Subject::received(text).into_value();
    (subject.as_str() == text).then_some(subject)
}

/// The keyword of stored text, when the domain reads it as that text.
fn keyword_of(text: &str) -> Option<Keyword> {
    let keyword = Keyword::received(text).ok()?.into_value();
    (keyword.as_str() == text).then_some(keyword)
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use zganda_domain::entity::{Correspondents, Header, MessageIdList};
    use zganda_domain::kind::Kind;

    use super::*;
    use crate::row::fixture::{
        database, id, is_constraint, one_correspondent, past_sql, two_correspondents,
        two_message_ids,
    };

    fn empty_envelope() -> EnvelopeParts {
        EnvelopeParts {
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
        }
    }

    fn full_envelope() -> EnvelopeParts {
        EnvelopeParts {
            from: Header::Present(two_correspondents()),
            sender: Header::Present(two_correspondents()),
            reply_to: Header::Present(two_correspondents()),
            to: Header::Present(two_correspondents()),
            cc: Header::Present(two_correspondents()),
            bcc: Header::Present(two_correspondents()),
            subject: Header::Present(Subject::typed("موضوع 主题").unwrap()),
            sent_at: Header::Present("2026-03-04T05:06:07.123456789Z".parse().unwrap()),
            message_id: Header::Present(MessageIdValue::new("id@example.com").unwrap()),
            in_reply_to: Header::Present(two_message_ids()),
            references: Header::Present(two_message_ids()),
        }
    }

    fn mailboxes(raw: &[u64]) -> MessageMailboxes {
        let mut set = MessageMailboxes::new(id(raw[0]));
        for mailbox in &raw[1..] {
            let _: bool = set.insert(id(*mailbox));
        }
        set
    }

    fn keywords(texts: &[&str]) -> BTreeSet<Keyword> {
        texts
            .iter()
            .map(|text| Keyword::typed(text).unwrap())
            .collect()
    }

    fn smallest() -> MessageParts {
        MessageParts {
            id: id(30),
            account: id(1),
            thread: id(20),
            mailboxes: mailboxes(&[10]),
            keywords: BTreeSet::new(),
            size: MessageSize::new(0),
            received_at: ReceivedAt::new(Timestamp::UNIX_EPOCH),
            attachments: Attachments::Absent,
            preview: Preview::typed("").unwrap(),
            envelope: Envelope::new(empty_envelope()),
        }
    }

    fn fullest() -> MessageParts {
        MessageParts {
            id: id(30),
            account: id(1),
            thread: id(20),
            mailboxes: mailboxes(&[10, 11]),
            keywords: keywords(&["$seen", "work"]),
            size: MessageSize::new(u64::MAX),
            received_at: "2026-01-02T03:04:05.000000006Z".parse().unwrap(),
            attachments: Attachments::Present,
            preview: Preview::typed("پیش‌نمایش 预览").unwrap(),
            envelope: Envelope::new(full_envelope()),
        }
    }

    fn envelope_of(envelope: &Envelope) -> EnvelopeParts {
        EnvelopeParts {
            from: envelope.from().clone(),
            sender: envelope.sender().clone(),
            reply_to: envelope.reply_to().clone(),
            to: envelope.to().clone(),
            cc: envelope.cc().clone(),
            bcc: envelope.bcc().clone(),
            subject: envelope.subject().clone(),
            sent_at: envelope.sent_at(),
            message_id: envelope.message_id().clone(),
            in_reply_to: envelope.in_reply_to().clone(),
            references: envelope.references().clone(),
        }
    }

    /// Another value of a list field: one correspondent where it had two, two where it had
    /// none.
    fn other_list(header: &Header<Correspondents>) -> Header<Correspondents> {
        match *header {
            Header::Present(_) => Header::Present(one_correspondent()),
            Header::Absent | Header::Unreadable => Header::Present(two_correspondents()),
        }
    }

    fn other_ids(header: &Header<MessageIdList>) -> Header<MessageIdList> {
        match *header {
            Header::Present(_) => Header::Unreadable,
            Header::Absent | Header::Unreadable => Header::Present(two_message_ids()),
        }
    }

    /// Each message that differs from `base` in one field only.
    fn changes(base: &MessageParts) -> Vec<MessageParts> {
        let envelope = envelope_of(&base.envelope);
        let with_envelope = |change: EnvelopeParts| MessageParts {
            envelope: Envelope::new(change),
            ..base.clone()
        };
        vec![
            MessageParts {
                thread: id(21),
                ..base.clone()
            },
            MessageParts {
                mailboxes: mailboxes(&[12]),
                ..base.clone()
            },
            MessageParts {
                keywords: keywords(&["$flagged"]),
                ..base.clone()
            },
            MessageParts {
                size: MessageSize::new(12_345),
                ..base.clone()
            },
            MessageParts {
                received_at: "1969-12-31T23:59:59.999999999Z".parse().unwrap(),
                ..base.clone()
            },
            MessageParts {
                attachments: match base.attachments {
                    Attachments::Present => Attachments::Absent,
                    Attachments::Absent => Attachments::Present,
                },
                ..base.clone()
            },
            MessageParts {
                preview: Preview::typed("another").unwrap(),
                ..base.clone()
            },
            with_envelope(EnvelopeParts {
                from: other_list(&envelope.from),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                sender: other_list(&envelope.sender),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                reply_to: other_list(&envelope.reply_to),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                to: other_list(&envelope.to),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                cc: other_list(&envelope.cc),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                bcc: other_list(&envelope.bcc),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                subject: Header::Present(Subject::typed("another").unwrap()),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                sent_at: Header::Unreadable,
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                message_id: Header::Present(MessageIdValue::new("other@example.com").unwrap()),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                in_reply_to: other_ids(&envelope.in_reply_to),
                ..envelope.clone()
            }),
            with_envelope(EnvelopeParts {
                references: other_ids(&envelope.references),
                ..envelope.clone()
            }),
        ]
    }

    /// The mailbox rows whose received time is not their message's.
    fn stale_times(db: &Db) -> Vec<i64> {
        db.test_integers(
            "SELECT message_mailbox.message FROM message_mailbox
             JOIN message ON message.id = message_mailbox.message
             WHERE message_mailbox.received_s IS NOT message.received_s
             OR message_mailbox.received_ns IS NOT message.received_ns",
        )
        .unwrap()
    }

    #[test]
    fn a_message_round_trips() {
        for sample in [smallest(), fullest()] {
            let (_directory, db) = database();
            let message = Message::new(sample.clone()).unwrap();
            let thread = Some(message.thread());
            assert_eq!(
                write(&db, &message),
                Ok((Wrote::Created, None)),
                "a new row"
            );
            assert_eq!(
                read(&db, message.id()),
                Ok(Some(message.clone())),
                "read back"
            );
            assert_eq!(
                write(&db, &message),
                Ok((Wrote::Unchanged, thread)),
                "written again"
            );

            for (index, change) in changes(&sample).into_iter().enumerate() {
                let changed = Message::new(change).unwrap();
                assert_eq!(
                    write(&db, &changed),
                    Ok((Wrote::Updated, thread)),
                    "field {index} changed"
                );
                assert_eq!(
                    read(&db, changed.id()),
                    Ok(Some(changed.clone())),
                    "field {index}: the change is kept"
                );
                assert_eq!(stale_times(&db), Vec::<i64>::new(), "field {index}: times");
                assert_eq!(
                    write(&db, &message),
                    Ok((Wrote::Updated, Some(changed.thread()))),
                    "field {index}: changed back"
                );
            }

            assert_eq!(
                delete(&db, message.id()),
                Ok(thread),
                "the rows are deleted"
            );
            assert_eq!(delete(&db, message.id()), Ok(None), "no row is left");
            assert_eq!(read(&db, message.id()), Ok(None), "absent");
            assert_eq!(
                db.test_integers(
                    "SELECT count(*) FROM message_mailbox
                     UNION ALL SELECT count(*) FROM message_keyword"
                ),
                Ok(vec![0, 0]),
                "no mailbox or keyword row is left"
            );
        }
    }

    #[test]
    fn a_message_changes_when_only_its_mailboxes_do() {
        let (_directory, db) = database();
        let message = Message::new(fullest()).unwrap();
        let _: (Wrote, Option<Id<Thread>>) = write(&db, &message).unwrap();
        let moved = Message::new(MessageParts {
            mailboxes: mailboxes(&[10, 12]),
            ..fullest()
        })
        .unwrap();
        assert_eq!(
            write(&db, &moved),
            Ok((Wrote::Updated, Some(id(20)))),
            "one mailbox replaced"
        );
        assert_eq!(read(&db, moved.id()), Ok(Some(moved.clone())), "read back");
        assert_eq!(
            write(&db, &moved),
            Ok((Wrote::Unchanged, Some(id(20)))),
            "the same set again"
        );
    }

    #[test]
    fn a_message_changes_when_only_its_keywords_do() {
        let (_directory, db) = database();
        let message = Message::new(fullest()).unwrap();
        let _: (Wrote, Option<Id<Thread>>) = write(&db, &message).unwrap();
        let tagged = Message::new(MessageParts {
            keywords: keywords(&["$seen", "$answered"]),
            ..fullest()
        })
        .unwrap();
        assert_eq!(
            write(&db, &tagged),
            Ok((Wrote::Updated, Some(id(20)))),
            "one keyword replaced"
        );
        assert_eq!(
            read(&db, tagged.id()),
            Ok(Some(tagged.clone())),
            "read back"
        );
        assert_eq!(
            write(&db, &tagged),
            Ok((Wrote::Unchanged, Some(id(20)))),
            "the same set again"
        );
        let cleared = Message::new(MessageParts {
            keywords: BTreeSet::new(),
            ..fullest()
        })
        .unwrap();
        assert_eq!(
            write(&db, &cleared),
            Ok((Wrote::Updated, Some(id(20)))),
            "every keyword removed"
        );
        assert_eq!(read(&db, cleared.id()), Ok(Some(cleared)), "read back");
    }

    /// The counts that differ from the real ones, as the check lists them.
    fn count_faults(db: &Db) -> Vec<(i64, i64, i64, i64)> {
        let mut found = Vec::new();
        db.query_each(Statement::CountsCheck, &[], |row| {
            found.push((
                row.integer(0)?,
                row.integer(1)?,
                row.integer(2)?,
                row.integer(3)?,
            ));
            Ok(())
        })
        .unwrap();
        found
    }

    #[test]
    fn the_counts_follow_each_write() {
        let (_directory, db) = database();
        let steps = [
            MessageParts {
                keywords: BTreeSet::new(),
                ..fullest()
            },
            fullest(),
            MessageParts {
                mailboxes: mailboxes(&[12]),
                keywords: keywords(&["$flagged", "work"]),
                ..fullest()
            },
            smallest(),
        ];
        for parts in steps {
            let _: (Wrote, Option<Id<Thread>>) = write(&db, &Message::new(parts).unwrap()).unwrap();
            assert_eq!(count_faults(&db), vec![], "after a write");
        }
        let _: Option<Id<Thread>> = delete(&db, id(30)).unwrap();
        assert_eq!(count_faults(&db), vec![], "after the delete");
        assert_eq!(
            db.test_integers("SELECT count(*) FROM mailbox_count"),
            Ok(vec![0]),
            "no count is left"
        );
    }

    #[test]
    fn a_delete_lowers_every_pair() {
        let (_directory, db) = database();
        let message = Message::new(fullest()).unwrap();
        let _: (Wrote, Option<Id<Thread>>) = write(&db, &message).unwrap();
        db.run_script(
            "INSERT INTO id_message (id, account) VALUES (31, 1);
             INSERT INTO message (id, account, thread, size, received_s, received_ns, attachments,
                 preview, from_header, sender_header, reply_to_header, to_header, cc_header,
                 bcc_header, subject_form, subject, sent_form, sent_s, sent_ns, message_id_form,
                 message_id, in_reply_to_header, references_header)
             SELECT 31, account, thread, size, received_s, received_ns, attachments, preview,
                 from_header, sender_header, reply_to_header, to_header, cc_header, bcc_header,
                 subject_form, subject, sent_form, sent_s, sent_ns, message_id_form, message_id,
                 in_reply_to_header, references_header FROM message WHERE id = 30;
             INSERT INTO message_mailbox (mailbox, received_s, received_ns, message, account)
             SELECT mailbox, received_s, received_ns, 31, account FROM message_mailbox
             WHERE message = 30;
             INSERT INTO message_keyword (message, keyword)
             SELECT 31, keyword FROM message_keyword WHERE message = 30;
             UPDATE mailbox_count SET messages = messages * 2",
        )
        .unwrap();
        assert_eq!(count_faults(&db), vec![], "two messages, counted twice");
        assert_eq!(delete(&db, id(30)), Ok(Some(id(20))));
        assert_eq!(
            count_faults(&db),
            vec![],
            "every pair of one message lowered"
        );
        assert_eq!(
            db.test_integers("SELECT messages FROM mailbox_count"),
            Ok(vec![1; 6]),
            "(2 mailboxes) x (2 keywords + 1) pairs, each at one"
        );
    }

    #[test]
    fn the_edges_of_numbers_round_trip() {
        let minus_one_ns = Timestamp::new(-1, 999_999_999).unwrap();
        assert_eq!(
            minus_one_ns.subsec_nanosecond(),
            -1_i32,
            "one nanosecond before the epoch"
        );
        for instant in [Timestamp::MIN, Timestamp::MAX, minus_one_ns] {
            let (_directory, db) = database();
            let envelope = EnvelopeParts {
                sent_at: Header::Present(SentAt::new(instant)),
                ..empty_envelope()
            };
            let message = Message::new(MessageParts {
                size: MessageSize::new(u64::MAX),
                received_at: ReceivedAt::new(instant),
                envelope: Envelope::new(envelope),
                ..smallest()
            })
            .unwrap();
            assert_eq!(
                write(&db, &message),
                Ok((Wrote::Created, None)),
                "{instant}"
            );
            assert_eq!(
                read(&db, message.id()),
                Ok(Some(message)),
                "{instant} reads back"
            );
        }
    }

    #[test]
    fn another_accounts_identifier_is_refused() {
        let (_directory, db) = database();
        let moved = Message::new(MessageParts {
            account: id(2),
            ..smallest()
        })
        .unwrap();
        assert!(
            is_constraint(&write(&db, &moved)),
            "message 30 is account 1's"
        );
    }

    #[test]
    fn an_identifier_past_sql_is_never_assigned_and_absent() {
        let (_directory, db) = database();
        for refused in [
            MessageParts {
                id: past_sql(),
                ..smallest()
            },
            MessageParts {
                thread: past_sql(),
                ..smallest()
            },
            MessageParts {
                mailboxes: MessageMailboxes::new(past_sql()),
                ..smallest()
            },
        ] {
            let message = Message::new(refused).unwrap();
            assert_eq!(write(&db, &message), Err(never_assigned()), "refused");
        }
        assert_eq!(read(&db, past_sql()), Ok(None), "absent");
        assert_eq!(delete(&db, past_sql()), Ok(None), "nothing to delete");
    }

    #[test]
    fn a_damaged_row_is_unreadable() {
        let damage = [
            r#"UPDATE message SET from_header = '{"x":1}' WHERE id = 30"#,
            "DELETE FROM message_mailbox WHERE message = 30",
            "UPDATE keyword SET name = 'Upper' WHERE name = '$seen'",
            "UPDATE message_mailbox SET received_s = received_s + 1
             WHERE message = 30 AND mailbox = 11",
        ];
        for script in damage {
            let (_directory, db) = database();
            let _: (Wrote, Option<Id<Thread>>) =
                write(&db, &Message::new(fullest()).unwrap()).unwrap();
            db.run_script(script).unwrap();
            assert_eq!(
                read(&db, id(30)),
                Err(StoreError::Unreadable {
                    kind: Kind::Message,
                    id: 30
                }),
                "{script}"
            );
        }
    }
}
