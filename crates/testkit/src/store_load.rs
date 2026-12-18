// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Generated mail loaded into a store through its writer, as a first synchronisation writes it.
//!
//! Identifiers are assigned for the server's references, then one batch is committed for each
//! page of messages.
//!
//! The generator gives messages only, so what a server would also send is made up here: one
//! account with the mail service, a mailbox for each of the generator's roles, a thread for each
//! message that starts a reply chain, and one identity. Each message's server reference is its
//! index in the corpus, and its thread's is the index of the message that started the chain.
//!
//! Only the store's calls are timed. Generating a page takes longer than storing it, and is not
//! what a synchronisation costs.

use core::fmt;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use nonempty_collections::NEBTreeSet;
use zganda_domain::address::EmailAddress;
use zganda_domain::cursor::{Cursor, CursorKey, CursorScope};
use zganda_domain::entity::{
    Account, AccountParts, Attachments, Correspondent, CorrespondentAddress, Correspondents,
    Envelope, EnvelopeParts, Header, Identity, IdentityParts, Mailbox, MailboxParts, Message,
    MessageIdList, MessageIdValue, MessageParts, Removal, Subscription, Thread, ThreadParts,
};
use zganda_domain::id::Id;
use zganda_domain::keyword::Keyword;
use zganda_domain::mailbox_right::MailboxRights;
use zganda_domain::mailbox_role::MailboxRole;
use zganda_domain::number::{MessageSize, SortOrder};
use zganda_domain::server_ref::ServerRef;
use zganda_domain::service::{Service, Services};
use zganda_domain::text::{AccountName, DisplayName, MailboxName, Preview, Subject};
use zganda_domain::time::{ReceivedAt, SentAt};
use zganda_mailgen::record::MAILBOXES;
use zganda_mailgen::{Address, Corpus, Leaf, Mix, Part, Record, thread};
use zganda_store::{AssignList, Batch, Operation, Store, StoreError, Writer};

/// The messages of one batch. A page puts at most this many messages and as many threads, well
/// inside the bound on a batch's operations.
pub const PAGE: u64 = 1_000;

/// The characters of the first text part a message's preview holds.
pub const PREVIEW_CHARACTERS: usize = 256;

/// The scope of the cursor each batch writes: the JMAP data type the messages are.
pub const CURSOR_SCOPE: &[u8] = b"Email";

/// The name of a store's database file in its directory.
const FILE_NAME: &str = "zganda.sqlite3";

/// The name of the database's log file in the store's directory.
const LOG_FILE_NAME: &str = "zganda.sqlite3-wal";

/// The server reference of the one identity.
const IDENTITY_REFERENCE: &[u8] = b"identity";

/// What a load wrote and how long the store took to write it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadReport {
    /// The messages put.
    pub messages: u64,
    /// The batches committed.
    pub batches: u64,
    /// The time spent in [`Writer::assign`], added up.
    pub assign: Duration,
    /// The time spent in [`Writer::commit`], added up.
    pub commit: Duration,
    /// The length of the database file once the last batch committed, 0 when it cannot be read.
    pub database_octets: u64,
    /// The length of the log file once the last batch committed, 0 when there is none.
    pub log_octets: u64,
}

/// Why a load stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// The store failed or refused a batch.
    Store(StoreError),
    /// The domain refused a value made from the record of message `index`: the generator makes
    /// something the domain does not accept, which is a finding about one of the two.
    Domain {
        /// The index of the message in the corpus.
        index: u64,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(error) => write!(f, "the store: {error}"),
            Self::Domain { index } => {
                write!(f, "the domain refused a value of message {index}")
            }
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store(error) => Some(error),
            Self::Domain { index: _ } => None,
        }
    }
}

impl From<StoreError> for LoadError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

/// Puts messages `0..messages` of the corpus of `seed` and `mix` into `store`, whose database
/// is in `directory`, one batch of [`PAGE`] messages at a time.
///
/// The first batch also puts the account, its mailboxes and its identity. Each batch writes the
/// cursor of the account's messages, whose value is the index of the batch's last message as
/// eight big-endian octets.
///
/// # Errors
///
/// [`LoadError::Store`] when the store fails, and [`LoadError::Domain`] when the domain refuses
/// a value made from a record. The batches committed before stay committed.
///
/// # Panics
///
/// When the domain refuses one of the fixed values of the account, a mailbox or the identity,
/// which it accepts.
pub fn load(
    store: &Store,
    directory: &Path,
    seed: u64,
    mix: &Mix,
    messages: u64,
) -> Result<LoadReport, LoadError> {
    let corpus = Corpus::new(seed, mix.clone());
    let writer = store.writer();
    let mut timer = Timer::default();
    let account = writer.assign_account()?;
    let mailboxes = timer.assign(&writer, account, &mailbox_references())?;
    let identity = timer
        .assign(&writer, account, &one(IDENTITY_REFERENCE))?
        .first()
        .copied()
        .expect("one reference, one identifier");
    let mut first = setup(account, &mailboxes, identity);
    let key = cursor_key(account);
    let mut batches = 0_u64;
    let mut start = 0_u64;
    while start < messages || batches == 0 {
        let end = start.saturating_add(PAGE).min(messages);
        let page: Vec<Generated> = (start..end)
            .map(|index| generate(&corpus, seed, mix, index))
            .collect();
        let message_ids = timer.assign(
            &writer,
            account,
            &references(page.iter().map(|generated| generated.record.index)),
        )?;
        let thread_ids = timer.assign(
            &writer,
            account,
            &references(page.iter().map(|generated| generated.root)),
        )?;
        let mut operations = core::mem::take(&mut first);
        for ((generated, id), thread_id) in page.iter().zip(message_ids).zip(thread_ids) {
            if generated.root == generated.record.index {
                operations.push(Operation::PutThread(Thread::new(ThreadParts {
                    id: thread_id,
                    account,
                })));
            }
            let in_mailbox = mailboxes
                .get(role_position(generated.record.mailbox))
                .copied()
                .expect("a mailbox for every role");
            let message = message(generated, id, account, thread_id, in_mailbox).ok_or(
                LoadError::Domain {
                    index: generated.record.index,
                },
            )?;
            operations.push(Operation::PutMessage(Box::new(message)));
        }
        timer.commit(&writer, batch(operations, &key, end.saturating_sub(1)))?;
        batches = batches.saturating_add(1);
        start = end;
    }
    Ok(LoadReport {
        messages,
        batches,
        assign: timer.assign,
        commit: timer.commit,
        database_octets: length(&directory.join(FILE_NAME)),
        log_octets: length(&directory.join(LOG_FILE_NAME)),
    })
}

/// The key of the cursor of `account`'s messages.
///
/// # Panics
///
/// When [`CursorScope::from_bytes`] refuses [`CURSOR_SCOPE`], which is within its bound.
fn cursor_key(account: Id<Account>) -> CursorKey {
    CursorKey::new(
        account,
        Service::MailStore,
        CursorScope::from_bytes(CURSOR_SCOPE).expect("the scope is within its bound"),
    )
}

/// The batch of `operations` that sets the cursor of `key` to message `last`.
///
/// # Panics
///
/// When the batch is over its bounds, which a page and the account's values are not.
fn batch(operations: Vec<Operation>, key: &CursorKey, last: u64) -> Batch {
    let cursor = Cursor::from_bytes(&last.to_be_bytes()).expect("eight octets are a cursor");
    Batch::new(operations, vec![(key.clone(), cursor)])
        .expect("a page and the account's values are within a batch's bounds")
}

/// The time spent in the store's calls, added up.
#[derive(Default)]
struct Timer {
    assign: Duration,
    commit: Duration,
}

impl Timer {
    /// Assigns `references` in `account`, adding the call's time.
    fn assign<K: zganda_store::Synced>(
        &mut self,
        writer: &Writer,
        account: Id<Account>,
        references: &AssignList<K>,
    ) -> Result<Vec<Id<K>>, StoreError> {
        let started = Instant::now();
        let ids = writer.assign(account, references);
        self.assign = self.assign.saturating_add(started.elapsed());
        ids
    }

    /// Commits `batch`, adding the call's time.
    fn commit(&mut self, writer: &Writer, batch: Batch) -> Result<(), StoreError> {
        let started = Instant::now();
        let committed = writer.commit(batch);
        self.commit = self.commit.saturating_add(started.elapsed());
        committed.map(drop)
    }
}

/// What a page keeps of a generated message: no bytes, which the store does not hold.
struct Generated {
    record: Record,
    /// The index of the message that started the message's reply chain: its own for a message
    /// that starts one.
    root: u64,
    preview: String,
    attachments: Attachments,
}

/// Message `index` of `corpus`, whose seed and mix are `seed` and `mix`.
fn generate(corpus: &Corpus, seed: u64, mix: &Mix, index: u64) -> Generated {
    let generated = corpus.message(index);
    // The chain lists the messages above, nearest first, so the last is the one that started it.
    let root = thread::chain(seed, mix, index)
        .last()
        .copied()
        .unwrap_or(index);
    let leaves = leaves_of(&generated.record.body);
    let preview = leaves
        .iter()
        .zip(&generated.leaves)
        .find(|(leaf, _)| leaf.content_type.starts_with("text/"))
        .map_or_else(String::new, |(_, content)| {
            String::from_utf8_lossy(content)
                .chars()
                .take(PREVIEW_CHARACTERS)
                .collect()
        });
    let attachments = if leaves.iter().any(|leaf| leaf.file_name.is_some()) {
        Attachments::Present
    } else {
        Attachments::Absent
    };
    Generated {
        record: generated.record,
        root,
        preview,
        attachments,
    }
}

/// The leaves of `part`, depth first: the order of a generated message's leaf contents.
fn leaves_of(part: &Part) -> Vec<&Leaf> {
    match part {
        Part::Leaf(leaf) => vec![leaf],
        Part::Multipart { subtype: _, parts } => parts.iter().flat_map(leaves_of).collect(),
    }
}

/// The message `generated` describes, or none when the domain refuses a value made from it.
fn message(
    generated: &Generated,
    id: Id<Message>,
    account: Id<Account>,
    thread_id: Id<Thread>,
    mailbox: Id<Mailbox>,
) -> Option<Message> {
    let record = &generated.record;
    let date = rfc3339(record.date)?;
    let keywords = record
        .keywords
        .iter()
        .map(|keyword| Keyword::typed(keyword.as_str()).ok())
        .collect::<Option<BTreeSet<Keyword>>>()?;
    Message::new(MessageParts {
        id,
        account,
        thread: thread_id,
        mailboxes: NEBTreeSet::new(mailbox),
        keywords,
        size: MessageSize::new(record.size),
        received_at: date.parse::<ReceivedAt>().ok()?,
        attachments: generated.attachments,
        preview: Preview::typed(&generated.preview).ok()?,
        envelope: envelope(record, &date)?,
    })
    .ok()
}

/// The envelope of `record`, sent at `date`, the RFC 3339 text of its `Date`.
fn envelope(record: &Record, date: &str) -> Option<Envelope> {
    let in_reply_to = match &record.in_reply_to {
        Some(parent) => {
            Header::Present(MessageIdList::new(vec![MessageIdValue::new(parent).ok()?]).ok()?)
        }
        None => Header::Absent,
    };
    let references = if record.references.is_empty() {
        Header::Absent
    } else {
        let values = record
            .references
            .iter()
            .map(|reference| MessageIdValue::new(reference).ok())
            .collect::<Option<Vec<_>>>()?;
        Header::Present(MessageIdList::new(values).ok()?)
    };
    Some(Envelope::new(EnvelopeParts {
        from: Header::Present(correspondents(core::slice::from_ref(&record.from))?),
        sender: Header::Absent,
        reply_to: Header::Absent,
        to: Header::Present(correspondents(&record.to)?),
        cc: if record.cc.is_empty() {
            Header::Absent
        } else {
            Header::Present(correspondents(&record.cc)?)
        },
        bcc: Header::Absent,
        subject: Header::Present(Subject::typed(&record.subject).ok()?),
        sent_at: Header::Present(date.parse::<SentAt>().ok()?),
        message_id: Header::Present(MessageIdValue::new(&record.message_id).ok()?),
        in_reply_to,
        references,
    }))
}

/// `addresses` as correspondents, or none when the domain refuses a name or an address.
fn correspondents(addresses: &[Address]) -> Option<Correspondents> {
    let each = addresses
        .iter()
        .map(|address| {
            Some(Correspondent::new(
                Some(DisplayName::typed(&address.name).ok()?),
                CorrespondentAddress::Valid(EmailAddress::typed(&address.email).ok()?),
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Correspondents::new(each).ok()
}

/// The seconds in a day.
const DAY_SECONDS: u64 = 86_400;

/// The RFC 3339 text, in UTC, of `seconds` after 1970-01-01T00:00:00Z: none before that instant
/// and after the year 9999, which four digits cannot write.
///
/// The date is found by Howard Hinnant's `civil_from_days`: days are counted from 0000-03-01,
/// so that the leap day falls last in its year, and in eras of 400 years, which every Gregorian
/// era is in length.
fn rfc3339(unix_seconds: i64) -> Option<String> {
    /// The days from 0000-03-01 to 1970-01-01.
    const EPOCH_DAYS: u64 = 719_468;
    /// The days of a 400-year era.
    const ERA_DAYS: u64 = 146_097;
    let seconds = u64::try_from(unix_seconds).ok()?;
    let time = seconds.rem_euclid(DAY_SECONDS);
    let days = seconds.div_euclid(DAY_SECONDS).checked_add(EPOCH_DAYS)?;
    let era = days.div_euclid(ERA_DAYS);
    let day_of_era = days.rem_euclid(ERA_DAYS);
    // Every fourth year has a leap day, but not every hundredth, except every four hundredth.
    let year_of_era = day_of_era
        .strict_sub(day_of_era.div_euclid(1_460))
        .strict_add(day_of_era.div_euclid(36_524))
        .strict_sub(day_of_era.div_euclid(ERA_DAYS.strict_sub(1)))
        .div_euclid(365);
    let day_of_year = day_of_era.strict_sub(
        year_of_era
            .strict_mul(365)
            .strict_add(year_of_era.div_euclid(4))
            .strict_sub(year_of_era.div_euclid(100)),
    );
    // Months from March, whose lengths repeat every five months as 31, 30, 31, 30, 31: 153 days.
    let month_from_march = day_of_year.strict_mul(5).strict_add(2).div_euclid(153);
    let day = day_of_year
        .strict_sub(month_from_march.strict_mul(153).strict_add(2).div_euclid(5))
        .strict_add(1);
    let (month, year_after) = if month_from_march < 10 {
        (month_from_march.strict_add(3), 0)
    } else {
        (month_from_march.strict_sub(9), 1)
    };
    let year = era
        .checked_mul(400)?
        .checked_add(year_of_era)?
        .checked_add(year_after)?;
    if year > 9_999 {
        return None;
    }
    let hour = time.div_euclid(3_600);
    let minute = time.rem_euclid(3_600).div_euclid(60);
    let second = time.rem_euclid(60);
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"
    ))
}

/// The position of `role` among the generator's mailboxes, the order of the identifiers the
/// mailboxes are assigned.
fn role_position(role: zganda_mailgen::Mailbox) -> usize {
    MAILBOXES
        .iter()
        .position(|each| *each == role)
        .expect("every role is among the mailboxes")
}

/// The server references of the mailboxes: each role's name.
fn mailbox_references() -> AssignList<Mailbox> {
    AssignList::new(
        MAILBOXES
            .iter()
            .map(|role| {
                ServerRef::from_bytes(role.as_str().as_bytes())
                    .expect("a role's name is a server reference")
            })
            .collect(),
    )
    .expect("six references are within the bound")
}

/// The list of the one reference `octets`.
fn one<K: zganda_store::Synced>(octets: &[u8]) -> AssignList<K> {
    AssignList::new(vec![
        ServerRef::from_bytes(octets).expect("a short reference is a server reference"),
    ])
    .expect("one reference is within the bound")
}

/// The server references of `indices`, each eight big-endian octets.
fn references<K: zganda_store::Synced>(indices: impl Iterator<Item = u64>) -> AssignList<K> {
    AssignList::new(
        indices
            .map(|index| {
                ServerRef::from_bytes(&index.to_be_bytes())
                    .expect("eight octets are a server reference")
            })
            .collect(),
    )
    .expect("a page is within the bound")
}

/// The operations that put the account, its mailboxes and its identity.
fn setup(
    account: Id<Account>,
    mailboxes: &[Id<Mailbox>],
    identity: Id<Identity>,
) -> Vec<Operation> {
    let mut operations = vec![Operation::PutAccount(
        Account::new(AccountParts {
            id: account,
            name: AccountName::typed("Generated").expect("the account's name is a name"),
            services: Services::only(Service::MailStore),
        })
        .expect("an account with a service is an account"),
    )];
    for ((role, id), order) in MAILBOXES.iter().zip(mailboxes).zip(0_u64..) {
        operations.push(Operation::PutMailbox(
            Mailbox::new(MailboxParts {
                id: *id,
                account,
                parent: None,
                name: MailboxName::typed(role.as_str()).expect("a role's name is a name"),
                role: Some(MailboxRole::typed(role.as_str()).expect("a role's name is a role")),
                sort_order: SortOrder::new(order),
                rights: MailboxRights::all(),
                subscription: Subscription::Subscribed,
            })
            .expect("a mailbox at the top is a mailbox"),
        ));
    }
    operations.push(Operation::PutIdentity(Identity::new(IdentityParts {
        id: identity,
        account,
        name: Some(DisplayName::typed("Generated").expect("the identity's name is a name")),
        address: EmailAddress::typed("generated@example.org").expect("the address is valid"),
        reply_to: Correspondents::new(Vec::new()).expect("no correspondents are within the bound"),
        bcc: Correspondents::new(Vec::new()).expect("no correspondents are within the bound"),
        removal: Removal::Allowed,
    })));
    operations
}

/// The length of the file at `path`, or 0 when it cannot be read.
fn length(path: &Path) -> u64 {
    fs::metadata(path).map_or(0, |metadata| metadata.len())
}
