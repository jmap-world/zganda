// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A message's envelope: what the message list and threading need from its header.
//!
//! The backend supplies each field already read; nothing here reads a header field. Each field is
//! a [`Header`], so that a field the message lacks, a field that could not be read and a field
//! that was read never share a form.

use core::fmt;

use nonempty_collections::NEVec;

use crate::address::EmailAddress;
use crate::parsed::Parsed;
use crate::problems::Problems;
use crate::text::{DisplayName, Subject};
use crate::time::SentAt;

/// The most octets the raw text of an unreadable address holds.
///
/// RFC 5322 §2.1.1 limits a line to 998 octets, so an address longer than that is not one a
/// conforming message carries, and the rest is not worth keeping to show.
pub const UNREADABLE_MAX_OCTETS: usize = 998;

/// The most octets a message identifier value holds.
///
/// RFC 5322 §2.1.1 limits a line to 998 octets, and a message identifier is not folded across
/// lines.
pub const MESSAGE_ID_MAX_OCTETS: usize = 998;

/// The most correspondents one envelope field holds.
///
/// A field with more correspondents than this is refused, which bounds an envelope's size. The
/// bound leaves room for a message sent to a large list, which names many people in one field.
pub const MAX_CORRESPONDENTS: usize = 10_000;

/// The most message identifiers an `In-Reply-To` or `References` field holds.
///
/// A field with more identifiers than this is refused, which bounds an envelope's size.
/// `References` names one identifier for each earlier message of a thread, so the bound leaves
/// room for a long thread.
pub const MAX_REFERENCES: usize = 1_000;

/// Why a value is not part of an envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum EnvelopeError {
    /// A message identifier value, or a list of them, is empty.
    #[error("a message identifier, or a list of them, is never empty")]
    Empty,
    /// A message identifier value is longer than its bound.
    #[error("the message identifier is longer than a header line holds")]
    TooLong,
    /// A field holds more correspondents or message identifiers than its bound.
    #[error("the field holds more values than an envelope keeps")]
    TooMany,
}

/// One field of a message's header, in one of three forms.
///
/// A missing field and a field that could not be read are different facts, and neither is a
/// value: an empty subject is `Present`. `Unreadable` carries nothing, since a server that reads
/// the header gives no raw text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Header<T> {
    /// The message has no such field.
    Absent,
    /// The message has the field, but it could not be read.
    Unreadable,
    /// The field's value.
    Present(T),
}

/// The raw text of an address that could not be read, kept to be shown and never sent to.
///
/// It is private content: its `Debug` form names its type only.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct UnreadableText(Box<str>);

impl UnreadableText {
    /// The raw text sent by a server, kept as sent but cut at the last grapheme cluster boundary
    /// within [`UNREADABLE_MAX_OCTETS`].
    ///
    /// A cut is reported as a [`Tolerance::TextCut`](crate::parsed::Tolerance::TextCut) at the
    /// octet where it falls. Text whose first cluster alone is past the bound becomes empty text,
    /// which this type holds: the address is unreadable either way. Finding the cut reads the
    /// text up to the end of the cluster that crosses the bound, which in one cluster as long as
    /// the text is linear in the text's length; nothing past the bound is copied.
    pub fn received(text: &str) -> Parsed<Self> {
        let (kept, tolerances) = crate::text::cut_received(text, UNREADABLE_MAX_OCTETS);
        Parsed::new(Self(Box::from(kept)), tolerances)
    }

    /// The raw text, as it was kept.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for UnreadableText {
    /// Writes the type's name only, since the text is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UnreadableText")
    }
}

/// The address of a correspondent: a valid e-mail address, or the raw text of one that could
/// not be read.
///
/// There is no conversion from the raw text to an [`EmailAddress`], and every command that sends
/// takes an `EmailAddress`, so an unreadable address can be shown but never sent to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CorrespondentAddress {
    /// An address that was read.
    Valid(EmailAddress),
    /// The raw text of an address that could not be read.
    Unreadable(UnreadableText),
}

/// A person or a group named in an envelope field: an optional name and an address.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Correspondent {
    name: Option<DisplayName>,
    address: CorrespondentAddress,
}

impl Correspondent {
    /// The correspondent with the name `name`, if any, at `address`.
    #[must_use]
    pub const fn new(name: Option<DisplayName>, address: CorrespondentAddress) -> Self {
        Self { name, address }
    }

    /// The correspondent's name, if the field gave one.
    #[must_use]
    pub const fn name(&self) -> Option<&DisplayName> {
        self.name.as_ref()
    }

    /// The correspondent's address.
    #[must_use]
    pub const fn address(&self) -> &CorrespondentAddress {
        &self.address
    }
}

/// The correspondents of one envelope field, in the field's order: none, or up to
/// [`MAX_CORRESPONDENTS`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correspondents(Vec<Correspondent>);

impl Correspondents {
    /// The correspondents `correspondents`, in their order.
    ///
    /// # Errors
    ///
    /// [`EnvelopeError::TooMany`] when there are more than [`MAX_CORRESPONDENTS`].
    pub fn new(correspondents: Vec<Correspondent>) -> Result<Self, Problems<EnvelopeError>> {
        if correspondents.len() > MAX_CORRESPONDENTS {
            return Err(Problems::from(EnvelopeError::TooMany));
        }
        Ok(Self(correspondents))
    }

    /// Every correspondent, in the field's order.
    pub fn iter(&self) -> impl Iterator<Item = &Correspondent> {
        self.0.iter()
    }
}

/// A message identifier: the text between the angle brackets of a `Message-ID`, or of one value
/// of `In-Reply-To` or `References`, as the backend supplies it (RFC 8621 §4.1.2.5).
///
/// It has no grammar here: it is compared octet for octet, so two values are one only when their
/// text is. It is private content: its `Debug` form names its type only.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct MessageIdValue(Box<str>);

impl MessageIdValue {
    /// The message identifier with the text `text`.
    ///
    /// A message identifier is never typed by the user, so this is its one constructor.
    ///
    /// # Errors
    ///
    /// [`EnvelopeError::Empty`] when the text is empty, and [`EnvelopeError::TooLong`] when it
    /// holds more than [`MESSAGE_ID_MAX_OCTETS`] octets.
    pub fn new(text: &str) -> Result<Self, Problems<EnvelopeError>> {
        if text.is_empty() {
            return Err(Problems::from(EnvelopeError::Empty));
        }
        if text.len() > MESSAGE_ID_MAX_OCTETS {
            return Err(Problems::from(EnvelopeError::TooLong));
        }
        Ok(Self(Box::from(text)))
    }

    /// The identifier's text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for MessageIdValue {
    /// Writes the type's name only, since the identifier is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MessageIdValue")
    }
}

/// The message identifiers of an `In-Reply-To` or `References` field, in the field's order: at
/// least one, and at most [`MAX_REFERENCES`]. A field with none is not `Present`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageIdList(NEVec<MessageIdValue>);

impl MessageIdList {
    /// The message identifiers `values`, in their order.
    ///
    /// # Errors
    ///
    /// [`EnvelopeError::Empty`] when there are none, and [`EnvelopeError::TooMany`] when there
    /// are more than [`MAX_REFERENCES`].
    pub fn new(values: Vec<MessageIdValue>) -> Result<Self, Problems<EnvelopeError>> {
        if values.len() > MAX_REFERENCES {
            return Err(Problems::from(EnvelopeError::TooMany));
        }
        NEVec::try_from_vec(values)
            .map(Self)
            .ok_or_else(|| Problems::from(EnvelopeError::Empty))
    }

    /// Every message identifier, in the field's order.
    pub fn iter(&self) -> impl Iterator<Item = &MessageIdValue> {
        self.0.iter()
    }
}

/// What the message list and threading need from a message's header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    from: Header<Correspondents>,
    sender: Header<Correspondents>,
    reply_to: Header<Correspondents>,
    to: Header<Correspondents>,
    cc: Header<Correspondents>,
    bcc: Header<Correspondents>,
    subject: Header<Subject>,
    sent_at: Header<SentAt>,
    message_id: Header<MessageIdValue>,
    in_reply_to: Header<MessageIdList>,
    references: Header<MessageIdList>,
}

/// The parts an [`Envelope`] is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvelopeParts {
    /// The `From` field.
    pub from: Header<Correspondents>,
    /// The `Sender` field.
    pub sender: Header<Correspondents>,
    /// The `Reply-To` field.
    pub reply_to: Header<Correspondents>,
    /// The `To` field.
    pub to: Header<Correspondents>,
    /// The `Cc` field.
    pub cc: Header<Correspondents>,
    /// The `Bcc` field.
    pub bcc: Header<Correspondents>,
    /// The `Subject` field.
    pub subject: Header<Subject>,
    /// The `Date` field: when the message was sent.
    pub sent_at: Header<SentAt>,
    /// The `Message-ID` field.
    pub message_id: Header<MessageIdValue>,
    /// The `In-Reply-To` field.
    pub in_reply_to: Header<MessageIdList>,
    /// The `References` field.
    pub references: Header<MessageIdList>,
}

impl Envelope {
    /// The envelope made of `parts`, which every set of valid fields is: the fields do not
    /// constrain one another.
    #[must_use]
    pub fn new(parts: EnvelopeParts) -> Self {
        let EnvelopeParts {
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
        } = parts;
        Self {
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
        }
    }

    /// The `From` field.
    #[must_use]
    pub const fn from(&self) -> &Header<Correspondents> {
        &self.from
    }

    /// The `Sender` field.
    #[must_use]
    pub const fn sender(&self) -> &Header<Correspondents> {
        &self.sender
    }

    /// The `Reply-To` field.
    #[must_use]
    pub const fn reply_to(&self) -> &Header<Correspondents> {
        &self.reply_to
    }

    /// The `To` field.
    #[must_use]
    pub const fn to(&self) -> &Header<Correspondents> {
        &self.to
    }

    /// The `Cc` field.
    #[must_use]
    pub const fn cc(&self) -> &Header<Correspondents> {
        &self.cc
    }

    /// The `Bcc` field.
    #[must_use]
    pub const fn bcc(&self) -> &Header<Correspondents> {
        &self.bcc
    }

    /// The `Subject` field.
    #[must_use]
    pub const fn subject(&self) -> &Header<Subject> {
        &self.subject
    }

    /// The `Date` field: when the message was sent.
    #[must_use]
    pub const fn sent_at(&self) -> Header<SentAt> {
        self.sent_at
    }

    /// The `Message-ID` field.
    #[must_use]
    pub const fn message_id(&self) -> &Header<MessageIdValue> {
        &self.message_id
    }

    /// The `In-Reply-To` field.
    #[must_use]
    pub const fn in_reply_to(&self) -> &Header<MessageIdList> {
        &self.in_reply_to
    }

    /// The `References` field.
    #[must_use]
    pub const fn references(&self) -> &Header<MessageIdList> {
        &self.references
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsed::{ByteOffset, Tolerance, Tolerated};

    fn value(octets: usize) -> MessageIdValue {
        MessageIdValue::new(&"a".repeat(octets)).unwrap()
    }

    fn envelope_with(subject: Header<Subject>, sent_at: Header<SentAt>) -> Envelope {
        Envelope::new(EnvelopeParts {
            from: Header::Absent,
            sender: Header::Absent,
            reply_to: Header::Absent,
            to: Header::Absent,
            cc: Header::Absent,
            bcc: Header::Absent,
            subject,
            sent_at,
            message_id: Header::Absent,
            in_reply_to: Header::Absent,
            references: Header::Absent,
        })
    }

    #[test]
    fn a_missing_an_unreadable_and_a_real_date_are_three_values() {
        let date: SentAt = "2026-01-01T00:00:00Z".parse().unwrap();
        let envelopes = [
            envelope_with(Header::Absent, Header::Absent),
            envelope_with(Header::Absent, Header::Unreadable),
            envelope_with(Header::Absent, Header::Present(date)),
        ];
        assert_ne!(envelopes[0], envelopes[1], "missing is not unreadable");
        assert_ne!(envelopes[0], envelopes[2], "missing is not a date");
        assert_ne!(envelopes[1], envelopes[2], "unreadable is not a date");
        assert_eq!(
            envelopes[2].sent_at(),
            Header::Present(date),
            "the date is kept"
        );
    }

    #[test]
    fn an_empty_subject_is_present() {
        let envelope = envelope_with(Header::Present(Subject::typed("").unwrap()), Header::Absent);
        match envelope.subject() {
            Header::Present(subject) => {
                assert_eq!(subject.as_str(), "", "the empty subject is kept");
            }
            Header::Absent | Header::Unreadable => {
                panic!("an empty subject is a subject, not a missing one")
            }
        }
        assert_ne!(
            envelope,
            envelope_with(Header::Absent, Header::Absent),
            "an empty subject is not a missing one"
        );
    }

    #[test]
    fn an_unreadable_address_keeps_its_raw_text_cut_to_998_octets() {
        assert_eq!(UNREADABLE_MAX_OCTETS, 998, "the bound of a header line");
        let short = UnreadableText::received("not an address");
        assert_eq!(
            short.value().as_str(),
            "not an address",
            "the raw text is kept"
        );
        assert_eq!(short.tolerances(), [], "nothing was cut");

        let start = "a".repeat(997);
        let parsed = UnreadableText::received(&format!("{start}e\u{301}tail"));
        assert_eq!(
            parsed.value().as_str(),
            start,
            "the cut falls before the letter and its mark, not between them",
        );
        assert_eq!(
            parsed.tolerances(),
            [Tolerated::new(Tolerance::TextCut, ByteOffset::new(997))],
            "the cut is reported where it falls",
        );

        let at = "a".repeat(998);
        let whole = UnreadableText::received(&at);
        assert_eq!(whole.value().as_str(), at, "text at the bound is whole");
        assert_eq!(whole.tolerances(), [], "text at the bound is not cut");
        assert_eq!(
            format!("{:?}", whole.value()),
            "UnreadableText",
            "the raw text does not appear in the debug form",
        );
    }

    #[test]
    fn an_unreadable_address_cannot_become_an_email_address() {
        // No conversion leads from an unreadable address to an `EmailAddress`; a match is the
        // only way to reach either, and it must say what to do with both.
        let addresses = [
            CorrespondentAddress::Valid(EmailAddress::typed("a@example.com").unwrap()),
            CorrespondentAddress::Unreadable(UnreadableText::received("a@").into_value()),
        ];
        let sendable: Vec<Option<&EmailAddress>> = addresses
            .iter()
            .map(|address| match address {
                CorrespondentAddress::Valid(valid) => Some(valid),
                CorrespondentAddress::Unreadable(_) => None,
            })
            .collect();
        assert_eq!(
            sendable.iter().filter(|address| address.is_some()).count(),
            1,
            "only the valid address can be sent to",
        );
    }

    #[test]
    fn a_message_id_value_is_compared_octet_for_octet() {
        let composed = MessageIdValue::new("\u{e9}@example.com").unwrap();
        let decomposed = MessageIdValue::new("e\u{301}@example.com").unwrap();
        assert_ne!(composed, decomposed, "no normalisation makes them one");
        assert_ne!(
            MessageIdValue::new("A@example.com").unwrap(),
            MessageIdValue::new("a@example.com").unwrap(),
            "case is kept",
        );
        assert_eq!(
            MessageIdValue::new("a@example.com").unwrap(),
            MessageIdValue::new("a@example.com").unwrap(),
            "the same octets are one value",
        );
        assert_eq!(
            MessageIdValue::new(""),
            Err(Problems::from(EnvelopeError::Empty)),
            "an empty identifier is refused",
        );
        assert_eq!(
            format!("{composed:?}"),
            "MessageIdValue",
            "the identifier does not appear in the debug form",
        );
    }

    #[test]
    fn a_message_id_value_of_999_octets_is_refused() {
        assert_eq!(MESSAGE_ID_MAX_OCTETS, 998, "the bound of a header line");
        assert_eq!(value(998).as_str().len(), 998, "998 octets are kept");
        assert_eq!(
            MessageIdValue::new(&"a".repeat(999)),
            Err(Problems::from(EnvelopeError::TooLong)),
            "999 octets are refused",
        );
    }

    #[test]
    fn correspondents_past_10000_are_refused() {
        assert_eq!(MAX_CORRESPONDENTS, 10_000, "the bound of one field");
        let one = Correspondent::new(
            None,
            CorrespondentAddress::Valid(EmailAddress::typed("a@example.com").unwrap()),
        );
        let at = Correspondents::new(vec![one.clone(); 10_000]).unwrap();
        assert_eq!(at.iter().count(), 10_000, "10,000 are kept");
        assert_eq!(
            Correspondents::new(vec![one; 10_001]),
            Err(Problems::from(EnvelopeError::TooMany)),
            "10,001 are refused",
        );
        assert_eq!(
            Correspondents::new(Vec::new()).map(|none| none.iter().count()),
            Ok(0),
            "a field may name nobody",
        );
    }

    #[test]
    fn references_past_1000_are_refused() {
        assert_eq!(MAX_REFERENCES, 1_000, "the bound of one field");
        let at = MessageIdList::new(vec![value(1); 1_000]).unwrap();
        assert_eq!(at.iter().count(), 1_000, "1,000 are kept");
        assert_eq!(
            MessageIdList::new(vec![value(1); 1_001]),
            Err(Problems::from(EnvelopeError::TooMany)),
            "1,001 are refused",
        );
        assert_eq!(
            MessageIdList::new(Vec::new()),
            Err(Problems::from(EnvelopeError::Empty)),
            "an empty list is refused",
        );
    }

    #[test]
    fn a_correspondent_keeps_its_name() {
        let name = DisplayName::typed("Alice").unwrap();
        let address =
            CorrespondentAddress::Valid(EmailAddress::typed("alice@example.com").unwrap());
        assert_eq!(
            Correspondent::new(Some(name.clone()), address.clone()).name(),
            Some(&name),
            "the name it was built with",
        );
        assert_eq!(Correspondent::new(None, address).name(), None, "no name");
    }
}
