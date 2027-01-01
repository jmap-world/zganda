// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The composition root. It opens the store, runs the core on a thread of its own, hands each
//! effect to the service that performs it, and gives every front end the same [`Handle`]. A front
//! end is a [`Shell`], which [`start`] is given.
//!
//! [`RuntimeHandle`] runs the placeholder core of `zganda-app`, which the programs still use.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::fmt;
use std::io::{Read as _, Write as _};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use zganda_app::placeholder::{Effect, Event, Model, ViewModel, update, view};
use zganda_engine::PlaceholderService;

use crate::sync::mpsc::{self, Sender};
use crate::sync::thread::{self, JoinHandle};

// The unit-test build reads this module from `sync_shuttle.rs`. Two files are used, not items
// under `cfg(test)` and `cfg(not(test))`, because Clippy's `cfg_not_test` refuses code that is
// left out of test builds.
#[cfg_attr(test, path = "sync_shuttle.rs")]
mod sync;

mod core_thread;
mod directory;
mod error;
mod failure;
mod inbox;
mod lookup;
mod port;
mod router;
mod session;
mod shell;
#[cfg(feature = "testing")]
pub mod testing;
pub mod view;

pub use directory::data_directory;
pub use error::StartError;
pub use session::{Handle, Runtime, start};
pub use shell::Shell;

/// The name of the core's thread.
const THREAD_NAME: &str = "zganda-core";

/// The helper's file name, without the platform's executable suffix.
const HELPER_NAME: &str = "zganda-render";

/// Why the runtime could not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeError {
    /// The helper is not at this path, or is not an executable file.
    HelperMissing(PathBuf),
    /// The core's thread could not be started.
    ThreadFailed,
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HelperMissing(path) => write!(
                f,
                "the helper {} is missing or not executable",
                path.display()
            ),
            Self::ThreadFailed => f.write_str("the core's thread could not be started"),
        }
    }
}

impl std::error::Error for RuntimeError {}

/// The path of the helper beside the running program, where the build and the package put it.
///
/// # Errors
///
/// [`RuntimeError::HelperMissing`] with the helper's bare file name when the running program's
/// own path cannot be found.
pub fn helper_path_beside_current_exe() -> Result<PathBuf, RuntimeError> {
    let file_name = format!("{HELPER_NAME}{}", std::env::consts::EXE_SUFFIX);
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(&file_name)))
        .ok_or_else(|| RuntimeError::HelperMissing(PathBuf::from(file_name)))
}

/// `helper` itself when it is an executable file. Each front end checks the helper this way
/// before it shows anything, so that a missing helper stops the program with one message.
///
/// # Errors
///
/// [`RuntimeError::HelperMissing`] when `helper` is missing, is not a regular file, or has no
/// execute permission; on Windows, which has none, when its name does not end in `.exe`.
pub fn executable_helper(helper: PathBuf) -> Result<PathBuf, RuntimeError> {
    if is_executable_file(&helper) {
        Ok(helper)
    } else {
        Err(RuntimeError::HelperMissing(helper))
    }
}

/// A front end's handle on the core's thread.
#[derive(Debug)]
pub struct RuntimeHandle {
    events: Sender<Event>,
    thread: JoinHandle<()>,
}

impl RuntimeHandle {
    /// Starts the core's thread. `on_change` is called on that thread with each view model
    /// that differs from the last one it was given; the first is compared with the view of a
    /// fresh model.
    ///
    /// # Errors
    ///
    /// [`RuntimeError::HelperMissing`] when `helper` is not an executable file, and
    /// [`RuntimeError::ThreadFailed`] when the thread cannot be started.
    pub fn start(
        helper: PathBuf,
        on_change: Box<dyn Fn(ViewModel) + Send>,
    ) -> Result<Self, RuntimeError> {
        let checked = executable_helper(helper)?;
        let (events, received) = mpsc::channel();
        let thread = thread::Builder::new()
            .name(THREAD_NAME.to_owned())
            .spawn(move || {
                let mut core = Core::new(checked, on_change);
                for event in received {
                    core.handle(event);
                }
            })
            .map_err(|_spawn_error| RuntimeError::ThreadFailed)?;
        Ok(Self { events, thread })
    }

    /// Queues an event for the core's thread and returns at once.
    ///
    /// # Panics
    ///
    /// Never in practice: the thread holds the receiving end until [`Self::stop`], and a panic
    /// on it ends the process (`panic = "abort"`).
    pub fn send(&self, event: Event) {
        self.events
            .send(event)
            .expect("the core's thread receives until the handle is stopped");
    }

    /// Lets the thread finish the events already queued, then joins it.
    ///
    /// # Panics
    ///
    /// When the thread panicked, which ends the process before this point under
    /// `panic = "abort"`; only a test build, which unwinds, gets here.
    pub fn stop(self) {
        drop(self.events);
        self.thread
            .join()
            .expect("the core's thread does not panic: a panic aborts the process");
    }
}

/// The state that lives on the core's thread.
struct Core {
    helper: PathBuf,
    on_change: Box<dyn Fn(ViewModel) + Send>,
    service: PlaceholderService,
    model: Model,
    /// The view model the front end was last given.
    shown: ViewModel,
}

impl Core {
    fn new(helper: PathBuf, on_change: Box<dyn Fn(ViewModel) + Send>) -> Self {
        let model = Model::default();
        let shown = view(&model);
        Self {
            helper,
            on_change,
            service: PlaceholderService,
            model,
            shown,
        }
    }

    /// Runs `update` for the event and for every event its effects answer with, telling the
    /// front end after each one whose view model changed.
    fn handle(&mut self, pressed_or_answered: Event) {
        let mut pending = VecDeque::from([pressed_or_answered]);
        while let Some(event) = pending.pop_front() {
            let effects = update(&mut self.model, event);
            pending.extend(effects.into_iter().map(|effect| self.route(effect)));
            let current = view(&self.model);
            if current != self.shown {
                (self.on_change)(current.clone());
                self.shown = current;
            }
        }
    }

    /// Does the work an effect asks for and returns the event that answers it.
    fn route(&self, effect: Effect) -> Event {
        match effect {
            Effect::AskService => Event::ServiceAnswered(self.service.answer()),
            Effect::AskHelper(bytes) => match ask_helper(&self.helper, &bytes) {
                Ok(count) => Event::HelperAnswered(count),
                Err(message) => Event::HelperFailed(message),
            },
        }
    }
}

/// Whether `path` is a regular file that someone may execute.
#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

/// Whether `path` is a regular file with the name of a program. Windows has no permission bit
/// that says a file may be executed: the suffix of its name does.
#[cfg(windows)]
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .is_some_and(|suffix| suffix.eq_ignore_ascii_case(std::env::consts::EXE_EXTENSION))
}

/// Starts the helper, writes `bytes` to it, closes its input and reads its one decimal line.
/// Every failure is returned as one line of text.
fn ask_helper(helper: &Path, bytes: &[u8]) -> Result<u64, String> {
    let mut child = Command::new(helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("could not start the helper {}: {error}", helper.display()))?;
    // Dropping the handle closes the helper's input, which tells it the bytes are complete.
    let written = child
        .stdin
        .take()
        .map_or(Ok(()), |mut input| input.write_all(bytes));
    let mut output = Vec::new();
    let read = child
        .stdout
        .take()
        .map_or(Ok(0), |mut stdout| stdout.read_to_end(&mut output));
    let status = child
        .wait()
        .map_err(|error| format!("could not wait for the helper: {error}"))?;
    // An early exit also breaks the pipe; the exit status says more than the write error.
    if !status.success() {
        return Err(format!("the helper failed: {status}"));
    }
    written.map_err(|error| format!("could not write to the helper: {error}"))?;
    // The count of bytes read is not needed: `output` holds them.
    let _: usize = read.map_err(|error| format!("could not read the helper's answer: {error}"))?;
    let text = String::from_utf8(output)
        .map_err(|error| format!("the helper's answer is not UTF-8: {error}"))?;
    text.strip_suffix('\n')
        .and_then(|line| line.parse::<u64>().ok())
        .ok_or_else(|| format!("the helper's answer is not one decimal line: {text:?}"))
}

#[cfg(test)]
mod tests {
    pub(crate) mod stand_in;

    use super::*;

    #[test]
    fn each_error_says_what_went_wrong() {
        assert_eq!(
            RuntimeError::HelperMissing(PathBuf::from("/nonexistent/zganda-render")).to_string(),
            "the helper /nonexistent/zganda-render is missing or not executable",
            "the missing helper is named by its path"
        );
        assert_eq!(
            RuntimeError::ThreadFailed.to_string(),
            "the core's thread could not be started",
            "a thread that did not start"
        );
    }

    #[test]
    fn a_missing_helper_is_refused_before_the_thread_starts() {
        let missing = PathBuf::from("/nonexistent/zganda-render");
        let result = RuntimeHandle::start(missing.clone(), Box::new(|_view| {}));
        assert_eq!(
            result.map(|_handle| ()),
            Err(RuntimeError::HelperMissing(missing))
        );
    }

    /// A directory of this test's own, removed when the value is dropped, also on a panic.
    fn temp_dir() -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix("zganda-runtime-unit-")
            .tempdir()
            .unwrap()
    }

    #[test]
    fn a_helper_without_execute_permission_is_refused() {
        let dir = temp_dir();
        let helper = dir.path().join("zganda-render");
        std::fs::write(&helper, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o644)).unwrap();
        let result = RuntimeHandle::start(helper.clone(), Box::new(|_view| {}));
        assert_eq!(
            result.map(|_handle| ()),
            Err(RuntimeError::HelperMissing(helper))
        );
    }

    #[test]
    fn a_directory_is_refused_as_the_helper() {
        let dir = temp_dir();
        let helper = dir.path().join("zganda-render");
        std::fs::create_dir_all(&helper).unwrap();
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();
        let result = RuntimeHandle::start(helper.clone(), Box::new(|_view| {}));
        assert_eq!(
            result.map(|_handle| ()),
            Err(RuntimeError::HelperMissing(helper))
        );
    }

    #[test]
    fn the_helper_is_looked_for_beside_the_program() {
        let path = helper_path_beside_current_exe().unwrap();
        assert_eq!(
            path.parent(),
            std::env::current_exe().unwrap().parent(),
            "{}",
            path.display()
        );
        assert!(path.ends_with(format!("zganda-render{}", std::env::consts::EXE_SUFFIX)));
    }

    /// Whatever order the two threads run in, `stop` returns only after every queued event has
    /// been handled, and the front end sees each change once, in order.
    #[test]
    fn stop_delivers_every_queued_event_under_any_schedule() {
        shuttle::check_random(
            || {
                let helper = std::env::current_exe().unwrap();
                let (changes, views) = mpsc::channel();
                let handle = RuntimeHandle::start(
                    helper,
                    Box::new(move |view| {
                        changes.send(view.service_answer).unwrap();
                    }),
                )
                .unwrap();
                for answer in 1..=3 {
                    handle.send(Event::ServiceAnswered(answer));
                }
                handle.stop();
                let seen: Vec<Option<u32>> = views.try_iter().collect();
                assert_eq!(seen, vec![Some(1), Some(2), Some(3)]);
            },
            1000,
        );
    }

    #[test]
    fn only_a_changed_view_model_is_sent() {
        // The core's thread is a `shuttle` thread in this build, so it starts only inside a
        // `shuttle` check.
        shuttle::check_random(
            || {
                // This test's own executable stands in for the helper; no event here asks for it.
                let helper = std::env::current_exe().unwrap();
                let (changes, views) = mpsc::channel();
                let handle =
                    RuntimeHandle::start(helper, Box::new(move |view| changes.send(view).unwrap()))
                        .unwrap();
                handle.send(Event::ServiceAnswered(7));
                handle.send(Event::ServiceAnswered(7));
                handle.stop();
                let sent: Vec<ViewModel> = views.try_iter().collect();
                assert_eq!(
                    sent,
                    vec![ViewModel {
                        service_answer: Some(7),
                        helper_bytes: None,
                        helper_error: None
                    }]
                );
            },
            100,
        );
    }
}
