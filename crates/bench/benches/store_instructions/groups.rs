// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The benchmarks and their groups. Gungraun's macros make public items with no documentation; in
//! a private module they cannot be reached from outside the binary, so `missing_docs` does not ask
//! for any.
//!
//! Each benchmark starts from a copy of the template database the main setup made, so that
//! loading ten thousand messages under Valgrind is not repeated for each one.

use std::hint::black_box;
use std::mem::ManuallyDrop;
use std::path::Path;

use gungraun::{
    Callgrind, EntryPoint, EventKind, LibraryBenchmarkConfig, library_benchmark,
    library_benchmark_group,
};
use tempfile::TempDir;
use zganda_domain::entity::{Mailbox, Message, MessageParts};
use zganda_domain::keyword::Keyword;
use zganda_store::{Batch, IdList, Operation, Reader, Snapshot, Store};

use crate::fixture::{MESSAGES, READ, copy_of, every_message, open, reader, window};
use crate::{APPLIED, EXTRA_MAILBOXES, TEMPLATE, ahead};

/// The function on the writer thread that answers each request the store is sent. The writer
/// runs on a thread of its own, which Callgrind measures apart from the benchmark function's
/// thread, so `apply_1000_messages` counts from this function instead: everything the writer
/// does for a request, from the transaction's start to the end of its `COMMIT`. Every request is
/// counted, so the benchmark sends one alone.
const WRITER_REQUEST: &str =
    "<zganda_store::store::Database as zganda_store::writer::Apply>::apply";

// A copy of the template, opened.
fn opened() -> (Store, TempDir) {
    let directory = copy_of(Path::new(TEMPLATE));
    (open(directory.path()), directory)
}

// The first `APPLIED` messages of the database again, each under the identifier the main setup
// assigned to a message after the template's, in the same thread and mailboxes.
fn new_messages(snapshot: &Snapshot<'_>) -> Vec<Operation> {
    let existing = every_message(snapshot);
    assert_eq!(
        u64::try_from(existing.len()).ok(),
        Some(MESSAGES),
        "the template holds the fixture"
    );
    let first = existing
        .get(..usize::try_from(APPLIED).expect("a thousand fits usize"))
        .expect("the template holds more messages than are applied");
    let mut operations = Vec::new();
    for (chunk, nth) in first.chunks(READ).zip((0..).step_by(READ)) {
        let ids = IdList::new(chunk.to_vec()).expect("a chunk is within a read");
        let messages = snapshot.get_many(&ids).expect("the messages can be read");
        for (found, offset) in messages.into_iter().zip(nth..) {
            let message = found
                .expect("the message is readable")
                .expect("the message exists");
            let id = snapshot
                .id_of(message.account(), &ahead(offset))
                .expect("the identifier can be read")
                .expect("the main setup assigned it");
            let new = Message::new(MessageParts {
                id,
                account: message.account(),
                thread: message.thread(),
                mailboxes: message.mailboxes().clone(),
                keywords: message.keywords().clone(),
                size: message.size(),
                received_at: message.received_at(),
                attachments: message.attachments(),
                preview: message.preview().clone(),
                envelope: message.envelope().clone(),
            })
            .expect("a stored message under another identifier is a message");
            operations.push(Operation::PutMessage(Box::new(new)));
        }
    }
    operations
}

/// The keywords of the message `one_message_in_8_mailboxes_with_8_keywords` puts: the corpus's
/// six and two more.
const KEYWORDS: [&str; 8] = [
    "$seen",
    "$flagged",
    "$answered",
    "$draft",
    "$forwarded",
    "$junk",
    "x-first",
    "x-second",
];

// The first `APPLIED` messages of the template as they are stored.
fn first_messages(snapshot: &Snapshot<'_>) -> Vec<Message> {
    let existing = every_message(snapshot);
    let first = existing
        .get(..usize::try_from(APPLIED).expect("a thousand fits usize"))
        .expect("the template holds more messages than are changed");
    let mut found = Vec::new();
    for chunk in first.chunks(READ) {
        let ids = IdList::new(chunk.to_vec()).expect("a chunk is within a read");
        for message in snapshot.get_many(&ids).expect("the messages can be read") {
            found.push(
                message
                    .expect("the message is readable")
                    .expect("the message exists"),
            );
        }
    }
    found
}

// `message` with the parts `change` leaves.
fn changed(message: &Message, change: impl FnOnce(&mut MessageParts)) -> Message {
    let mut parts = MessageParts {
        id: message.id(),
        account: message.account(),
        thread: message.thread(),
        mailboxes: message.mailboxes().clone(),
        keywords: message.keywords().clone(),
        size: message.size(),
        received_at: message.received_at(),
        attachments: message.attachments(),
        preview: message.preview().clone(),
        envelope: message.envelope().clone(),
    };
    change(&mut parts);
    Message::new(parts).expect("a stored message with a part changed is a message")
}

// A copy of the template and a batch made of the operations `make` builds from the first
// `APPLIED` messages, which are read on this thread and are not counted.
fn batch_of(
    make: impl FnOnce(&[Message], &Snapshot<'_>) -> Vec<Operation>,
) -> (Store, TempDir, Batch) {
    let (store, directory) = opened();
    let operations = {
        let mut reader = reader(&store);
        let snapshot = reader.snapshot().expect("a snapshot begins");
        make(&first_messages(&snapshot), &snapshot)
    };
    let batch = Batch::new(operations, Vec::new()).expect("the operations are a batch");
    (store, directory, batch)
}

// A batch that destroys the first `APPLIED` messages.
fn to_destroy() -> (Store, TempDir, Batch) {
    batch_of(|messages, _| {
        messages
            .iter()
            .map(|message| Operation::DestroyMessage(message.id()))
            .collect()
    })
}

// A batch that flips one keyword on each of the first `APPLIED` messages, as marking a mailbox
// read does.
fn to_flag() -> (Store, TempDir, Batch) {
    let flag = Keyword::typed("$flagged").expect("a known keyword");
    batch_of(|messages, _| {
        messages
            .iter()
            .map(|message| {
                Operation::PutMessage(Box::new(changed(message, |parts| {
                    if !parts.keywords.remove(&flag) {
                        let _: bool = parts.keywords.insert(flag.clone());
                    }
                })))
            })
            .collect()
    })
}

// A batch that puts the first message again, filed in every mailbox the template has, which are
// eight, with eight keywords.
fn to_file_in_eight() -> (Store, TempDir, Batch) {
    batch_of(|messages, snapshot| {
        let message = messages.first().expect("the template holds messages");
        let mailboxes = snapshot
            .ids::<Mailbox>(None, 16)
            .expect("the mailboxes can be read");
        assert_eq!(
            u64::try_from(mailboxes.len()).ok(),
            Some(6_u64.saturating_add(EXTRA_MAILBOXES)),
            "the fixture's six mailboxes and the extra ones"
        );
        let filed = changed(message, |parts| {
            for mailbox in mailboxes {
                let _: bool = parts.mailboxes.insert(mailbox);
            }
            parts.keywords = KEYWORDS
                .iter()
                .map(|name| Keyword::typed(name).expect("a keyword"))
                .collect();
        });
        assert_eq!(filed.mailboxes().len().get(), 8, "eight mailboxes");
        vec![Operation::PutMessage(Box::new(filed))]
    })
}

// A copy of the template, and a batch that puts `APPLIED` new messages into it. The batch is
// built from reads, which run on this thread and are not counted.
fn to_apply() -> (Store, TempDir, Batch) {
    let (store, directory) = opened();
    let operations = {
        let mut reader = reader(&store);
        let snapshot = reader.snapshot().expect("a snapshot begins");
        new_messages(&snapshot)
    };
    let batch = Batch::new(operations, Vec::new()).expect("a thousand messages are a batch");
    (store, directory, batch)
}

// Leaves the store open, so that its close, a request the writer thread answers too, is not
// counted with the commit: what is returned is dropped without closing it. The process ends
// right after, which ends the writer thread.
fn left_open((store, directory): (Store, TempDir)) -> ManuallyDrop<Store> {
    drop(directory);
    ManuallyDrop::new(store)
}

// A copy of the template, a reader of it and the identifiers a read asks for.
fn to_read() -> (Store, TempDir, Reader, IdList<Message>) {
    let (store, directory) = opened();
    let mut reader = reader(&store);
    let ids = {
        let snapshot = reader.snapshot().expect("a snapshot begins");
        window(&every_message(&snapshot))
    };
    (store, directory, reader, ids)
}

// The macro refuses a doc comment on these functions.
#[library_benchmark(setup = to_apply, teardown = left_open)]
fn apply_1000_messages((store, directory, batch): (Store, TempDir, Batch)) -> (Store, TempDir) {
    let committed = store.writer().commit(black_box(batch));
    drop(black_box(committed.expect("the batch commits")));
    (store, directory)
}

#[library_benchmark(setup = to_destroy, teardown = left_open)]
fn destroy_1000_messages((store, directory, batch): (Store, TempDir, Batch)) -> (Store, TempDir) {
    let committed = store.writer().commit(black_box(batch));
    drop(black_box(committed.expect("the batch commits")));
    (store, directory)
}

#[library_benchmark(setup = to_flag, teardown = left_open)]
fn flag_1000_messages((store, directory, batch): (Store, TempDir, Batch)) -> (Store, TempDir) {
    let committed = store.writer().commit(black_box(batch));
    drop(black_box(committed.expect("the batch commits")));
    (store, directory)
}

#[library_benchmark(setup = to_file_in_eight, teardown = left_open)]
fn one_message_in_8_mailboxes_with_8_keywords(
    (store, directory, batch): (Store, TempDir, Batch),
) -> (Store, TempDir) {
    let committed = store.writer().commit(black_box(batch));
    drop(black_box(committed.expect("the batch commits")));
    (store, directory)
}

// Beginning the snapshot is counted with the read, as a caller begins one for each read. The
// store and the reader are returned, so that closing them is not counted.
#[library_benchmark(setup = to_read)]
fn read_512(
    (store, directory, mut reader, ids): (Store, TempDir, Reader, IdList<Message>),
) -> (Store, TempDir, Reader) {
    {
        let snapshot = reader.snapshot().expect("a snapshot begins");
        let messages = snapshot.get_many(black_box(&ids)).expect("the read runs");
        assert_eq!(messages.len(), READ, "an answer for each identifier");
        drop(black_box(messages));
    }
    (store, directory, reader)
}

// Each limit is the count measured on Linux arm64 plus about 10 %; Gungraun fails the run when a
// count passes its limit. Each benchmark has a group of its own, so that each has a limit of its
// own. A limit sits on a group: written on the function, the configuration becomes generated code
// that the crate's lints reject.
library_benchmark_group!(
    name = apply;
    config = LibraryBenchmarkConfig::default()
        .tool(
            Callgrind::default()
                .entry_point(EntryPoint::Custom(WRITER_REQUEST.to_owned()))
                .hard_limits([(EventKind::Ir, 134_000_000)])
        );
    benchmarks = apply_1000_messages
);

// The limits of these three are set once their counts are measured on Linux.
library_benchmark_group!(
    name = destroy;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().entry_point(EntryPoint::Custom(WRITER_REQUEST.to_owned())));
    benchmarks = destroy_1000_messages
);

library_benchmark_group!(
    name = flag;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().entry_point(EntryPoint::Custom(WRITER_REQUEST.to_owned())));
    benchmarks = flag_1000_messages
);

library_benchmark_group!(
    name = eight;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().entry_point(EntryPoint::Custom(WRITER_REQUEST.to_owned())));
    benchmarks = one_message_in_8_mailboxes_with_8_keywords
);

library_benchmark_group!(
    name = read;
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().hard_limits([(EventKind::Ir, 39_000_000)]));
    benchmarks = read_512
);
