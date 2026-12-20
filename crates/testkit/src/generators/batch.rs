// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scripts of steps against a store, and the session that runs them.
//!
//! A script names slots, not identifiers: two accounts, and six slots of each other kind. A
//! [`Session`] turns a slot into the identifier the store assigned to it, assigning one first
//! where the slot has none. Slots are few, so a script often names the same entity again: it
//! puts a value the entity already has, destroys what an entity still names, moves a message to
//! another thread, makes parents that form a cycle, or puts an entity in another account than
//! its identifier's.
//!
//! The values put are few as well: each kind has [`VARIANTS`] values, drawn once from the
//! entity strategies with a fixed seed, so that a put of an unchanged value is common.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, Permissions};
use std::path::Path;
use std::sync::LazyLock;

use nonempty_collections::NEBTreeSet;
use proptest::prelude::*;
use proptest::strategy::ValueTree as _;
use proptest::test_runner::TestRunner;
use tempfile::TempDir;
use zganda_domain::cursor::{Cursor, CursorKey, CursorScope};
use zganda_domain::entity::{
    Account, AccountParts, Identity, IdentityParts, Mailbox, MailboxParts, Message, MessageParts,
    Thread, ThreadParts,
};
use zganda_domain::id::Id;
use zganda_domain::kind::Kind;
use zganda_domain::server_ref::ServerRef;
use zganda_domain::service::Service;
use zganda_store::{
    AssignList, Batch, Operation, Reader, Refusal, Store, StoreError, Synced, Writer,
};

use super::entity::{account, identity, mailbox, message};
use crate::store_oracle::{State, cursors, state};

/// The number of account slots.
pub const ACCOUNT_SLOTS: u8 = 2;

/// The number of slots of each kind but the account: [`SLOTS_PER_ACCOUNT`] for each account
/// slot. Slots 0 to 2 are of the first account's identifiers, 3 to 5 of the second's.
pub const SLOTS: u8 = 6;

/// The number of slots of each kind whose identifiers are of one account.
pub const SLOTS_PER_ACCOUNT: u8 = 3;

/// A name that names no slot: a mailbox with it as its parent is at the top.
pub const NO_SLOT: u8 = SLOTS;

/// The number of values each kind is put with.
pub const VARIANTS: u8 = 3;

/// The number of cursor keys a script writes: two accounts, two services and two scopes.
pub const CURSOR_KEYS: u8 = 8;

/// The number of cursor keys of each account slot: keys 0 to 3 are of the first, 4 to 7 of the
/// second.
const KEYS_PER_ACCOUNT: u8 = 4;

/// One step of a script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Assign identifiers to the server references of `slots`, of `kind`, in the account slot
    /// `account`. A slot past [`SLOTS`] is a reference no batch names.
    Assign {
        /// The kind of the references.
        kind: Kind,
        /// The account slot.
        account: u8,
        /// The slots whose references are assigned, in order.
        slots: Vec<u8>,
    },
    /// Commit a batch of these intents, and of each cursor key's new value.
    Commit(Vec<Intent>, Vec<(u8, Vec<u8>)>),
    /// Close the store and open it again.
    Reopen,
}

/// One operation of a batch, naming slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    /// Put the entity of `slot`.
    Put {
        /// The entity's kind.
        kind: Kind,
        /// The entity's slot: an account slot when `kind` is the account.
        slot: u8,
        /// The account slot the value names as its account. Each slot's identifier is of one
        /// account, so another account here is a put the store refuses.
        account: u8,
        /// Which of the kind's few values is put.
        variant: u8,
        /// The slots the value names, or [`NO_SLOT`]: a mailbox's parent first; a message's
        /// thread, then its mailboxes.
        names: [u8; 3],
    },
    /// Destroy the entity of `slot`.
    Destroy {
        /// The entity's kind.
        kind: Kind,
        /// The entity's slot.
        slot: u8,
    },
}

impl Intent {
    /// The kind and slot of the entity the intent names.
    const fn entity(self) -> (Kind, u8) {
        match self {
            Self::Put {
                kind,
                slot,
                account: _,
                variant: _,
                names: _,
            }
            | Self::Destroy { kind, slot } => (kind, slot),
        }
    }
}

/// The account slot whose identifiers include those of `slot`.
const fn home(slot: u8) -> u8 {
    if slot < SLOTS_PER_ACCOUNT { 0 } else { 1 }
}

/// The account slot other than `account`.
const fn other(account: u8) -> u8 {
    if account == 0 { 1 } else { 0 }
}

/// The slots of the identifiers of account slot `account`.
const fn slots_of(account: u8) -> core::ops::Range<u8> {
    if account == 0 {
        0..SLOTS_PER_ACCOUNT
    } else {
        SLOTS_PER_ACCOUNT..SLOTS
    }
}

/// Any kind but the account, messages and mailboxes most often.
fn synced_kind() -> impl Strategy<Value = Kind> {
    prop_oneof![
        3 => Just(Kind::Mailbox),
        2 => Just(Kind::Thread),
        4 => Just(Kind::Message),
        1 => Just(Kind::Identity),
    ]
}

/// A slot that an entity of account slot `account` names: of the same account mostly, of the
/// other sometimes, and, when `none` allows, no slot.
fn name(account: u8, none: bool) -> BoxedStrategy<u8> {
    let none_weight = if none { 2 } else { 0 };
    prop_oneof![
        10 => slots_of(account),
        1 => slots_of(other(account)),
        none_weight => Just(NO_SLOT),
    ]
    .boxed()
}

/// A put of the entity of `kind` in `slot`, of the slot's own account mostly.
fn put(kind: Kind, slot: u8) -> impl Strategy<Value = Intent> {
    let home = home(slot);
    (
        prop_oneof![15 => Just(home), 1 => Just(other(home))],
        0..VARIANTS,
    )
        .prop_flat_map(move |(account, variant)| {
            // A message always names a thread and a mailbox; only a mailbox's parent may be none.
            let none = kind != Kind::Message;
            [
                name(account, none),
                name(account, none),
                name(account, none),
            ]
            .prop_map(move |names| Intent::Put {
                kind,
                slot,
                account,
                variant,
                names,
            })
        })
}

/// Any intent: puts mostly, destroys of any kind, and rarely an account's. A batch that changes
/// an account waits for the disk, which costs far more than the rest of a batch, and the store
/// refuses to destroy an account while anything is assigned in it.
fn intent() -> impl Strategy<Value = Intent> {
    prop_oneof![
        1 => (0..ACCOUNT_SLOTS, 0..VARIANTS).prop_map(|(slot, variant)| Intent::Put {
            kind: Kind::Account,
            slot,
            account: slot,
            variant,
            names: [NO_SLOT; 3],
        }),
        100 => (synced_kind(), 0..SLOTS).prop_flat_map(|(kind, slot)| put(kind, slot)),
        30 => (synced_kind(), 0..SLOTS).prop_map(|(kind, slot)| Intent::Destroy { kind, slot }),
        1 => (0..ACCOUNT_SLOTS).prop_map(|slot| Intent::Destroy {
            kind: Kind::Account,
            slot,
        }),
    ]
}

/// Any step: commits mostly, of up to six intents and two cursors whose values are few, and
/// rarely a reopening, whose closing waits for the disk.
fn step() -> impl Strategy<Value = Step> {
    let cursor = (0..CURSOR_KEYS, proptest::collection::vec(0..3_u8, 1..=2));
    prop_oneof![
        4 => (
            synced_kind(),
            0..ACCOUNT_SLOTS,
            proptest::collection::vec(0..SLOTS + 2, 1..=4),
        )
            .prop_map(|(kind, account, slots)| Step::Assign { kind, account, slots }),
        48 => (
            proptest::collection::vec(intent(), 0..=6),
            proptest::collection::vec(cursor, 0..=2),
        )
            .prop_map(|(intents, cursors)| Step::Commit(intents, cursors)),
        1 => Just(Step::Reopen),
    ]
}

/// Any script of one to `most_steps` steps.
pub fn script(most_steps: usize) -> impl Strategy<Value = Vec<Step>> {
    proptest::collection::vec(step(), 1..=most_steps.max(1))
}

/// The few values of each kind that intents put, drawn once.
struct Variants {
    accounts: Vec<Account>,
    mailboxes: Vec<Mailbox>,
    messages: Vec<Message>,
    identities: Vec<Identity>,
}

/// [`VARIANTS`] values of `strategy`, drawn with a fixed seed.
///
/// # Panics
///
/// When the strategy cannot make a value, which none of the entity strategies refuses.
fn drawn<T: core::fmt::Debug>(strategy: &impl Strategy<Value = T>) -> Vec<T> {
    let mut runner = TestRunner::deterministic();
    core::iter::repeat_with(|| {
        strategy
            .new_tree(&mut runner)
            .expect("an entity strategy always makes a value")
            .current()
    })
    .take(usize::from(VARIANTS))
    .collect()
}

static VARIANT_VALUES: LazyLock<Variants> = LazyLock::new(|| Variants {
    accounts: drawn(&account()),
    mailboxes: drawn(&mailbox()),
    messages: drawn(&message()),
    identities: drawn(&identity()),
});

/// The value of `values` that `variant` picks.
///
/// # Panics
///
/// When `values` is empty, which [`Variants`] never is.
fn pick<T>(values: &[T], variant: u8) -> &T {
    usize::from(variant)
        .checked_rem(values.len())
        .and_then(|index| values.get(index))
        .expect("each kind has variants")
}

/// `value` with the identifier `id`.
///
/// # Panics
///
/// When [`Account::new`] refuses the parts of an account, which it accepted before.
#[must_use]
pub fn account_with(value: &Account, id: Id<Account>) -> Account {
    Account::new(AccountParts {
        id,
        name: value.name().clone(),
        services: value.services(),
    })
    .expect("an account's own parts make an account")
}

/// `value` with the identifier `id`, of `account`, under `parent`, or at the top when `parent`
/// is the mailbox itself.
///
/// # Panics
///
/// When [`Mailbox::new`] refuses a mailbox at the top, which it accepts.
#[must_use]
pub fn mailbox_with(
    value: &Mailbox,
    id: Id<Mailbox>,
    account: Id<Account>,
    parent: Option<Id<Mailbox>>,
) -> Mailbox {
    let parts = |above| MailboxParts {
        id,
        account,
        parent: above,
        name: value.name().clone(),
        role: value.role().cloned(),
        sort_order: value.sort_order(),
        rights: value.rights(),
        subscription: value.subscription(),
    };
    Mailbox::new(parts(parent))
        .or_else(|_own_parent| Mailbox::new(parts(None)))
        .expect("a mailbox at the top is a mailbox")
}

/// A thread with the identifier `id`, of `account`.
#[must_use]
pub const fn thread_with(id: Id<Thread>, account: Id<Account>) -> Thread {
    Thread::new(ThreadParts { id, account })
}

/// `value` with the identifier `id`, of `account`, in `thread` and `mailboxes`.
///
/// # Panics
///
/// When [`Message::new`] refuses the parts of a message in no more mailboxes than `value` was,
/// which it accepted before.
#[must_use]
pub fn message_with(
    value: &Message,
    id: Id<Message>,
    account: Id<Account>,
    thread: Id<Thread>,
    mailboxes: NEBTreeSet<Id<Mailbox>>,
) -> Message {
    Message::new(MessageParts {
        id,
        account,
        thread,
        mailboxes,
        keywords: value.keywords().clone(),
        size: value.size(),
        received_at: value.received_at(),
        attachments: value.attachments(),
        preview: value.preview().clone(),
        envelope: value.envelope().clone(),
    })
    .expect("a message's own parts in as many mailboxes make a message")
}

/// `value` with the identifier `id`, of `account`.
#[must_use]
pub fn identity_with(value: &Identity, id: Id<Identity>, account: Id<Account>) -> Identity {
    Identity::new(IdentityParts {
        id,
        account,
        name: value.name().cloned(),
        address: value.address().clone(),
        reply_to: value.reply_to().clone(),
        bcc: value.bcc().clone(),
        removal: value.removal(),
    })
}

/// One identifier the store returned to the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assigned {
    /// The kind of the identifier.
    pub kind: Kind,
    /// The account it was assigned in: for an account, the account itself.
    pub account: Id<Account>,
    /// The server reference it was assigned to: empty for an account, which has none.
    pub reference: Vec<u8>,
    /// The identifier's number.
    pub id: u64,
}

/// The name of a store's database file in its directory.
const FILE_NAME: &str = "zganda.sqlite3";

/// The database file of a store opened in an empty directory and closed, and its permissions.
///
/// Making a database flushes the disk several times, which costs far more than the rest of a
/// short script. A closed store is its database file alone, so each session starts from a copy
/// of this one, which opens as the same empty store.
static EMPTY_STORE: LazyLock<(Vec<u8>, Permissions)> = LazyLock::new(|| {
    let directory = tempfile::tempdir().expect("a temporary directory can be made");
    let (store, _opened) =
        Store::open(directory.path()).expect("a store opens in a new temporary directory");
    store.close().expect("a new store closes");
    let path = directory.path().join(FILE_NAME);
    let bytes = fs::read(&path).expect("a closed store's database file is read");
    let permissions = fs::metadata(&path)
        .expect("a closed store's database file has metadata")
        .permissions();
    (bytes, permissions)
});

/// Writes into `directory` the database file of a new store that was closed, which opens as
/// that empty store far sooner than a new one is made.
///
/// # Panics
///
/// When the file cannot be written.
pub fn write_empty_store(directory: &Path) {
    let (bytes, permissions) = &*EMPTY_STORE;
    let path = directory.join(FILE_NAME);
    fs::write(&path, bytes).expect("the copy of a new store is written");
    fs::set_permissions(&path, permissions.clone())
        .expect("the copy of a new store is given the original's permissions");
}

/// How a session opens its store in a directory.
pub type Open = Box<dyn Fn(&Path) -> Store>;

/// A store in a temporary directory, and what each slot's identifier is.
pub struct Session {
    /// The reader the session reads states with, opened when first needed. Dropped first, then
    /// the store, then the directory, so that nothing open outlives the files.
    reader: Option<Reader>,
    store: Option<Store>,
    open: Open,
    /// The identifier of each account slot, while it is assigned.
    accounts: [Option<Id<Account>>; 2],
    /// Every account identifier the session used, for the cursor keys.
    every_account: BTreeSet<Id<Account>>,
    /// The identifier of each slot asked for, until a batch destroys it. Only a destroy deletes
    /// an identifier with a server reference, so the others stay assigned.
    slots: BTreeMap<(Kind, u8), u64>,
    /// Whether an account slot's identifier may have gone: after a batch that destroys an
    /// account, and after an opening, which sweeps an account identifier nothing uses.
    accounts_doubtful: bool,
    /// Every identifier the store returned, in order.
    assigned: Vec<Assigned>,
    directory: TempDir,
}

impl core::fmt::Debug for Session {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Session")
            .field("store", &self.store)
            .field("accounts", &self.accounts)
            .field("assigned", &self.assigned.len())
            .field("directory", &self.directory)
            .finish_non_exhaustive()
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    /// A session on a new store, opened with [`Store::open`].
    ///
    /// # Panics
    ///
    /// When no temporary directory can be made or the store does not open.
    #[must_use]
    pub fn new() -> Self {
        let directory = tempfile::tempdir().expect("a temporary directory can be made");
        Self::opened_with(
            directory,
            Box::new(|path| {
                Store::open(path)
                    .expect("a store opens in a new temporary directory")
                    .0
            }),
        )
    }

    /// A session on an empty store in `directory`, which should be empty, opened by `open` at
    /// the start and at each reopening. The directory is given a copy of a new store's
    /// database file first.
    ///
    /// # Panics
    ///
    /// When the copy cannot be written.
    #[must_use]
    pub fn opened_with(directory: TempDir, open: Open) -> Self {
        write_empty_store(directory.path());
        let store = open(directory.path());
        Self {
            reader: None,
            store: Some(store),
            open,
            accounts: [None, None],
            every_account: BTreeSet::new(),
            slots: BTreeMap::new(),
            accounts_doubtful: false,
            assigned: Vec::new(),
            directory,
        }
    }

    /// The store.
    ///
    /// # Panics
    ///
    /// Never: the store is missing only inside [`Session::reopen`].
    #[must_use]
    pub const fn store(&self) -> &Store {
        self.store.as_ref().expect("the session holds a store")
    }

    /// The directory the store is in.
    #[must_use]
    pub fn directory(&self) -> &Path {
        self.directory.path()
    }

    /// Every identifier the store returned to the session, in order.
    #[must_use]
    pub fn assigned(&self) -> &[Assigned] {
        &self.assigned
    }

    /// What the store holds now, with the cursor of every key in [`Session::keys`].
    ///
    /// # Panics
    ///
    /// When no reader can be opened, or a read fails.
    pub fn read(&mut self) -> State {
        let keys = self.keys();
        state(self.reader(), &keys)
    }

    /// The cursor of every key in [`Session::keys`] that has one, read without the entities.
    ///
    /// # Panics
    ///
    /// When no reader can be opened, or a read fails.
    pub fn cursors(&mut self) -> BTreeMap<CursorKey, Cursor> {
        let keys = self.keys();
        cursors(self.reader(), &keys)
    }

    /// The session's reader, opened when first needed.
    ///
    /// # Panics
    ///
    /// When no reader can be opened.
    fn reader(&mut self) -> &mut Reader {
        if self.reader.is_none() {
            self.reader = Some(
                self.store()
                    .reader()
                    .expect("a reader opens")
                    .expect("the session holds no other reader"),
            );
        }
        self.reader.as_mut().expect("the reader was just opened")
    }

    /// Every cursor key a batch of this session can have written.
    ///
    /// # Panics
    ///
    /// When [`CursorScope::from_bytes`] refuses one octet, which it accepts.
    #[must_use]
    pub fn keys(&self) -> Vec<CursorKey> {
        self.every_account
            .iter()
            .flat_map(|account| {
                [Service::MailStore, Service::Submission]
                    .into_iter()
                    .flat_map(move |service| {
                        [0_u8, 2].into_iter().map(move |scope| {
                            CursorKey::new(
                                *account,
                                service,
                                CursorScope::from_bytes(&[scope])
                                    .expect("one octet is a cursor scope"),
                            )
                        })
                    })
            })
            .collect()
    }

    /// Closes the store and opens it again.
    ///
    /// # Panics
    ///
    /// When the store does not close or open.
    pub fn reopen(&mut self) {
        self.reader = None;
        self.accounts_doubtful = true;
        if let Some(store) = self.store.take() {
            store.close().expect("the store closes");
        }
        self.store = Some((self.open)(self.directory.path()));
    }

    /// The batch of `intents` and `cursors`, after the identifiers of every slot they name are
    /// assigned. An intent naming an entity that an earlier intent of the list names is left
    /// out, as is a cursor whose key an earlier one has, since a batch names each once.
    ///
    /// # Panics
    ///
    /// When the store fails to assign, or the batch is over its bounds, which a script's are
    /// not.
    pub fn batch(&mut self, intents: &[Intent], cursors: &[(u8, Vec<u8>)]) -> Batch {
        self.refresh_accounts();
        let mut named = BTreeSet::new();
        let mut operations = Vec::new();
        for intent in intents {
            if named.insert(intent.entity()) {
                operations.push(self.operation(*intent));
            }
        }
        // Whether or not the batch commits, what it destroys is asked for again next time:
        // a reference still assigned answers with the same identifier.
        for intent in intents {
            if let Intent::Destroy { kind, slot } = *intent {
                if kind == Kind::Account {
                    self.accounts_doubtful = true;
                } else {
                    let _: Option<u64> = self.slots.remove(&(kind, slot));
                }
            }
        }
        let mut keys = BTreeSet::new();
        let mut written = Vec::new();
        for (key, value) in cursors {
            if keys.insert(*key) {
                let cursor =
                    Cursor::from_bytes(value).expect("a script's cursor values are cursors");
                written.push((self.cursor_key(*key), cursor));
            }
        }
        Batch::new(operations, written).expect("a script's batches are within the bounds")
    }

    /// Assigns the references of `slots`, of `kind`, in account slot `account`, and returns the
    /// numbers the store gave. For an account, each slot asks for a new account identifier.
    ///
    /// # Errors
    ///
    /// The store's error.
    pub fn assign(
        &mut self,
        kind: Kind,
        account: u8,
        slots: &[u8],
    ) -> Result<Vec<u64>, StoreError> {
        self.refresh_accounts();
        match kind {
            Kind::Account => slots
                .iter()
                .map(|_| self.new_account().map(|id| id.get().get()))
                .collect(),
            Kind::Mailbox => self.assign_in::<Mailbox>(account, slots),
            Kind::Thread => self.assign_in::<Thread>(account, slots),
            Kind::Message => self.assign_in::<Message>(account, slots),
            Kind::Identity => self.assign_in::<Identity>(account, slots),
        }
    }

    fn writer(&self) -> Writer {
        self.store().writer()
    }

    /// Forgets each account slot's identifier that is no longer assigned: its account was
    /// destroyed, or the store swept the identifier when it opened, since nothing used it.
    fn refresh_accounts(&mut self) {
        if !self.accounts_doubtful {
            return;
        }
        self.accounts_doubtful = false;
        let writer = self.writer();
        for slot in &mut self.accounts {
            if let Some(id) = *slot {
                let empty = AssignList::<Mailbox>::new(Vec::new())
                    .expect("an empty list is within the bound");
                let answer = writer.assign(id, &empty);
                let unassigned = StoreError::BatchRefused {
                    index: None,
                    reason: Refusal::NamesUnassigned,
                };
                if answer.as_ref().err() == Some(&unassigned) {
                    *slot = None;
                    // Nothing was assigned in an account that could go, but the slots of its
                    // identifiers are asked for again all the same.
                    self.slots.clear();
                } else {
                    drop(answer.expect("the store answers whether an account is assigned"));
                }
            }
        }
    }

    /// A new account identifier, noted.
    fn new_account(&mut self) -> Result<Id<Account>, StoreError> {
        let id = self.writer().assign_account()?;
        let _: bool = self.every_account.insert(id);
        self.assigned.push(Assigned {
            kind: Kind::Account,
            account: id,
            reference: Vec::new(),
            id: id.get().get(),
        });
        Ok(id)
    }

    /// The identifier of account slot `slot`, assigning one when it has none.
    fn account(&mut self, slot: u8) -> Id<Account> {
        let index = usize::from(slot.min(ACCOUNT_SLOTS.saturating_sub(1)));
        if let Some(Some(id)) = self.accounts.get(index) {
            return *id;
        }
        let id = self.new_account().expect("the store assigns a new account");
        if let Some(place) = self.accounts.get_mut(index) {
            *place = Some(id);
        }
        id
    }

    /// Assigns the references of `slots` in account slot `account`.
    fn assign_in<K: Synced>(&mut self, account: u8, slots: &[u8]) -> Result<Vec<u64>, StoreError> {
        let account_id = self.account(account);
        let ids = self.writer().assign(account_id, &references::<K>(slots))?;
        Ok(slots
            .iter()
            .zip(ids)
            .map(|(slot, id)| {
                let number = id.get().get();
                self.assigned.push(Assigned {
                    kind: kind_of_reference::<K>(),
                    account: account_id,
                    reference: reference_octets::<K>(*slot),
                    id: number,
                });
                number
            })
            .collect())
    }

    /// The identifier of the entity of kind `K` in `slot`, assigned in the slot's own account.
    fn id<K: Synced>(&mut self, slot: u8) -> Id<K> {
        let key = (kind_of_reference::<K>(), slot);
        let number = if let Some(known) = self.slots.get(&key) {
            *known
        } else {
            let assigned = self
                .assign_in::<K>(home(slot), &[slot])
                .expect("the store assigns a slot's reference")
                .first()
                .copied()
                .expect("one reference, one identifier");
            let _: Option<u64> = self.slots.insert(key, assigned);
            assigned
        };
        Id::from_raw(number).expect("the store assigns numbers other than zero")
    }

    /// The identifier `name` gives, or none for [`NO_SLOT`] and past it.
    fn named<K: Synced>(&mut self, name: u8) -> Option<Id<K>> {
        (name < SLOTS).then(|| self.id::<K>(name))
    }

    /// The cursor key `key` names.
    ///
    /// # Panics
    ///
    /// When [`CursorScope::from_bytes`] refuses one octet, which it accepts.
    fn cursor_key(&mut self, key: u8) -> CursorKey {
        let account = self.account(u8::from(key >= KEYS_PER_ACCOUNT));
        let service = if key & 1 == 0 {
            Service::MailStore
        } else {
            Service::Submission
        };
        let scope = CursorScope::from_bytes(&[key & 2]).expect("one octet is a cursor scope");
        CursorKey::new(account, service, scope)
    }

    /// The operation of `intent`.
    fn operation(&mut self, intent: Intent) -> Operation {
        let variants = &*VARIANT_VALUES;
        match intent {
            Intent::Destroy { kind, slot } => match kind {
                Kind::Account => Operation::DestroyAccount(self.account(slot)),
                Kind::Mailbox => Operation::DestroyMailbox(self.id(slot)),
                Kind::Thread => Operation::DestroyThread(self.id(slot)),
                Kind::Message => Operation::DestroyMessage(self.id(slot)),
                Kind::Identity => Operation::DestroyIdentity(self.id(slot)),
            },
            Intent::Put {
                kind,
                slot,
                account,
                variant,
                names: [first, second, third],
            } => match kind {
                Kind::Account => {
                    let id = self.account(slot);
                    Operation::PutAccount(account_with(pick(&variants.accounts, variant), id))
                }
                Kind::Mailbox => {
                    let id = self.id(slot);
                    let account_id = self.account(account);
                    let parent = self.named(first);
                    Operation::PutMailbox(mailbox_with(
                        pick(&variants.mailboxes, variant),
                        id,
                        account_id,
                        parent,
                    ))
                }
                Kind::Thread => {
                    let id = self.id(slot);
                    let account_id = self.account(account);
                    Operation::PutThread(thread_with(id, account_id))
                }
                Kind::Message => {
                    let id = self.id(slot);
                    let account_id = self.account(account);
                    let thread_id = self.named(first).unwrap_or_else(|| self.id(0));
                    let named: BTreeSet<Id<Mailbox>> = [second, third]
                        .into_iter()
                        .filter_map(|name| self.named(name))
                        .collect();
                    let mailboxes = NEBTreeSet::try_from_set(named)
                        .unwrap_or_else(|| NEBTreeSet::new(self.id(0)));
                    Operation::PutMessage(Box::new(message_with(
                        pick(&variants.messages, variant),
                        id,
                        account_id,
                        thread_id,
                        mailboxes,
                    )))
                }
                Kind::Identity => {
                    let id = self.id(slot);
                    let account_id = self.account(account);
                    Operation::PutIdentity(identity_with(
                        pick(&variants.identities, variant),
                        id,
                        account_id,
                    ))
                }
            },
        }
    }
}

/// The list of the server references of `slots` for kind `K`.
///
/// # Panics
///
/// When `slots` holds more references than one call assigns, which a script's never do.
fn references<K: Synced>(slots: &[u8]) -> AssignList<K> {
    AssignList::new(slots.iter().map(|slot| reference(*slot)).collect())
        .expect("a script assigns a few references at a time")
}

/// The server reference of `slot` for kind `K`.
///
/// # Panics
///
/// When [`ServerRef::from_bytes`] refuses two octets, which it accepts.
fn reference<K: Synced>(slot: u8) -> ServerRef<K> {
    ServerRef::from_bytes(&reference_octets::<K>(slot)).expect("two octets are a server reference")
}

/// The octets of the server reference of `slot` for kind `K`: the kind's letter and the slot.
fn reference_octets<K: Synced>(slot: u8) -> Vec<u8> {
    let letter = match kind_of_reference::<K>() {
        Kind::Account => b'a',
        Kind::Mailbox => b'b',
        Kind::Thread => b't',
        Kind::Message => b'm',
        Kind::Identity => b'i',
    };
    vec![letter, slot]
}

/// The kind of `K`.
const fn kind_of_reference<K: Synced>() -> Kind {
    <K as zganda_domain::kind::Entity>::KIND
}
