// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A running program on a store made for a test, for Rust trials and, as `TestSession`, for QML.

use core::pin::Pin;
use core::sync::atomic::{AtomicU32, Ordering};
use core::time::Duration;
use std::fs::DirBuilder;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{env, fs, process};

use cxx_qt::CxxQtType as _;
use zganda_app::{Change, Event};
use zganda_models::list::ASKED_MOST;
use zganda_runtime::testing::{Store, bounds};
use zganda_runtime::{Handle, Runtime};

use super::fill::fill;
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
    /// The program, once started.
    program: Option<TestProgram>,
}

/// A number from QML as a count; a negative one is none.
fn count(number: i32) -> u32 {
    u32::try_from(number).unwrap_or(0)
}

impl qobject::TestSession {
    /// Starts on a store with so many mailboxes and messages.
    pub fn start(mut self: Pin<&mut Self>, mailboxes: i32, messages: i32) {
        self.as_mut().stop();
        self.rust_mut().program = Some(TestProgram::filled(count(mailboxes), count(messages)));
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

    /// Stops the program, if it runs.
    pub fn stop(self: Pin<&mut Self>) {
        drop(self.rust_mut().program.take());
    }
}
