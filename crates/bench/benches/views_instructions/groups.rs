// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The benchmarks and their groups. Gungraun's macros make public items with no documentation; in
//! a private module they cannot be reached from outside the binary, so `missing_docs` does not ask
//! for any.
//!
//! The work is done on the views thread, which Callgrind measures apart from the benchmark
//! function's thread, so each group counts from a function that thread runs. A group counts
//! every call of its function in the process, so a benchmark makes exactly the calls it counts:
//! what a benchmark sets up with a list open is arranged not to call it.

use std::path::Path;
use std::sync::mpsc;

use gungraun::{
    Callgrind, EntryPoint, EventKind, LibraryBenchmarkConfig, library_benchmark,
    library_benchmark_group,
};
use tempfile::TempDir;
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_store::views::source::{Frame as _, Source as _};
use zganda_store::{Batch, Operation, Store, Views};

use crate::TEMPLATE;
use crate::fixture::{MESSAGES, Told, copy_of, flagged, mailbox_of, plain, reader, view_id};

/// The function the views thread runs to open a view, whatever the loop's type arguments are. It
/// reads the whole first state, so counting from it counts the opening.
const OPENING: &str = "<zganda_store::views::thread::Turns<*>>::open";

/// The function that places the candidates of a change among the rows a list holds. Only a
/// change calls it; a first state is listed whole.
const PLACING: &str = "zganda_store::views::place::place::<*>";

/// A copy of the template, opened with its views.
struct World {
    store: Store,
    views: Views,
    // Dropped after the store, so that the files outlive it.
    _directory: TempDir,
    mailbox: Id<Mailbox>,
}

// A copy of the template, opened.
fn world() -> World {
    let directory = copy_of(Path::new(TEMPLATE));
    let (store, _opened) = Store::open(directory.path()).expect("the store opens");
    let views = store.views().expect("the views start");
    let mailbox = mailbox_of(&mut reader(&store));
    World {
        store,
        views,
        _directory: directory,
        mailbox,
    }
}

// A copy of the template with the plain list open and its first state taken, the channel that
// hears what the list sends next, and the change a benchmark commits: a keyword on the message in
// the middle of the list.
fn to_absorb() -> (World, mpsc::Receiver<()>, Batch) {
    let world = world();
    let (told, listening) = mpsc::channel();
    world
        .views
        .open_messages(view_id(), plain(world.mailbox), Box::new(Told(told)))
        .expect("the list opens");
    listening.recv().expect("the list's first state arrives");
    let mut reading = reader(&world.store);
    let message = {
        let frame = reading.begin().expect("a snapshot begins");
        let most = usize::try_from(MESSAGES.saturating_add(1)).expect("a count fits usize");
        let ids = frame
            .messages(&plain(world.mailbox), most)
            .expect("the list is read");
        let middle = ids
            .get(ids.len().div_euclid(2))
            .copied()
            .expect("the list is not empty");
        frame
            .get::<Message>(middle)
            .expect("the message is read")
            .expect("the message exists")
    };
    let batch = Batch::new(
        vec![Operation::PutMessage(Box::new(flagged(&message)))],
        Vec::new(),
    )
    .expect("one message is a batch");
    (world, listening, batch)
}

// The macro refuses a doc comment on these functions. Each returns what it was given, so that
// closing the store is not counted.
#[library_benchmark(setup = world)]
fn open_list_10000(world: World) -> World {
    let (told, heard) = mpsc::channel();
    world
        .views
        .open_messages(view_id(), plain(world.mailbox), Box::new(Told(told)))
        .expect("the list opens");
    heard.recv().expect("the list's first state arrives");
    world
}

#[library_benchmark(setup = to_absorb)]
fn absorb_one_10000(
    (world, listening, batch): (World, mpsc::Receiver<()>, Batch),
) -> (World, mpsc::Receiver<()>) {
    let committed = world.store.writer().commit(batch);
    drop(committed.expect("the batch commits"));
    listening.recv().expect("the change arrives");
    (world, listening)
}

// Each limit is the count measured on Linux arm64 (8,555,023 and 2,057,764 instructions) plus
// about 10 %; Gungraun fails a run that passes it. Each benchmark has a group of its own, so that
// each has a limit of its own. A limit sits on a group: written on the function, the configuration
// becomes generated code that the crate's lints reject.
library_benchmark_group!(
    name = open_list;
    config = LibraryBenchmarkConfig::default()
        .tool(
            Callgrind::default()
                .entry_point(EntryPoint::Custom(OPENING.to_owned()))
                .hard_limits([(EventKind::Ir, 9_500_000)])
        );
    benchmarks = open_list_10000
);

library_benchmark_group!(
    name = absorb;
    config = LibraryBenchmarkConfig::default()
        .tool(
            Callgrind::default()
                .entry_point(EntryPoint::Custom(PLACING.to_owned()))
                .hard_limits([(EventKind::Ir, 2_300_000)])
        );
    benchmarks = absorb_one_10000
);
