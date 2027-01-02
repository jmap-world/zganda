// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Starting the parts in order, and ending them in order.

use core::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use zganda_app::Event;
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;
use zganda_store::{Store, StoreError};

use crate::StartError;
use crate::inbox::{self, Item, Sender};
use crate::port::{ReadPort, StorePort, ViewsPort};
use crate::shell::Shell;
use crate::sync::thread::JoinHandle;
#[cfg(feature = "testing")]
use crate::testing::{Hooks, Seq, Stalled, Writer};
use crate::view::RowIds;
use crate::{core_thread, log, lookup};

/// Opens the store in `directory` and runs the core on it, showing what it does through `shell`.
///
/// # Errors
///
/// [`StartError::Store`] when the store cannot be opened or read, and [`StartError::Thread`] when
/// a thread cannot be started. Nothing is left running after an error.
pub fn start(directory: &Path, shell: Box<dyn Shell>) -> Result<Runtime, StartError> {
    let (store, _opened) = Store::open(directory)?;
    let views = store.views()?;
    let reader = store.reader()?.ok_or(StoreError::NoReader)?;
    start_on(
        Box::new(store),
        Arc::new(views),
        Box::new(reader),
        shell,
        log::directory(directory),
    )
}

/// Starts the threads on a store that is open, then tells the core that the services are up.
pub(crate) fn start_on(
    store: Box<dyn StorePort>,
    views: Arc<dyn ViewsPort>,
    reader: Box<dyn ReadPort>,
    shell: Box<dyn Shell>,
    log_folder: PathBuf,
) -> Result<Runtime, StartError> {
    let (queue, lookup_thread) = match lookup::start(reader) {
        Ok(started) => started,
        Err(error) => {
            close(store);
            return Err(error);
        }
    };
    let (unwoken, receiver) = inbox::open();
    let core = match core_thread::start(
        unwoken.clone(),
        receiver,
        Arc::clone(&views),
        queue,
        shell,
        log_folder,
    ) {
        Ok(thread) => thread,
        Err(error) => {
            // The closure that did not run is dropped, and the queue of the lookup thread with it.
            join(lookup_thread);
            close(store);
            return Err(error);
        }
    };
    let handle = Handle {
        inbox: unwoken.waking(core.thread().clone()),
        views,
        #[cfg(feature = "testing")]
        hooks: store.hooks(),
    };
    handle.send(Event::Started);
    Ok(Runtime {
        handle,
        parts: Some(Parts {
            core,
            lookup: lookup_thread,
            store,
        }),
    })
}

/// The running program without its front end: the core, the threads that serve it and the store.
///
/// Stopping it, or dropping it, ends every part and waits for each. A front end ends first: it lets
/// go of what its outlets send to, so that no view waits for room in one.
pub struct Runtime {
    handle: Handle,
    /// What runs, until it has been ended.
    parts: Option<Parts>,
}

/// What has to be ended, in the order it is ended in.
struct Parts {
    core: JoinHandle<()>,
    lookup: JoinHandle<()>,
    store: Box<dyn StorePort>,
}

impl Runtime {
    /// A handle that sends events and asks for rows.
    #[must_use]
    pub fn handle(&self) -> Handle {
        self.handle.clone()
    }

    /// Ends every part in order and returns once all have ended. Events the core has not handled
    /// are dropped.
    ///
    /// # Panics
    ///
    /// When a thread panicked, which ends the process before this point under `panic = "abort"`;
    /// only a test build, which unwinds, gets here.
    pub fn stop(mut self) {
        self.end();
    }

    /// Ends the parts, if they have not been ended.
    fn end(&mut self) {
        let Some(Parts {
            core,
            lookup,
            store,
        }) = self.parts.take()
        else {
            return;
        };
        self.handle.inbox.send(Item::Stop);
        // The core's thread drops the queue of the lookup thread, which then ends. Nothing uses
        // the store once both have ended.
        join(core);
        join(lookup);
        close(store);
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.end();
    }
}

/// Written by hand, as the store behind its trait has no printed form.
impl fmt::Debug for Runtime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Runtime").finish_non_exhaustive()
    }
}

/// Waits for `thread` to end.
fn join(thread: JoinHandle<()>) {
    thread
        .join()
        .expect("a panic on a thread of the runtime ends the program, so the thread returns");
}

/// Closes the store. Nobody is left to act on how closing went, and every commit is kept whatever
/// it was.
fn close(store: Box<dyn StorePort>) {
    drop(store.close());
}

/// Sends events to the core and asks the store for rows.
///
/// Neither [`Handle::send`] nor [`Handle::rows`] waits, so the GUI thread may call both. A handle
/// kept after the runtime has stopped sends nothing and is given nothing.
#[derive(Clone)]
pub struct Handle {
    inbox: Sender,
    views: Arc<dyn ViewsPort>,
    /// The way to a real store, for tests.
    #[cfg(feature = "testing")]
    hooks: Option<Hooks>,
}

impl Handle {
    /// Gives `event` to the core, which handles it after everything sent before. It is dropped
    /// when the runtime has stopped.
    pub fn send(&self, event: Event) {
        self.inbox.send(Item::Event(event));
    }

    /// Asks for the rows of `ids` in the message list `view`. They come through the view's outlet.
    /// Nothing comes for a view that is not open, nor for one of another kind.
    ///
    /// # Errors
    ///
    /// Gives `ids` back when the store has no room for the request now, or the runtime has stopped.
    pub fn rows(&self, view: Id<ViewDefinition>, ids: RowIds) -> Result<(), RowIds> {
        self.views.rows(view, ids)
    }

    /// The store's writer, so that a test commits while the runtime runs.
    ///
    /// # Panics
    ///
    /// On a runtime that has no real store.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn writer(&self) -> Writer {
        self.hooks().writer.clone()
    }

    /// Holds the store's views thread until the value returned is dropped, as [`Views::stall`]
    /// does.
    ///
    /// # Panics
    ///
    /// On a runtime that has no real store.
    ///
    /// [`Views::stall`]: zganda_store::Views::stall
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn stall(&self) -> Stalled {
        self.hooks().views.stall()
    }

    /// Waits until the views have seen `seq`, and everything they made has been taken by its
    /// outlet.
    ///
    /// # Errors
    ///
    /// [`StoreError::Closed`] when the store is closed first.
    ///
    /// # Panics
    ///
    /// On a runtime that has no real store.
    #[cfg(feature = "testing")]
    pub fn settle(&self, seq: Seq) -> Result<(), StoreError> {
        self.hooks().views.settle(seq)
    }

    /// The way to the store that the testing methods take.
    #[cfg(feature = "testing")]
    const fn hooks(&self) -> &Hooks {
        self.hooks.as_ref().expect("a runtime on a real store")
    }
}

/// Written by hand, as the views behind their trait have no printed form.
impl fmt::Debug for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Handle").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use zganda_app::{Change, Phase};
    use zganda_store::ViewFault;

    use super::*;
    use crate::sync::{mpsc, thread};
    use crate::tests::stand_in::{
        Call, Log, Opened, RecordingShell, Sinks, StandInReader, StandInStore, StandInViews,
        ViewKind, id,
    };

    const SCHEDULES: usize = 200;

    /// The calls every end of a runtime leaves last.
    const ENDING: [Call; 3] = [Call::ShellDropped, Call::ReaderDropped, Call::StoreClosed];

    /// A runtime on the stand-in, and what shows what it did.
    struct Bench {
        log: Log,
        sinks: Sinks,
        runtime: Runtime,
    }

    impl Bench {
        /// A runtime whose store holds one account with an inbox, and whose shell is what `shell`
        /// makes of a plain one.
        fn start(shell: impl FnOnce(RecordingShell) -> RecordingShell) -> Self {
            let log = Log::default();
            let sinks = Sinks::default();
            let views = StandInViews {
                log: log.clone(),
                sinks: sinks.clone(),
                refusal: None,
            };
            let reader = StandInReader {
                pages: vec![vec![id(1)]],
                mailbox: Some(id(2)),
                ..StandInReader::new(&log)
            };
            let runtime = start_on(
                Box::new(StandInStore { log: log.clone() }),
                Arc::new(views),
                Box::new(reader),
                Box::new(shell(RecordingShell::new(&log))),
                PathBuf::from("log"),
            )
            .unwrap();
            Self {
                log,
                sinks,
                runtime,
            }
        }

        /// A runtime that has opened its first window.
        fn with_a_window() -> Self {
            let (told, changed) = mpsc::channel();
            let bench = Self::start(|shell| RecordingShell {
                told: Some(told),
                ..shell
            });
            // The first changes the shell is given hold both the phase and the window.
            changed.recv().unwrap();
            bench
        }
    }

    /// From the end of the front end on there is only the ending, but for a read: the lookup
    /// thread finishes the one it is at when the core's thread ends.
    fn assert_ended(log: &Log) {
        let calls = log.calls();
        let ending: Vec<&Call> = calls
            .iter()
            .skip_while(|call| **call != Call::ShellDropped)
            .filter(|call| !matches!(call, Call::AccountsRead | Call::MailboxOfRole(_, _)))
            .collect();
        assert_eq!(ending, ENDING.iter().collect::<Vec<_>>(), "{calls:?}");
    }

    fn no_rows() -> RowIds {
        RowIds::new(Vec::new()).unwrap()
    }

    #[test]
    fn start_then_stop_keeps_the_order_and_leaves_nothing() {
        shuttle::check_random(
            || {
                let Bench {
                    log,
                    sinks: _sinks,
                    runtime,
                } = Bench::with_a_window();
                runtime.stop();
                let calls = log.calls();
                let (before, ending) = calls.split_at(calls.len().checked_sub(3).unwrap());
                assert_eq!(ending, ENDING);
                let [
                    Call::AccountsRead,
                    Call::MailboxOfRole(account, _),
                    Call::OutletAsked(ViewKind::Mailboxes, mailboxes_outlet),
                    Call::Opened(Opened {
                        kind: ViewKind::Mailboxes,
                        view: mailboxes,
                        definition: _,
                    }),
                    Call::OutletAsked(ViewKind::Messages, messages_outlet),
                    Call::Opened(Opened {
                        kind: ViewKind::Messages,
                        view: messages,
                        definition: _,
                    }),
                    Call::Changed(changes),
                ] = before
                else {
                    panic!("{before:?}");
                };
                assert_eq!(*account, id(1));
                assert_eq!(mailboxes_outlet, mailboxes);
                assert_eq!(messages_outlet, messages);
                assert!(
                    matches!(
                        changes.as_slice(),
                        [Change::Phase(Phase::Ready), Change::WindowOpened(_, _)]
                    ),
                    "{changes:?}"
                );
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_stop_during_the_start_keeps_the_order() {
        shuttle::check_random(
            || {
                let Bench {
                    log,
                    sinks: _sinks,
                    runtime,
                } = Bench::start(|shell| shell);
                runtime.stop();
                assert_ended(&log);
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_runtime_that_is_dropped_ends_as_one_that_is_stopped() {
        shuttle::check_random(
            || {
                let Bench {
                    log,
                    sinks: _sinks,
                    runtime,
                } = Bench::start(|shell| shell);
                drop(runtime);
                assert_ended(&log);
            },
            SCHEDULES,
        );
    }

    /// Stops while another thread asks for windows and a third ends a view.
    pub(super) fn stop_keeps_the_order_whatever_is_in_flight_body() {
        let Bench {
            log,
            sinks,
            runtime,
        } = Bench::with_a_window();
        let asking = runtime.handle();
        let asker = thread::spawn(move || {
            for _ in 0..5_u8 {
                asking.send(Event::WindowRequested);
            }
        });
        let ender = thread::spawn(move || {
            sinks
                .take(id(1))
                .expect("the first window's view is open until the runtime stops")
                .end(ViewFault::TooManyRows { most: 10_000 });
        });
        let kept = runtime.handle();
        runtime.stop();
        assert_ended(&log);
        asker.join().unwrap();
        ender.join().unwrap();
        assert_ended(&log);
        kept.send(Event::WindowRequested);
        assert_eq!(kept.rows(id(1), no_rows()), Err(no_rows()));
    }

    #[test]
    fn stop_keeps_the_order_whatever_is_in_flight() {
        shuttle::check_random(stop_keeps_the_order_whatever_is_in_flight_body, SCHEDULES);
    }

    /// Under the scheduler a send that waited for the held thread would be a deadlock.
    #[test]
    fn a_sender_never_waits() {
        shuttle::check_random(
            || {
                let (told, changed) = mpsc::channel();
                let (release, hold) = mpsc::channel();
                let Bench {
                    log,
                    sinks: _sinks,
                    runtime,
                } = Bench::start(|shell| RecordingShell {
                    told: Some(told),
                    hold: Some(hold),
                    ..shell
                });
                changed.recv().unwrap();
                let handle = runtime.handle();
                for _ in 0..10_u8 {
                    handle.send(Event::WindowRequested);
                }
                assert_eq!(handle.rows(id(2), no_rows()), Ok(()));
                release.send(()).unwrap();
                runtime.stop();
                assert_ended(&log);
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_store_that_cannot_be_opened_is_the_typed_error() {
        // No thread starts, so there is one order.
        shuttle::check_random(
            || {
                let file = tempfile::NamedTempFile::new().unwrap();
                let log = Log::default();
                let error = start(file.path(), Box::new(RecordingShell::new(&log))).unwrap_err();
                assert!(matches!(error, StartError::Store(_)), "{error:?}");
                assert_eq!(log.calls(), [Call::ShellDropped]);
            },
            1,
        );
    }
}

#[cfg(test)]
mod slow {
    use super::tests::stop_keeps_the_order_whatever_is_in_flight_body;

    /// Fifty times the count of the fast group, as more schedules reach more orders.
    const SCHEDULES: usize = 10_000;

    #[test]
    fn stop_keeps_the_order_over_many_schedules() {
        shuttle::check_random(stop_keeps_the_order_whatever_is_in_flight_body, SCHEDULES);
    }
}
