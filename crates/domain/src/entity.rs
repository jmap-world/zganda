// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The mail entities: accounts, mailboxes, threads, messages and identities, shaped on the
//! objects of JMAP Mail (RFC 8621).
//!
//! Each entity is built from a struct of its parts, whose fields are public and hold no invariant
//! between them, by one constructor that checks what the parts cannot check alone and reports
//! every failure together. Fields are reached by accessors named after them.
//!
//! An entity's `Debug` form names its type and its identifier only, since its other fields hold
//! names, subjects and addresses, which are private content.
//!
//! What one value cannot know is not checked here: that a parent mailbox exists, that the
//! mailbox tree has no cycle, or that two mailboxes of an account do not share a role. The store,
//! which holds every value, checks those.

mod account;
mod envelope;
mod identity;
mod mailbox;
mod message;
mod thread;

pub use account::{Account, AccountError, AccountParts};
pub use envelope::{
    Correspondent, CorrespondentAddress, Correspondents, Envelope, EnvelopeError, EnvelopeParts,
    Header, MAX_CORRESPONDENTS, MAX_REFERENCES, MESSAGE_ID_MAX_OCTETS, MessageIdList,
    MessageIdValue, UNREADABLE_MAX_OCTETS, UnreadableText,
};
pub use identity::{Identity, IdentityParts, Removal};
pub use mailbox::{Mailbox, MailboxError, MailboxParts, Subscription};
pub use message::{
    Attachments, MAX_KEYWORDS, MAX_MAILBOXES_PER_MESSAGE, Message, MessageError, MessageMailboxes,
    MessageParts,
};
pub use thread::{Thread, ThreadParts};

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::address::EmailAddress;
    use crate::id::Id;
    use crate::number::{MessageSize, SortOrder};
    use crate::service::{Service, Services};
    use crate::text::{AccountName, DisplayName, MailboxName, Preview, Subject};

    fn id<K>(raw: u64) -> Id<K> {
        Id::from_raw(raw).unwrap()
    }

    fn secret_envelope() -> Envelope {
        let secret = Correspondents::new(vec![Correspondent::new(
            Some(DisplayName::typed("secret").unwrap()),
            CorrespondentAddress::Valid(EmailAddress::typed("secret@example.com").unwrap()),
        )])
        .unwrap();
        Envelope::new(EnvelopeParts {
            from: Header::Present(secret.clone()),
            sender: Header::Absent,
            reply_to: Header::Absent,
            to: Header::Present(secret),
            cc: Header::Absent,
            bcc: Header::Absent,
            subject: Header::Present(Subject::typed("secret").unwrap()),
            sent_at: Header::Unreadable,
            message_id: Header::Present(MessageIdValue::new("secret@example.com").unwrap()),
            in_reply_to: Header::Absent,
            references: Header::Absent,
        })
    }

    #[test]
    fn entity_debug_prints_only_the_type_and_identifier() {
        let account = Account::new(AccountParts {
            id: id(1),
            name: AccountName::typed("secret").unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap();
        let mailbox = Mailbox::new(MailboxParts {
            id: id(2),
            account: id(1),
            parent: None,
            name: MailboxName::typed("secret").unwrap(),
            role: None,
            sort_order: SortOrder::new(0),
            rights: crate::mailbox_right::MailboxRights::all(),
            subscription: Subscription::Subscribed,
        })
        .unwrap();
        let thread = Thread::new(ThreadParts {
            id: id(3),
            account: id(1),
        });
        let message = Message::new(MessageParts {
            id: id(4),
            account: id(1),
            thread: id(3),
            mailboxes: MessageMailboxes::new(id(2)),
            keywords: BTreeSet::new(),
            size: MessageSize::new(10),
            received_at: "2026-01-01T00:00:00Z".parse().unwrap(),
            attachments: Attachments::Absent,
            preview: Preview::typed("secret").unwrap(),
            envelope: secret_envelope(),
        })
        .unwrap();
        let identity = Identity::new(IdentityParts {
            id: id(5),
            account: id(1),
            name: Some(DisplayName::typed("secret").unwrap()),
            address: EmailAddress::typed("secret@example.com").unwrap(),
            reply_to: Correspondents::new(Vec::new()).unwrap(),
            bcc: Correspondents::new(Vec::new()).unwrap(),
            removal: Removal::Allowed,
        });
        let cases = [
            (format!("{account:?}"), "Account { id: Id(1), .. }"),
            (format!("{mailbox:?}"), "Mailbox { id: Id(2), .. }"),
            (format!("{thread:?}"), "Thread { id: Id(3), .. }"),
            (format!("{message:?}"), "Message { id: Id(4), .. }"),
            (format!("{identity:?}"), "Identity { id: Id(5), .. }"),
        ];
        for (written, expected) in cases {
            assert_eq!(
                written, expected,
                "only the type and identifier are written"
            );
        }
        let envelope = format!("{:?}", message.envelope());
        assert!(
            !envelope.contains("secret"),
            "an envelope's debug form holds no content either"
        );
    }
}
