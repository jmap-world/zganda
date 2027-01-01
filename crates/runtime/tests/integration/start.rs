// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Starting and stopping on a real store.

use std::path::Path;

use zganda_app::{Phase, WindowId};
use zganda_domain::entity::Subscription;
use zganda_domain::entity::{Account, AccountParts, Mailbox, MailboxParts};
use zganda_domain::id::Id;
use zganda_domain::mailbox_right::MailboxRights;
use zganda_domain::mailbox_role::{KnownRole, MailboxRole};
use zganda_domain::number::SortOrder;
use zganda_domain::server_ref::ServerRef;
use zganda_domain::service::{Service, Services};
use zganda_domain::text::{AccountName, MailboxName};
use zganda_runtime::testing::{AssignList, Batch, Operation, Store, StoreError};
use zganda_runtime::view::RowIds;
use zganda_runtime::{StartError, start};

use crate::recorder::{Offered, Recorder};
use crate::support::{filled, running, stop, temp_dir};

/// No thread of the runtime or of the store is left. On Linux the system lists the threads of the
/// process by name; elsewhere the joins that `stop` waits for are the evidence.
#[cfg(target_os = "linux")]
fn assert_no_thread_left() {
    let left = || -> Vec<String> {
        std::fs::read_dir("/proc/self/task")
            .unwrap()
            .filter_map(|task| std::fs::read_to_string(task.unwrap().path().join("comm")).ok())
            .filter(|name| name.starts_with("zganda-"))
            .collect()
    };
    // A joined thread can stay listed for a moment while the system removes it.
    for _ in 0..10_000_u16 {
        if left().is_empty() {
            return;
        }
        std::thread::yield_now();
    }
    panic!("threads are left: {:?}", left());
}

/// No thread of the runtime or of the store is left. macOS and Windows give no cheap list of the
/// names of a process's threads, so the joins that `stop` waits for are the evidence there.
#[cfg(not(target_os = "linux"))]
const fn assert_no_thread_left() {}

/// Opens a store in `directory` that holds no account, and waits for the phase.
fn assert_says_no_account(directory: &Path) {
    let (runtime, mut front) = running(directory);
    front.until("the phase", |heard| heard.phase == Phase::NoAccount);
    assert!(front.windows.is_empty() && front.views.is_empty());
    stop(runtime);
}

#[test]
fn an_empty_store_says_no_account() {
    let directory = temp_dir();
    assert_says_no_account(directory.path());
    assert!(directory.path().join("zganda.sqlite3").is_file());
}

#[test]
fn a_directory_that_is_a_file_is_the_typed_error() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let (recorder, _front) = Recorder::new();
    let error = start(file.path(), Box::new(recorder)).unwrap_err();
    assert!(matches!(error, StartError::Store(_)), "{error:?}");
}

#[test]
fn a_second_runtime_on_one_directory_is_refused() {
    let directory = temp_dir();
    let (first, _front) = running(directory.path());
    let (recorder, _refused) = Recorder::new();
    let error = start(directory.path(), Box::new(recorder)).unwrap_err();
    assert!(
        matches!(error, StartError::Store(StoreError::AlreadyOpen)),
        "{error:?}"
    );
    stop(first);
    assert_says_no_account(directory.path());
}

#[test]
fn nothing_is_left_after_stop_or_a_failed_start() {
    let directory = temp_dir();
    assert_says_no_account(directory.path());
    assert_no_thread_left();

    let file = tempfile::NamedTempFile::new().unwrap();
    let (recorder, _front) = Recorder::new();
    let _: StartError = start(file.path(), Box::new(recorder)).unwrap_err();
    assert_no_thread_left();

    let (first, _told) = running(directory.path());
    let (second, _refused) = Recorder::new();
    let _: StartError = start(directory.path(), Box::new(second)).unwrap_err();
    stop(first);
    assert_no_thread_left();
}

#[test]
fn the_order_with_real_threads() {
    let directory = filled(20);
    let (runtime, mut front) = running(directory.path());
    let _: WindowId = front.first_window();
    let kept = runtime.handle();
    let view = *front.views.keys().next().unwrap();
    stop(runtime);
    // The core's thread has ended, and with it the shell, so nothing is left to wait for.
    front.drain();
    assert!(front.dropped, "the shell is dropped before stop returns");
    let rows = RowIds::new(Vec::new()).unwrap();
    assert_eq!(kept.rows(view, rows.clone()), Err(rows));
    let (store, _opened) = Store::open(directory.path()).unwrap();
    store.close().unwrap();
}

/// The store gives the accounts in the order of their identifiers, and the core takes the first.
/// The account of the lower identifier is put last, so that the order of writing says otherwise.
#[test]
fn the_first_account_s_mailboxes_are_shown() {
    let directory = temp_dir();
    let (store, _opened) = Store::open(directory.path()).unwrap();
    let writer = store.writer();
    let lower = writer.assign_account().unwrap();
    let higher = writer.assign_account().unwrap();
    assert!(lower < higher);
    let mut inboxes = Vec::new();
    for account in [higher, lower] {
        let references: AssignList<Mailbox> =
            AssignList::new(vec![ServerRef::from_bytes(b"inbox").unwrap()]).unwrap();
        let inbox = writer.assign(account, &references).unwrap()[0];
        let operations = vec![put_account(account), put_inbox(account, inbox)];
        let committed = writer
            .commit(Batch::new(operations, Vec::new()).unwrap())
            .unwrap();
        assert!(committed.seq.get() > 0);
        inboxes.push(inbox);
    }
    store.close().unwrap();
    let lower_inbox = inboxes[1];

    let (runtime, mut front) = running(directory.path());
    let window = front.first_window();
    let shown = &front.windows[&window];
    assert_eq!(shown.selected.as_ref().unwrap().mailbox, lower_inbox);
    let Offered::Mailboxes(sent) = front.item(shown.mailboxes.view) else {
        panic!("a mailbox list is offered mailbox lists");
    };
    let listed: Vec<Id<Mailbox>> = sent.rows.iter().map(|(id, _)| *id).collect();
    assert_eq!(listed, [lower_inbox]);
    stop(runtime);
}

fn put_account(id: Id<Account>) -> Operation {
    Operation::PutAccount(
        Account::new(AccountParts {
            id,
            name: AccountName::typed("Account").unwrap(),
            services: Services::only(Service::MailStore),
        })
        .unwrap(),
    )
}

fn put_inbox(account: Id<Account>, id: Id<Mailbox>) -> Operation {
    Operation::PutMailbox(
        Mailbox::new(MailboxParts {
            id,
            account,
            parent: None,
            name: MailboxName::typed("Inbox").unwrap(),
            role: Some(MailboxRole::Known(KnownRole::Inbox)),
            sort_order: SortOrder::new(0),
            rights: MailboxRights::all(),
            subscription: Subscription::Subscribed,
        })
        .unwrap(),
    )
}
