// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Strategies for the mail entities, their envelopes and their correspondents.
//!
//! Collections are kept short, far below their bounds, so that a test drawing many entities stays
//! fast; the bounds have tests of their own.

use proptest::prelude::*;
use proptest::sample::subsequence;
use zganda_domain::entity::{
    Account, AccountParts, Attachments, Correspondent, CorrespondentAddress, Correspondents,
    Envelope, EnvelopeParts, Header, Identity, IdentityParts, Mailbox, MailboxParts, Message,
    MessageIdList, MessageIdValue, MessageMailboxes, MessageParts, Removal, Subscription, Thread,
    ThreadParts, UnreadableText,
};
use zganda_domain::number::{MessageSize, SortOrder};
use zganda_domain::service::Services;

use super::address::email_address;
use super::id::id;
use super::matching;
use super::number::{received_at, sent_at};
use super::registry::{keyword, mailbox_rights, mailbox_role};
use super::text::{account_name, display_name, mailbox_name, preview, subject, unicode_text};

/// Any set of services that is not empty.
fn services() -> impl Strategy<Value = Services> {
    let all: Vec<_> = Services::all().iter().collect();
    let count = all.len();
    subsequence(all, 1..=count).prop_map(|chosen| chosen.into_iter().collect())
}

/// Any account, built by [`Account::new`] from at least one service.
///
/// # Panics
///
/// When [`Account::new`] refuses parts with a service, which it must accept. The test that draws
/// the value then fails, instead of the value being left out.
pub fn account() -> impl Strategy<Value = Account> {
    (id(), account_name(), services()).prop_map(|(id, name, services)| {
        Account::new(AccountParts { id, name, services })
            .expect("an account with a service is an account")
    })
}

/// Any mailbox, built by [`Mailbox::new`], whose parent, when it has one, is another mailbox.
///
/// # Panics
///
/// When [`Mailbox::new`] refuses parts whose parent is not the mailbox itself, which it must
/// accept. The test that draws the value then fails, instead of the value being left out.
pub fn mailbox() -> impl Strategy<Value = Mailbox> {
    let any_subscription = prop_oneof![
        Just(Subscription::Subscribed),
        Just(Subscription::Unsubscribed)
    ];
    (
        id::<Mailbox>(),
        id(),
        proptest::option::of(id::<Mailbox>()),
        mailbox_name(),
        proptest::option::of(mailbox_role()),
        any::<u64>(),
        mailbox_rights(),
        any_subscription,
    )
        .prop_map(
            |(id, account, parent, name, role, sort_order, rights, subscription)| {
                Mailbox::new(MailboxParts {
                    id,
                    account,
                    parent: parent.filter(|candidate| *candidate != id),
                    name,
                    role,
                    sort_order: SortOrder::new(sort_order),
                    rights,
                    subscription,
                })
                .expect("a mailbox whose parent is another mailbox is a mailbox")
            },
        )
}

/// Any thread, built by [`Thread::new`].
pub fn thread() -> impl Strategy<Value = Thread> {
    (id(), id()).prop_map(|(id, account)| Thread::new(ThreadParts { id, account }))
}

/// Any field of a header holding values drawn from `present`, in each of its three forms.
fn header<T: Clone + core::fmt::Debug>(
    present: impl Strategy<Value = T>,
) -> impl Strategy<Value = Header<T>> {
    prop_oneof![
        1 => Just(Header::Absent),
        1 => Just(Header::Unreadable),
        3 => present.prop_map(Header::Present),
    ]
}

/// Any correspondent: a name or none, and a valid address or the raw text of an unreadable one.
pub fn correspondent() -> impl Strategy<Value = Correspondent> {
    let any_address = prop_oneof![
        3 => email_address().prop_map(CorrespondentAddress::Valid),
        1 => unicode_text().prop_map(|text| {
            CorrespondentAddress::Unreadable(UnreadableText::received(&text).into_value())
        }),
    ];
    (proptest::option::of(display_name()), any_address)
        .prop_map(|(name, address)| Correspondent::new(name, address))
}

/// Any list of up to three correspondents, built by [`Correspondents::new`].
///
/// # Panics
///
/// When [`Correspondents::new`] refuses three correspondents, which it must accept. The test that
/// draws the value then fails, instead of the value being left out.
fn correspondents() -> impl Strategy<Value = Correspondents> {
    proptest::collection::vec(correspondent(), 0..=3).prop_map(|list| {
        Correspondents::new(list).expect("three correspondents are within the bound")
    })
}

/// Any message identifier of printable ASCII, built by [`MessageIdValue::new`].
///
/// # Panics
///
/// When [`MessageIdValue::new`] refuses short text that is not empty, which it must accept. The
/// test that draws the value then fails, instead of the value being left out.
fn message_id_value() -> impl Strategy<Value = MessageIdValue> {
    matching("[!-~]{1,40}").prop_map(|text| {
        MessageIdValue::new(&text).expect("short text that is not empty is a message identifier")
    })
}

/// Any list of one to four message identifiers, built by [`MessageIdList::new`].
///
/// # Panics
///
/// When [`MessageIdList::new`] refuses one to four identifiers, which it must accept. The test
/// that draws the value then fails, instead of the value being left out.
fn message_id_list() -> impl Strategy<Value = MessageIdList> {
    proptest::collection::vec(message_id_value(), 1..=4).prop_map(|values| {
        MessageIdList::new(values).expect("one to four identifiers are a list of them")
    })
}

/// Any envelope, built by [`Envelope::new`], with each field in each of its three forms.
pub fn envelope() -> impl Strategy<Value = Envelope> {
    (
        header(correspondents()),
        header(correspondents()),
        header(correspondents()),
        header(correspondents()),
        header(correspondents()),
        header(correspondents()),
        header(subject()),
        header(sent_at()),
        header(message_id_value()),
        header(message_id_list()),
        header(message_id_list()),
    )
        .prop_map(
            |(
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
            )| {
                Envelope::new(EnvelopeParts {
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
                })
            },
        )
}

/// Any message, built by [`Message::new`], in one to four mailboxes and with up to four keywords.
///
/// # Panics
///
/// When [`Message::new`] refuses parts within its bounds, which it must accept. The test that
/// draws the value then fails, instead of the value being left out.
pub fn message() -> impl Strategy<Value = Message> {
    let any_mailboxes = proptest::collection::btree_set(id(), 1..=4).prop_map(|set| {
        MessageMailboxes::try_from_set(set).expect("a set of one to four mailboxes is not empty")
    });
    let any_attachments = prop_oneof![Just(Attachments::Present), Just(Attachments::Absent)];
    (
        id(),
        id(),
        id(),
        any_mailboxes,
        proptest::collection::btree_set(keyword(), 0..=4),
        any::<u64>(),
        received_at(),
        any_attachments,
        preview(),
        envelope(),
    )
        .prop_map(
            |(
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
            )| {
                Message::new(MessageParts {
                    id,
                    account,
                    thread,
                    mailboxes,
                    keywords,
                    size: MessageSize::new(size),
                    received_at,
                    attachments,
                    preview,
                    envelope,
                })
                .expect("a message within its bounds is a message")
            },
        )
}

/// Any identity, built by [`Identity::new`].
pub fn identity() -> impl Strategy<Value = Identity> {
    let any_removal = prop_oneof![Just(Removal::Allowed), Just(Removal::Refused)];
    (
        id(),
        id(),
        proptest::option::of(display_name()),
        email_address(),
        correspondents(),
        correspondents(),
        any_removal,
    )
        .prop_map(|(id, account, name, address, reply_to, bcc, removal)| {
            Identity::new(IdentityParts {
                id,
                account,
                name,
                address,
                reply_to,
                bcc,
                removal,
            })
        })
}
