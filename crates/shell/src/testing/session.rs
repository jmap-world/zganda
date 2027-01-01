// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A running program on a store made for a test, for Rust trials and, as `TestSession`, for QML.

use core::pin::Pin;
use core::sync::atomic::{AtomicU32, Ordering};
use core::time::Duration;
use std::collections::BTreeSet;
use std::fs::DirBuilder;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{env, fs, process};

use cxx_qt::CxxQtType as _;
use zganda_app::{Change, Event};
use zganda_domain::id::Id;
use zganda_domain::view::{EAGER_ROWS_MOST, ViewDefinition};
use zganda_models::list::ASKED_MOST;
use zganda_runtime::testing::{Stalled, Store, Writer, bounds};
use zganda_runtime::view::RowIds;
use zganda_runtime::{Handle, Runtime};

use super::fill::{
    add_mailbox, add_messages, fill, mailbox_at_row, mailbox_of, mark_seen, remove_mailbox,
    remove_messages,
};
use super::test_session::qobject;
use super::tester::attach_tester;
use crate::objects::apply::apply;
use crate::objects::pinned::pinned;
use crate::objects::root_object::qobject::ZgandaRoot;
use crate::objects::session;
use crate::objects::window_object::qobject::ZgandaWindow;

// The message list hands the runtime each request whole, so what a list asks for at once must fit
// in one read of the store. The shell does not depend on the store, and sees its bound here alone.
const _: () = assert!(
    ASKED_MOST.get() <= bounds::READ_MOST,
    "a list asks for no more rows at once than one read returns"
);

/// A new directory, removed with what it holds when the value is dropped.
#[derive(Debug)]
struct TestDirectory(PathBuf);

impl TestDirectory {
    /// Creates the directory under the system's temporary one, with a name nothing there has.
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        loop {
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = env::temp_dir().join(format!("zganda-shell-{}-{number}", process::id()));
            match DirBuilder::new().create(&path) {
                Ok(()) => return Self(path),
                // A process of the same number left it behind.
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => unreachable!("a test can write to {}: {error}", path.display()),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        // The system clears its temporary directory of what could not be removed.
        fs::remove_dir_all(&self.0).unwrap_or_default();
    }
}

/// A running program on a store of its own. Dropping it stops the program and removes the store.
#[derive(Debug)]
pub struct TestProgram {
    // Dropped before the directory: the store is closed before its files are removed.
    runtime: Runtime,
    _directory: TestDirectory,
}

impl TestProgram {
    /// Starts on a store with no account, and leaves the session for the next root object.
    #[must_use]
    pub fn empty() -> Self {
        Self::on(TestDirectory::new())
    }

    /// Starts on a store [`fill`] filled, and leaves the session for the next root object.
    ///
    /// # Panics
    ///
    /// When the store cannot be made or the program cannot be started.
    #[must_use]
    pub fn filled(mailboxes: u32, messages: u32) -> Self {
        let directory = TestDirectory::new();
        let (store, _opened) =
            Store::open(directory.path()).expect("a store opens in a new directory");
        fill(&store.writer(), mailboxes, messages);
        store.close().expect("a store just filled closes");
        Self::on(directory)
    }

    fn on(directory: TestDirectory) -> Self {
        let (runtime, waiting) =
            session::start(directory.path()).expect("the program starts on a test's store");
        session::put(waiting);
        Self {
            runtime,
            _directory: directory,
        }
    }

    /// The program's handle.
    #[must_use]
    pub fn handle(&self) -> Handle {
        self.runtime.handle()
    }

    /// Stops the program as the shipped one stops, and returns whether it did within `bound`.
    #[must_use]
    pub fn stop_within(self, bound: Duration) -> bool {
        let Self {
            runtime,
            _directory: _removed_last,
        } = self;
        session::stop(runtime, bound)
    }
}

/// Applies `changes` to the objects of `root`, as a drain does.
pub fn apply_changes(root: Pin<&mut ZgandaRoot>, changes: Vec<Change>) {
    apply(root, changes);
}

/// Attaches Qt's model tester to the model of windows, for as long as the model lives.
pub fn test_windows_model(root: &ZgandaRoot) {
    // SAFETY: the root owns the model and outlives this call, and no other reference is used.
    attach_tester(unsafe { pinned(root.windows_model()) });
}

/// Attaches Qt's model tester to both lists of `window`, for as long as the window lives.
pub fn test_item_models(window: &ZgandaWindow) {
    // SAFETY: the window owns both models and outlives this call, and no other reference to either
    // is used.
    let (tree, list) = unsafe {
        (
            pinned(window.mailboxes_model()),
            pinned(window.messages_model()),
        )
    };
    attach_tester(tree);
    attach_tester(list);
}

/// The Rust side of `TestSession`.
#[derive(Debug, Default)]
pub struct QmlSession {
    /// The views thread, while a test holds it. Dropped before the program, whose stop waits
    /// for it.
    held: Option<Stalled>,
    /// The program, once started.
    program: Option<TestProgram>,
    /// What the store holds.
    stored: Stored,
}

/// The numbers of what a session's store holds.
#[derive(Debug, Default)]
struct Stored {
    mailboxes: BTreeSet<u32>,
    /// How many mailboxes the messages are spread among, those since removed included.
    spread: u32,
    messages: BTreeSet<u32>,
    /// The highest number a message has had.
    numbered: u32,
}

/// More mailboxes than a list that holds all its rows may have.
fn too_many_mailboxes() -> u32 {
    u32::try_from(EAGER_ROWS_MOST.saturating_add(1)).expect("the bound is far below u32")
}

/// A number from QML as a count; a negative one is none.
fn count(number: i32) -> u32 {
    u32::try_from(number).unwrap_or(0)
}

impl qobject::TestSession {
    /// Starts on a store with so many mailboxes and messages.
    pub fn start(self: Pin<&mut Self>, mailboxes: i32, messages: i32) {
        self.start_filled(count(mailboxes), count(messages));
    }

    /// Starts on a store with more mailboxes than the tree may hold, and a few messages.
    pub fn start_with_too_many_mailboxes(self: Pin<&mut Self>) {
        self.start_filled(too_many_mailboxes(), 10);
    }

    fn start_filled(mut self: Pin<&mut Self>, mailboxes: u32, messages: u32) {
        self.as_mut().stop();
        let mut session = self.rust_mut();
        session.program = Some(TestProgram::filled(mailboxes, messages));
        session.stored = Stored {
            mailboxes: (1..=mailboxes).collect(),
            spread: mailboxes,
            messages: (1..=messages).collect(),
            numbered: messages,
        };
    }

    /// Starts on a store with no account.
    pub fn start_empty(mut self: Pin<&mut Self>) {
        self.as_mut().stop();
        self.rust_mut().program = Some(TestProgram::empty());
    }

    /// Asks for one more window, if the program runs.
    pub fn request_window(&self) {
        if let Some(program) = &self.program {
            program.handle().send(Event::WindowRequested);
        }
    }

    /// Commits the message numbered `message` as read.
    ///
    /// # Panics
    ///
    /// When no program runs, or the store does not hold the message.
    pub fn mark_seen(&self, message: i32) {
        let number = count(message);
        assert!(
            self.stored.messages.contains(&number),
            "the store holds message {number}"
        );
        mark_seen(&self.writer(), self.stored.spread, [number]);
    }

    /// Commits one more mailbox.
    ///
    /// # Panics
    ///
    /// When no program runs, or the store refuses the mailbox.
    pub fn add_mailbox(mut self: Pin<&mut Self>) {
        let writer = self.writer();
        let mut session = self.as_mut().rust_mut();
        let number = session.stored.spread.saturating_add(1);
        add_mailbox(&writer, number);
        let _: bool = session.stored.mailboxes.insert(number);
    }

    /// Commits `added` more messages.
    pub fn add_messages(mut self: Pin<&mut Self>, added: i32) {
        let writer = self.writer();
        let mut session = self.as_mut().rust_mut();
        let first = session.stored.numbered.saturating_add(1);
        let last = session.stored.numbered.saturating_add(count(added));
        add_messages(&writer, session.stored.spread, first..=last);
        session.stored.messages.extend(first..=last);
        session.stored.numbered = last;
    }

    /// Removes the `removed` messages numbered last.
    pub fn remove_messages(mut self: Pin<&mut Self>, removed: i32) {
        let writer = self.writer();
        let mut session = self.as_mut().rust_mut();
        let numbers: Vec<u32> = (0..count(removed))
            .map_while(|_| session.stored.messages.pop_last())
            .collect();
        remove_messages(&writer, numbers);
    }

    /// Removes the mailbox at the row `row` of a tree with every row expanded, its messages
    /// first: the store refuses to remove a mailbox that a message still names.
    ///
    /// # Panics
    ///
    /// When no program runs, the tree has no such row, or the store refuses the removal.
    pub fn remove_mailbox(mut self: Pin<&mut Self>, row: i32) {
        let writer = self.writer();
        let mut session = self.as_mut().rust_mut();
        let mailbox = usize::try_from(row)
            .ok()
            .and_then(|at| mailbox_at_row(at, &session.stored.mailboxes))
            .expect("the tree has the row");
        let spread = session.stored.spread;
        let held: Vec<u32> = session
            .stored
            .messages
            .iter()
            .copied()
            .filter(|&number| mailbox_of(number, spread).get().get() == u64::from(mailbox))
            .collect();
        remove_messages(&writer, held.iter().copied());
        remove_mailbox(&writer, mailbox);
        session
            .stored
            .messages
            .retain(|number| !held.contains(number));
        let _: bool = session.stored.mailboxes.remove(&mailbox);
    }

    /// Holds the store's views thread, so that it answers nothing.
    pub fn hold_views(mut self: Pin<&mut Self>) {
        let held = self.program().handle().stall();
        self.as_mut().rust_mut().held = Some(held);
    }

    /// Lets the views thread go on.
    pub fn release_views(self: Pin<&mut Self>) {
        drop(self.rust_mut().held.take());
    }

    /// Asks for rows of a view nothing has open until the store refuses: its views' queue is then
    /// full, as other lists' requests could make it.
    ///
    /// # Panics
    ///
    /// When the store takes more requests than its queue holds, as it does unless the views are
    /// held.
    pub fn fill_views_queue(&self) {
        let handle = self.program().handle();
        let view =
            Id::<ViewDefinition>::from_raw(u64::MAX).expect("the largest number is not zero");
        let refused = (0..=bounds::VIEWS_QUEUE).any(|_| {
            let none = RowIds::new(Vec::new()).expect("no identifier is within the bound");
            handle.rows(view, none).is_err()
        });
        assert!(refused, "the views' queue has a bound");
    }

    /// Stops the program, if it runs.
    pub fn stop(self: Pin<&mut Self>) {
        let mut session = self.rust_mut();
        drop(session.held.take());
        drop(session.program.take());
    }

    /// The program, which the test has started.
    fn program(&self) -> &TestProgram {
        self.program
            .as_ref()
            .expect("the test has started the program")
    }

    /// The store's writer.
    fn writer(&self) -> Writer {
        self.program().handle().writer()
    }
}
