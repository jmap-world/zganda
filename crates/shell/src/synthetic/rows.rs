// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Sample rows computed from their identifier alone, built through the domain's constructors.
//!
//! The texts rotate through fixed samples in several scripts and both directions, so that a view
//! meets right-to-left, mixed-direction, CJK and Devanagari text, and a subject that is HTML. No
//! sample names a real person or a real address: every address is under `example.org`.

use std::collections::BTreeSet;

use zganda_domain::address::EmailAddress;
use zganda_domain::entity::{
    Attachments, Correspondent, CorrespondentAddress, Correspondents, Envelope, EnvelopeParts,
    Header, Mailbox, MailboxParts, Message, MessageMailboxes, MessageParts, Subscription,
};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::mailbox_right::MailboxRights;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_domain::number::{MessageSize, SortOrder};
use zganda_domain::text::{DisplayName, MailboxName, Preview, Subject};
use zganda_domain::time::ReceivedAt;

/// The senders' display names: Latin, Arabic, Hebrew, mixed directions, Chinese, Japanese,
/// Devanagari and Korean.
pub const SENDERS: [&str; 8] = [
    "Alex Morgan",
    "ليلى منصور",
    "נועה כהן",
    "Omar عمر (Support)",
    "王小明",
    "山田花子",
    "प्रिया शर्मा",
    "김민준",
];

/// The subjects, in the same scripts as [`SENDERS`], with text of both directions in one subject
/// and one subject that is HTML with an image, which a view must show as plain text.
pub const SUBJECTS: [&str; 9] = [
    "Quarterly planning notes",
    "اجتماع الفريق يوم الأحد",
    "עדכון לגבי הפרויקט",
    "Re: الميزانية for Q3 review",
    "Release 2.1 ships עם תיקונים",
    "会议纪要：第三季度",
    "週末の予定について",
    "बैठक का सारांश",
    "<b>Monthly report</b> <img src=\"http://example.com/x.png\">",
];

/// The previews of the body.
const PREVIEWS: [&str; 4] = [
    "Please find the notes from today attached.",
    "شكراً على ردك السريع.",
    "תודה, נדבר מחר.",
    "详情请见附件。",
];

/// The mailboxes' names, in several scripts.
pub const MAILBOX_NAMES: [&str; 7] = [
    "Projects",
    "أرشيف",
    "ארכיון",
    "项目",
    "プロジェクト",
    "परियोजनाएँ",
    "Receipts 2026",
];

/// How many mailboxes each mailbox of the sample forest holds directly.
const BRANCHING: u64 = 3;

/// How many mailboxes one tree of the sample forest holds: one, three, nine, 27 and 81, so that
/// each tree is five levels deep.
const TREE_SIZE: u64 = 121;

/// The rows the dates are spread over, newest first; identifiers past it start again at the
/// newest.
const DATED_ROWS: u64 = 1_000_000;

/// The days the dates go back: 24 months of 28 days, a little less than two years, so that a
/// date is written without a calendar.
const DATED_DAYS: u64 = 672;

/// The days in each month a date falls in; every month has them.
const MONTH_DAYS: u64 = 28;

/// The month the newest date falls in, counted in months since year 0: November 2026, so that
/// every date is in the past of the time the samples were written.
const NEWEST_MONTH: u64 = 2026 * 12 + 10;

/// The account every sample row belongs to.
fn account<K>() -> Id<K> {
    Id::from_raw(1).expect("one is not zero")
}

/// `raw` modulo `modulus`, which is not zero.
const fn rem(raw: u64, modulus: u64) -> u64 {
    raw.checked_rem(modulus)
        .expect("a modulus of the sample rows is not zero")
}

/// The item of `items` that `raw` falls on, cycling.
fn pick<T: Copy>(items: &[T], raw: u64) -> T {
    let len = u64::try_from(items.len()).expect("a sample list is short");
    let index = usize::try_from(rem(raw, len)).expect("an index below a short list's length");
    *items.get(index).expect("an index below the length")
}

/// The time of reception of the row numbered `raw`, from one: rows lower in number are newer,
/// and the dates of [`DATED_ROWS`] rows go back [`DATED_DAYS`] days.
fn received_at(raw: u64) -> ReceivedAt {
    let place = rem(raw.saturating_sub(1), DATED_ROWS);
    let days_back = place
        .saturating_mul(DATED_DAYS)
        .checked_div(DATED_ROWS)
        .expect("the dated rows are not zero");
    let months = NEWEST_MONTH.saturating_sub(days_back.div_euclid(MONTH_DAYS));
    let year = months.div_euclid(12);
    let month = rem(months, 12).saturating_add(1);
    let day = MONTH_DAYS.saturating_sub(rem(days_back, MONTH_DAYS));
    let (hour, minute, second) = (rem(raw, 24), rem(raw, 60), rem(raw.div_euclid(60), 60));
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
        .parse()
        .expect("a date of the last two years is a time of reception")
}

/// The sender of the row numbered `raw`.
fn from(raw: u64) -> Correspondents {
    let name = DisplayName::typed(pick(&SENDERS, raw)).expect("a sample name is a display name");
    let address = EmailAddress::typed(&format!("sender{}@example.org", rem(raw, 100)))
        .expect("a sample address is an address");
    Correspondents::new(vec![Correspondent::new(
        Some(name),
        CorrespondentAddress::Valid(address),
    )])
    .expect("one correspondent is within the bound")
}

/// The keyword `text`, which is a known one.
fn keyword(text: &str) -> Keyword {
    Keyword::typed(text).expect("a known keyword")
}

/// The message of identifier `id`, its content computed from the identifier alone.
///
/// # Panics
///
/// When a sample text is refused by its constructor, which `every_sample_text_builds` checks
/// does not happen.
#[must_use]
pub fn message(id: Id<Message>) -> Message {
    message_with(id, false)
}

/// The message of identifier `id`, with its flag turned over when `flip_flag` is true: what the
/// source shows of a row it has changed.
///
/// # Panics
///
/// As [`message`] does.
#[must_use]
pub fn message_with(id: Id<Message>, flip_flag: bool) -> Message {
    sample(id, account(), flip_flag, false)
}

/// The message of identifier `id` in `mailbox`.
///
/// # Panics
///
/// As [`message`] does.
#[must_use]
pub fn message_in(id: Id<Message>, mailbox: Id<Mailbox>) -> Message {
    sample(id, mailbox, false, false)
}

/// [`message_in`]'s message once it has been read: the same but for the `$seen` keyword.
///
/// # Panics
///
/// As [`message`] does.
#[must_use]
pub fn seen_message_in(id: Id<Message>, mailbox: Id<Mailbox>) -> Message {
    sample(id, mailbox, false, true)
}

/// The message of identifier `id` in `mailbox`, with its flag turned over when `flip_flag` is true,
/// and read when `seen` is true even if the sample is unread.
fn sample(id: Id<Message>, mailbox: Id<Mailbox>, flip_flag: bool, seen: bool) -> Message {
    let raw = id.get().get();
    let mut keywords = BTreeSet::new();
    // One message in four is unread.
    if seen || rem(raw, 4) != 0 {
        let _: bool = keywords.insert(keyword("$seen"));
    }
    // One message in thirteen is flagged, before the flip.
    if (rem(raw, 13) == 0) != flip_flag {
        let _: bool = keywords.insert(keyword("$flagged"));
    }
    let attachments = if rem(raw, 7) == 0 {
        Attachments::Present
    } else {
        Attachments::Absent
    };
    let envelope = Envelope::new(EnvelopeParts {
        from: Header::Present(from(raw)),
        sender: Header::Absent,
        reply_to: Header::Absent,
        to: Header::Absent,
        cc: Header::Absent,
        bcc: Header::Absent,
        subject: Header::Present(
            Subject::typed(pick(&SUBJECTS, raw)).expect("a sample subject is a subject"),
        ),
        sent_at: Header::Absent,
        message_id: Header::Absent,
        in_reply_to: Header::Absent,
        references: Header::Absent,
    });
    Message::new(MessageParts {
        id,
        account: account(),
        thread: Id::from_raw(raw).expect("an identifier is not zero"),
        mailboxes: MessageMailboxes::try_from_set(BTreeSet::from([mailbox]))
            .expect("a set of one mailbox is not empty"),
        keywords,
        size: MessageSize::new(rem(raw, 4_096).saturating_mul(64).saturating_add(2_048)),
        received_at: received_at(raw),
        attachments,
        preview: Preview::typed(pick(&PREVIEWS, raw)).expect("a sample preview is a preview"),
        envelope,
    })
    .expect("a message in one mailbox with two keywords is a message")
}

/// The parent of mailbox `id` in the sample forest: trees of `TREE_SIZE` mailboxes, each
/// mailbox holding up to `BRANCHING` others, so that no tree is more than five levels deep.
///
/// # Panics
///
/// Never: the parent's identifier is at least the first of its tree, which is not zero.
#[must_use]
pub fn parent(id: Id<Mailbox>) -> Option<Id<Mailbox>> {
    let raw = id.get().get();
    let place = rem(raw.saturating_sub(1), TREE_SIZE);
    let first = raw.saturating_sub(place);
    // In a tree numbered from 0, the mailbox at `place` sits under the one at
    // `(place - 1) / BRANCHING`, as in a heap.
    let above = place.checked_sub(1)?.div_euclid(BRANCHING);
    Some(Id::from_raw(first.saturating_add(above)).expect("a sum with a positive identifier"))
}

/// The mailbox of identifier `id` under `parent`, its name computed from the identifier. The
/// first mailbox of all is the inbox.
///
/// # Panics
///
/// When a sample name is refused by its constructor, or when `parent` is `id` itself.
#[must_use]
pub fn mailbox(id: Id<Mailbox>, parent: Option<Id<Mailbox>>) -> Mailbox {
    let raw = id.get().get();
    let role = (raw == 1).then(|| MailboxRole::typed("inbox").expect("a known role"));
    Mailbox::new(MailboxParts {
        id,
        account: account(),
        parent,
        name: MailboxName::typed(pick(&MAILBOX_NAMES, raw))
            .expect("a sample name is a mailbox name"),
        role,
        sort_order: SortOrder::new(raw),
        rights: MailboxRights::all(),
        subscription: Subscription::Subscribed,
    })
    .expect("a sample mailbox is not its own parent")
}
