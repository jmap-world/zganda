// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The command line: the second front end. It starts the same runtime as the window, waits for
//! start-up to end and writes the phase and the number of windows. It links no Qt and opens no
//! folder.

#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::mem::ManuallyDrop;
use std::path::Path;
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use zganda_app::{Change, Event, Folder, Phase, RequestFailure, WindowId};
use zganda_domain::diff::AggregateDiff;
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_runtime::view::{Discard, EagerSent, ListSent, Outlet, RecordSent};
use zganda_runtime::{Handle, Shell, data_directory, start};

/// How long the command line waits for start-up to end. It takes milliseconds; a store that has
/// not answered in thirty seconds is reported rather than waited for.
const PHASE_BOUND: Duration = Duration::from_secs(30);

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // Nothing is left to do if standard error is closed too.
            writeln!(io::stderr().lock(), "zganda-cli: {message}").unwrap_or_default();
            ExitCode::FAILURE
        }
    }
}

/// Starts the program on its data directory and writes where start-up ended; every failure is
/// one line of text.
fn run() -> Result<(), String> {
    let directory = data_directory().map_err(|error| error.to_string())?;
    let (sender, changes) = mpsc::channel();
    // The handle is there once the runtime has started, and the shell is made before.
    let handle = Arc::new(OnceLock::<Handle>::new());
    let refusing = Arc::clone(&handle);
    let shell = Reporting {
        changes: sender,
        events: Box::new(move |event| {
            refusing
                .get()
                .expect("a folder is asked for by an event, which only the handle sends")
                .send(event);
        }),
    };
    let runtime = start(&directory, Box::new(shell)).map_err(|error| error.to_string())?;
    handle
        .set(runtime.handle())
        .expect("the handle is set once");
    drop(handle);
    let (running, shown) = wait_for_start_up(runtime, &changes, PHASE_BOUND)?;
    write_lines(io::stdout().lock(), shown)
        .map_err(|error| format!("could not write the answer: {error}"))?;
    running.stop();
    Ok(())
}

/// The shell of the command line: it hands on what changed, wants the rows of no view and opens
/// no folder.
struct Reporting {
    changes: Sender<Vec<Change>>,
    /// Gives the core an event.
    events: Box<dyn Fn(Event) + Send>,
}

impl Shell for Reporting {
    fn changes(&mut self, changes: Vec<Change>) {
        // Once this program has stopped listening, a later change has no reader.
        self.changes.send(changes).unwrap_or_default();
    }

    fn messages(&mut self, _view: Id<ViewDefinition>) -> Box<dyn Outlet<ListSent<Message>>> {
        Box::new(Discard)
    }

    fn mailboxes(&mut self, _view: Id<ViewDefinition>) -> Box<dyn Outlet<EagerSent<Mailbox>>> {
        Box::new(Discard)
    }

    fn mailbox(&mut self, _view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Mailbox>>> {
        Box::new(Discard)
    }

    fn message(&mut self, _view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Message>>> {
        Box::new(Discard)
    }

    fn count(&mut self, _view: Id<ViewDefinition>) -> Box<dyn Outlet<AggregateDiff>> {
        Box::new(Discard)
    }

    fn open_folder(&mut self, window: Option<WindowId>, folder: Folder, _path: &Path) {
        if window.is_some() {
            (self.events)(Event::FolderNotOpened { window, folder });
        }
    }
}

/// What the changes so far leave: where start-up is and how many windows are open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shown {
    phase: Phase,
    windows: usize,
}

impl Shown {
    /// Before the first change.
    const STARTING: Self = Self {
        phase: Phase::Starting,
        windows: 0,
    };

    const fn apply(&mut self, change: &Change) {
        match change {
            Change::Phase(phase) => self.phase = *phase,
            Change::WindowOpened(_, _) => {
                self.windows = self
                    .windows
                    .checked_add(1)
                    .expect("fewer windows are open than a count holds");
            }
            Change::WindowClosed(_) => {
                self.windows = self
                    .windows
                    .checked_sub(1)
                    .expect("only a window that was opened is closed");
            }
            // Nothing here shows text at a size, takes a key or draws a window.
            Change::TextSize(_) | Change::SingleKeys(_) | Change::Window(_, _) => {}
        }
    }

    /// Whether start-up has ended. A program that is ready has still to open its first window.
    const fn is_settled(self) -> bool {
        match self.phase {
            Phase::Starting => false,
            Phase::Ready => self.windows > 0,
            Phase::NoAccount | Phase::Failed(RequestFailure::Store) => true,
        }
    }
}

/// Waits as [`wait_for_phase`] does, and gives back `running`, which runs the program, once
/// start-up has ended. When it does not end, `running` is never dropped.
fn wait_for_start_up<T>(
    running: T,
    changes: &Receiver<Vec<Change>>,
    bound: Duration,
) -> Result<(T, Shown), String> {
    // Dropping the runtime joins its threads, and one that did not answer would hold the
    // program for ever. So it is not dropped when the wait fails: the threads end with the
    // process, and what the store has committed is already in its log.
    let held = ManuallyDrop::new(running);
    let shown = wait_for_phase(changes, bound)?;
    Ok((ManuallyDrop::into_inner(held), shown))
}

/// Waits up to `bound` for start-up to end.
fn wait_for_phase(changes: &Receiver<Vec<Change>>, bound: Duration) -> Result<Shown, String> {
    let began = Instant::now();
    let mut shown = Shown::STARTING;
    while !shown.is_settled() {
        match changes.recv_timeout(bound.saturating_sub(began.elapsed())) {
            Ok(batch) => {
                for change in &batch {
                    shown.apply(change);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                return Err(format!("no answer within {} s", bound.as_secs()));
            }
            Err(RecvTimeoutError::Disconnected) => {
                return Err("the core's thread ended without an answer".to_owned());
            }
        }
    }
    Ok(shown)
}

/// The word for `phase` in the program's output.
const fn phase_word(phase: Phase) -> &'static str {
    match phase {
        Phase::Starting => "starting",
        Phase::Ready => "ready",
        Phase::NoAccount => "no-account",
        Phase::Failed(RequestFailure::Store) => "failed-store",
    }
}

/// Writes the two `name=value` lines.
fn write_lines(mut output: impl Write, shown: Shown) -> io::Result<()> {
    let Shown { phase, windows } = shown;
    writeln!(output, "phase={}", phase_word(phase))?;
    writeln!(output, "windows={windows}")?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::num::NonZeroU64;

    use zganda_app::{Frame, Pane, WindowView};

    use super::*;

    fn opened(number: u64) -> Change {
        Change::WindowOpened(
            WindowId::new(NonZeroU64::new(number).unwrap()),
            WindowView {
                mailboxes: Pane {
                    view: Id::from_raw(number).unwrap(),
                    failure: None,
                },
                selected: None,
                frame: Frame::default(),
            },
        )
    }

    #[test]
    fn the_changes_fold_into_a_phase_and_a_count() {
        let mut shown = Shown::STARTING;
        for change in [
            Change::Phase(Phase::Ready),
            opened(1),
            opened(2),
            Change::WindowClosed(WindowId::new(NonZeroU64::MIN)),
        ] {
            shown.apply(&change);
        }
        assert_eq!(
            shown,
            Shown {
                phase: Phase::Ready,
                windows: 1
            }
        );
    }

    #[test]
    fn each_phase_has_its_word() {
        assert_eq!(phase_word(Phase::Starting), "starting");
        assert_eq!(phase_word(Phase::Ready), "ready");
        assert_eq!(phase_word(Phase::NoAccount), "no-account");
        assert_eq!(
            phase_word(Phase::Failed(RequestFailure::Store)),
            "failed-store"
        );
    }

    #[test]
    fn the_wait_ends_once_there_is_an_answer() {
        let (sender, changes) = mpsc::channel();
        // Ready is not an answer until the first window is there.
        sender.send(vec![Change::Phase(Phase::Ready)]).unwrap();
        sender.send(vec![opened(1)]).unwrap();
        assert_eq!(
            wait_for_phase(&changes, Duration::ZERO),
            Ok(Shown {
                phase: Phase::Ready,
                windows: 1
            })
        );
        sender.send(vec![Change::Phase(Phase::NoAccount)]).unwrap();
        assert_eq!(
            wait_for_phase(&changes, Duration::ZERO),
            Ok(Shown {
                phase: Phase::NoAccount,
                windows: 0
            })
        );
    }

    #[test]
    fn a_folder_is_refused() {
        let (events, sent) = mpsc::channel();
        let (changes, _changed) = mpsc::channel();
        let mut shell = Reporting {
            changes,
            events: Box::new(move |event| events.send(event).unwrap()),
        };
        let window = Some(WindowId::new(NonZeroU64::MIN));
        // The core has no place for a refusal that belongs to no window, so it is not told.
        shell.open_folder(None, Folder::Log, Path::new("log"));
        shell.open_folder(window, Folder::Log, Path::new("log"));
        assert_eq!(
            sent.try_iter().collect::<Vec<_>>(),
            [Event::FolderNotOpened {
                window,
                folder: Folder::Log
            }]
        );
    }

    #[test]
    fn the_wait_is_bounded() {
        // A zero bound times out at once on an empty channel; no real time passes.
        let (sender, changes) = mpsc::channel();
        assert_eq!(
            wait_for_phase(&changes, Duration::ZERO),
            Err("no answer within 0 s".to_owned())
        );
        drop(sender);
        assert_eq!(
            wait_for_phase(&changes, Duration::ZERO),
            Err("the core's thread ended without an answer".to_owned())
        );
    }

    /// Records that it was dropped, which for the runtime means waiting for its threads.
    struct Joins<'a>(&'a Cell<bool>);

    impl Drop for Joins<'_> {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }

    #[test]
    fn a_start_up_that_does_not_end_is_not_waited_for_again() {
        let (_sender, changes) = mpsc::channel();
        let joined = Cell::new(false);
        let waited = wait_for_start_up(Joins(&joined), &changes, Duration::ZERO);
        assert_eq!(
            waited.map(|(_running, shown)| shown),
            Err("no answer within 0 s".to_owned())
        );
        assert!(!joined.get(), "the threads that did not answer were joined");
    }

    #[test]
    fn the_two_lines_are_written() {
        let mut output = Vec::new();
        let shown = Shown {
            phase: Phase::NoAccount,
            windows: 0,
        };
        write_lines(&mut output, shown).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "phase=no-account\nwindows=0\n"
        );
    }
}
