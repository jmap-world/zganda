// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Counts the instructions the store executes to commit a batch of a thousand new messages and
//! to read 512 messages by identifier, on a database of ten thousand messages.
//!
//! The count comes from Valgrind's Callgrind, so it is the same on every run of the same build,
//! where a wall time varies with the machine's load. The benchmark runs only where Valgrind does,
//! and needs the `gungraun-runner` program of the same version as the `gungraun` library.

#![forbid(unsafe_code)]

use std::fs;
use std::path::Path;

use gungraun::main;
use zganda_domain::entity::{Account, Message};
use zganda_domain::id::Id;
use zganda_domain::server_ref::ServerRef;
use zganda_store::{AssignList, Store};

use fixture::{MESSAGES, fill, open, reader};
use groups::{apply, read};

pub mod fixture;
mod groups;

/// The directory of the database every benchmark copies, in the directory Cargo keeps for the
/// temporary files of benchmarks.
const TEMPLATE: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/store-instructions");

/// The new messages `apply_1000_messages` commits.
const APPLIED: u64 = 1_000;

/// The server reference of the `nth` message after the template's: its index in the fixture's
/// corpus as eight big-endian octets, as the loader gives a message's reference.
fn ahead(nth: u64) -> ServerRef<Message> {
    ServerRef::from_bytes(&MESSAGES.saturating_add(nth).to_be_bytes())
        .expect("eight octets are a server reference")
}

/// The template's one account.
fn template_account(store: &Store) -> Id<Account> {
    let mut reader = reader(store);
    let snapshot = reader.snapshot().expect("a snapshot begins");
    snapshot
        .ids::<Account>(None, 1)
        .expect("the accounts can be read")
        .first()
        .copied()
        .expect("the fixture has an account")
}

/// Makes the template again: the fixture's first [`MESSAGES`] messages, and identifiers
/// assigned for the [`APPLIED`] messages after them, which no message has yet.
///
/// Gungraun runs the main setup once, in a process of its own outside Valgrind, so this work is
/// neither counted nor slowed down. The identifiers are assigned here because an assignment runs
/// on the store's writer thread, which `apply_1000_messages` counts whatever it runs.
fn make_template() {
    let template = Path::new(TEMPLATE);
    if template
        .try_exists()
        .expect("the template's directory can be looked for")
    {
        fs::remove_dir_all(template).expect("the last run's template can be removed");
    }
    fill(template, MESSAGES);
    let store = open(template);
    let account = template_account(&store);
    let references = AssignList::new((0..APPLIED).map(ahead).collect())
        .expect("a thousand references are within the bound");
    let ids = store
        .writer()
        .assign(account, &references)
        .expect("the identifiers are assigned");
    assert_eq!(
        u64::try_from(ids.len()).ok(),
        Some(APPLIED),
        "an identifier for each reference"
    );
    store.close().expect("the store closes");
}

main!(
    setup = make_template();
    library_benchmark_groups = apply, read
);
