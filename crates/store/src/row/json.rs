// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The JSON columns: a header field of correspondents or of message identifiers, and a list of
//! correspondents.
//!
//! Each column is written from a private struct and read back into one, which refuses a field
//! it does not know: the store reads only what it writes, so anything else is a damaged row.
//! Every value read is built again through the domain's constructors, and only text the
//! domain would keep unchanged is accepted, so that reading a row and writing it back changes
//! nothing.

use serde::{Deserialize, Serialize};
use zganda_domain::address::EmailAddress;
use zganda_domain::entity::{
    Correspondent, CorrespondentAddress, Correspondents, Header, MessageIdList, MessageIdValue,
    UnreadableText,
};
use zganda_domain::parsed::Tolerated;
use zganda_domain::text::DisplayName;

/// A header field as stored.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
enum StoredHeader<T> {
    Absent,
    Unreadable,
    Present(T),
}

/// A correspondent as stored.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredCorrespondent {
    name: Option<String>,
    address: StoredAddress,
}

/// A correspondent's address as stored.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
enum StoredAddress {
    Valid(String),
    Unreadable(String),
}

/// The JSON of a header field of correspondents.
pub(crate) fn encode_correspondents_header(header: &Header<Correspondents>) -> String {
    encode(&stored_header(header, stored_correspondents))
}

/// The header field of correspondents in `text`, or none when `text` is not one the store
/// writes.
pub(crate) fn decode_correspondents_header(text: &str) -> Option<Header<Correspondents>> {
    let stored: StoredHeader<Vec<StoredCorrespondent>> = serde_json::from_str(text).ok()?;
    header_of(stored, correspondents_of)
}

/// The JSON of a header field of message identifiers.
pub(crate) fn encode_message_ids_header(header: &Header<MessageIdList>) -> String {
    encode(&stored_header(header, |list| {
        list.iter()
            .map(|value| value.as_str().to_owned())
            .collect::<Vec<String>>()
    }))
}

/// The header field of message identifiers in `text`, or none when `text` is not one the store
/// writes.
pub(crate) fn decode_message_ids_header(text: &str) -> Option<Header<MessageIdList>> {
    let stored: StoredHeader<Vec<String>> = serde_json::from_str(text).ok()?;
    header_of(stored, |texts| {
        let values = texts
            .iter()
            .map(|value| MessageIdValue::new(value).ok())
            .collect::<Option<Vec<MessageIdValue>>>()?;
        MessageIdList::new(values).ok()
    })
}

/// The JSON of a list of correspondents.
pub(crate) fn encode_correspondents(correspondents: &Correspondents) -> String {
    encode(&stored_correspondents(correspondents))
}

/// The list of correspondents in `text`, or none when `text` is not one the store writes.
pub(crate) fn decode_correspondents(text: &str) -> Option<Correspondents> {
    let stored: Vec<StoredCorrespondent> = serde_json::from_str(text).ok()?;
    correspondents_of(stored)
}

/// Decodes `bytes` as each JSON column, and checks that every value decoded is decoded again,
/// equal, from its own encoding. It panics when one is not, which is how a fuzz target reports
/// a failure.
///
/// # Panics
///
/// When a value decoded from `bytes` does not survive being encoded and decoded again.
pub fn fuzz_one(bytes: &[u8]) {
    let Ok(text) = core::str::from_utf8(bytes) else {
        return;
    };
    if let Some(header) = decode_correspondents_header(text) {
        let again = decode_correspondents_header(&encode_correspondents_header(&header));
        assert!(
            again.as_ref() == Some(&header),
            "a header of correspondents reads back"
        );
    }
    if let Some(header) = decode_message_ids_header(text) {
        let again = decode_message_ids_header(&encode_message_ids_header(&header));
        assert!(
            again.as_ref() == Some(&header),
            "a header of message identifiers reads back"
        );
    }
    if let Some(correspondents) = decode_correspondents(text) {
        let again = decode_correspondents(&encode_correspondents(&correspondents));
        assert!(
            again.as_ref() == Some(&correspondents),
            "a list of correspondents reads back"
        );
    }
}

/// The JSON of a stored value. The stored structs hold only strings, lists and enums named by
/// strings, which always encode.
fn encode<T: Serialize>(stored: &T) -> String {
    serde_json::to_string(stored).expect("a stored struct always encodes as JSON")
}

fn stored_header<T, S>(header: &Header<T>, store: impl FnOnce(&T) -> S) -> StoredHeader<S> {
    match header {
        Header::Absent => StoredHeader::Absent,
        Header::Unreadable => StoredHeader::Unreadable,
        Header::Present(value) => StoredHeader::Present(store(value)),
    }
}

fn header_of<S, T>(
    stored: StoredHeader<S>,
    read: impl FnOnce(S) -> Option<T>,
) -> Option<Header<T>> {
    match stored {
        StoredHeader::Absent => Some(Header::Absent),
        StoredHeader::Unreadable => Some(Header::Unreadable),
        StoredHeader::Present(value) => read(value).map(Header::Present),
    }
}

fn stored_correspondents(correspondents: &Correspondents) -> Vec<StoredCorrespondent> {
    correspondents
        .iter()
        .map(|correspondent| StoredCorrespondent {
            name: correspondent.name().map(|name| name.as_str().to_owned()),
            address: match correspondent.address() {
                CorrespondentAddress::Valid(address) => StoredAddress::Valid(address.to_text()),
                CorrespondentAddress::Unreadable(text) => {
                    StoredAddress::Unreadable(text.as_str().to_owned())
                }
            },
        })
        .collect()
}

fn correspondents_of(stored: Vec<StoredCorrespondent>) -> Option<Correspondents> {
    let correspondents = stored
        .into_iter()
        .map(|correspondent| {
            let name = match correspondent.name {
                Some(text) => Some(display_name_of(&text)?),
                None => None,
            };
            let address = match correspondent.address {
                StoredAddress::Valid(text) => CorrespondentAddress::Valid(email_address_of(&text)?),
                StoredAddress::Unreadable(text) => {
                    let parsed = UnreadableText::received(&text);
                    let kept = parsed.into_value();
                    (kept.as_str() == text).then_some(())?;
                    CorrespondentAddress::Unreadable(kept)
                }
            };
            Some(Correspondent::new(name, address))
        })
        .collect::<Option<Vec<Correspondent>>>()?;
    Correspondents::new(correspondents).ok()
}

/// The display name of stored text, when the domain keeps that text as it is.
pub(crate) fn display_name_of(text: &str) -> Option<DisplayName> {
    let name = DisplayName::received(text).ok()?.into_value();
    (name.as_str() == text).then_some(name)
}

/// The address of stored text, when reading it repairs nothing and it prints as the text.
pub(crate) fn email_address_of(text: &str) -> Option<EmailAddress> {
    let parsed = EmailAddress::received(text.as_bytes()).ok()?;
    let unchanged = !parsed
        .tolerances()
        .iter()
        .any(|tolerated: &Tolerated| tolerated.tolerance().changes_text());
    let address = parsed.into_value();
    (unchanged && address.to_text() == text).then_some(address)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn correspondent(name: Option<&str>, address: &str) -> Correspondent {
        Correspondent::new(
            name.map(|text| DisplayName::typed(text).unwrap()),
            CorrespondentAddress::Valid(EmailAddress::typed(address).unwrap()),
        )
    }

    fn two_correspondents() -> Correspondents {
        Correspondents::new(vec![
            correspondent(Some("سارا"), "sara@example.com"),
            Correspondent::new(
                None,
                CorrespondentAddress::Unreadable(
                    UnreadableText::received("李 <not an address").into_value(),
                ),
            ),
        ])
        .unwrap()
    }

    fn two_ids() -> MessageIdList {
        MessageIdList::new(vec![
            MessageIdValue::new("first@example.com").unwrap(),
            MessageIdValue::new("第二@example.com").unwrap(),
        ])
        .unwrap()
    }

    #[test]
    fn each_shape_has_its_fixed_text() {
        let correspondents = two_correspondents();
        let cases = [
            (encode_correspondents_header(&Header::Absent), r#""absent""#),
            (
                encode_correspondents_header(&Header::Unreadable),
                r#""unreadable""#,
            ),
            (
                encode_correspondents_header(&Header::Present(correspondents.clone())),
                r#"{"present":[{"name":"سارا","address":{"valid":"sara@example.com"}},{"name":null,"address":{"unreadable":"李 <not an address"}}]}"#,
            ),
            (
                encode_message_ids_header(&Header::Present(two_ids())),
                r#"{"present":["first@example.com","第二@example.com"]}"#,
            ),
            (encode_message_ids_header(&Header::Absent), r#""absent""#),
            (
                encode_correspondents(&Correspondents::new(Vec::new()).unwrap()),
                "[]",
            ),
            (
                encode_correspondents(&correspondents),
                r#"[{"name":"سارا","address":{"valid":"sara@example.com"}},{"name":null,"address":{"unreadable":"李 <not an address"}}]"#,
            ),
        ];
        for (written, expected) in cases {
            assert_eq!(written, expected, "the stored text");
        }
    }

    #[test]
    fn each_shape_reads_back() {
        let correspondents = two_correspondents();
        for header in [
            Header::Absent,
            Header::Unreadable,
            Header::Present(correspondents.clone()),
        ] {
            assert_eq!(
                decode_correspondents_header(&encode_correspondents_header(&header)),
                Some(header),
                "a header of correspondents"
            );
        }
        for header in [
            Header::Absent,
            Header::Unreadable,
            Header::Present(two_ids()),
        ] {
            assert_eq!(
                decode_message_ids_header(&encode_message_ids_header(&header)),
                Some(header),
                "a header of message identifiers"
            );
        }
        assert_eq!(
            decode_correspondents(&encode_correspondents(&correspondents)),
            Some(correspondents),
            "a list of correspondents"
        );
    }

    #[test]
    fn text_the_store_does_not_write_is_none() {
        let refused = [
            "not json",
            "",
            r#"{"x":1}"#,
            // Another shape.
            r#"{"present":["first@example.com"]}"#,
            // An unknown field.
            r#"{"present":[{"name":null,"address":{"valid":"a@example.com"},"x":1}]}"#,
            r#"{"present":[],"x":1}"#,
            // Text the domain would change: an address with white space, a name not in NFC.
            r#"{"present":[{"name":null,"address":{"valid":" a@example.com"}}]}"#,
            "{\"present\":[{\"name\":\"e\u{301}\",\"address\":{\"valid\":\"a@example.com\"}}]}",
        ];
        for text in refused {
            assert_eq!(
                decode_correspondents_header(text),
                None,
                "not a header of correspondents: {text}"
            );
        }
        for text in [
            "not json",
            r#"{"x":1}"#,
            r#"{"present":[]}"#,
            r#"{"present":[""]}"#,
            r#"{"present":[{"name":null,"address":{"valid":"a@example.com"}}]}"#,
        ] {
            assert_eq!(
                decode_message_ids_header(text),
                None,
                "not a header of message identifiers: {text}"
            );
        }
        for text in [
            "not json",
            r#"{"x":1}"#,
            r#""absent""#,
            r#"["a@example.com"]"#,
        ] {
            assert_eq!(
                decode_correspondents(text),
                None,
                "not a list of correspondents: {text}"
            );
        }
    }

    #[test]
    fn the_check_accepts_every_shape() {
        let correspondents = two_correspondents();
        for text in [
            encode_correspondents_header(&Header::Present(correspondents.clone())),
            encode_message_ids_header(&Header::Present(two_ids())),
            encode_correspondents(&correspondents),
            "not json".to_owned(),
        ] {
            fuzz_one(text.as_bytes());
        }
        fuzz_one(&[0xFF, 0xFE]);
    }
}
