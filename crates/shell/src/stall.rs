// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! [`StallDetector`], which reports each time the GUI thread's event loop is held longer than a
//! frame, and `ZgandaStallProbe`, through which a Qt Quick test reads one.
//!
//! A thread of the detector's own sends the GUI thread a heartbeat: it queues a closure to an
//! object living there, waits for the closure to run, and then, after a short pause, sends the
//! next. The closure runs on the loop's next turn, so the time from sending to running is how
//! long the loop was held. An answer later than [`STALL_LIMIT`] is recorded as a stall.
//!
//! The event dispatcher's own `awake` and `aboutToBlock` signals do not serve: which work falls
//! between them depends on the dispatcher. The `GLib` dispatcher, which Qt uses on Linux and, when
//! Qt is built with `GLib`, for the `offscreen` platform on macOS, emits `aboutToBlock` before it
//! waits and delivers events, and `awake` after; Qt's Unix dispatcher runs timers after
//! `aboutToBlock`. The heartbeat sees every hold of the thread alike.
//!
//! The detector measures wall time: on a loaded machine it records stalls the code did not
//! cause. The loop must be running, as `exec` and Qt Quick Test run it: while code on the GUI
//! thread runs outside the loop, every heartbeat waits.

use core::fmt::{self, Write as _};
use core::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cxx::UniquePtr;
use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _};
use cxx_qt_lib::{QCoreApplication, QString};

/// The longest the event loop may be held without a stall: one frame at 60 Hz. A longer hold
/// delays the next frame and any input waiting behind it.
pub const STALL_LIMIT: Duration = Duration::from_millis(16);

/// The longest any turn of the event loop may be held while a window opens.
///
/// Every turn outside it and [`SWITCH_LIMIT`]'s keeps [`STALL_LIMIT`]. Qt makes a window, its style and its first frame in
/// turns of the loop that nobody can split, and it does so once for each window. The first window
/// of a process also has Qt fill its font database and look up its fallback fonts.
pub const OPENING_LIMIT: Duration = Duration::from_millis(150);

/// The longest any turn of the event loop may be held while a window switches between mailboxes.
///
/// A switch lays out and creates a whole screen of rows in one turn, which takes about a frame, so
/// [`STALL_LIMIT`] would fail it at random. This is far below what a slow change of the lists
/// costs, and too short for a person to notice.
pub const SWITCH_LIMIT: Duration = Duration::from_millis(50);

/// The pause between one heartbeat's answer and the next heartbeat. A hold that starts during
/// the pause is seen from the next heartbeat on, so it is measured short by up to this pause,
/// plus however late the operating system wakes the heartbeat's thread and runs it; a shorter
/// pause wakes both threads more often.
const PAUSE: Duration = Duration::from_millis(2);

/// The pause between two turns of [`ffi::ZgandaStallProbe::idle`]. Without it each test process
/// keeps a processor busy, and several running at once slow each other down; with it a hold the
/// probe records is at most this much longer than the work that made it, against Qt Quick
/// Test's 10 ms.
const IDLE_PAUSE: Duration = Duration::from_millis(1);

/// The bridge; public because cxx and CXX-Qt make their items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod ffi {
    // SAFETY: an alias of `cxx-qt-lib`'s own type, declared through its own header.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        /// The object on the GUI thread that the heartbeat's closures are queued to.
        #[qobject]
        type ZgandaHeartbeat = super::Heartbeat;
    }

    impl cxx_qt::Threading for ZgandaHeartbeat {}

    extern "RustQt" {
        /// A stall detector of the GUI thread, seen from QML: a Qt Quick test creates one, arms
        /// it when its scenario starts and reads the stalls when it ends.
        #[qobject]
        #[qml_element]
        type ZgandaStallProbe = super::StallProbe;

        /// Forgets what was recorded so far and starts recording.
        #[qinvokable]
        fn arm(self: &ZgandaStallProbe);

        /// How many stalls were recorded since the probe was armed, a hold under way included.
        #[qinvokable]
        #[cxx_name = "stallCount"]
        fn stall_count(self: &ZgandaStallProbe) -> i32;

        /// The longest hold of the loop since the probe was armed, one under way included, in
        /// milliseconds.
        #[qinvokable]
        #[cxx_name = "longestMs"]
        fn longest_ms(self: &ZgandaStallProbe) -> f64;

        /// One line for each stall: its length, and when it started.
        #[qinvokable]
        fn report(self: &ZgandaStallProbe) -> QString;

        /// [`OPENING_LIMIT`](super::OPENING_LIMIT), in milliseconds.
        #[qinvokable]
        #[cxx_name = "openingLimitMs"]
        fn opening_limit_ms(self: &ZgandaStallProbe) -> f64;

        /// [`SWITCH_LIMIT`](super::SWITCH_LIMIT), in milliseconds.
        #[qinvokable]
        #[cxx_name = "switchLimitMs"]
        fn switch_limit_ms(self: &ZgandaStallProbe) -> f64;
    }

    impl cxx_qt::Threading for ZgandaStallProbe {}

    extern "RustQt" {
        /// Runs the event loop for `ms` milliseconds and returns, so that a test waits with the
        /// loop turning and pausing at most 1 ms between turns. Qt Quick Test's `wait` sleeps
        /// the GUI thread for up to 10 ms between turns, which the probe would record as a hold
        /// of the loop.
        #[qinvokable]
        fn idle(self: &ZgandaStallProbe, ms: i32);
    }

    // SAFETY: from QtCore/qcoreapplication.h, `static QCoreApplication
    // *QCoreApplication::instance()`, which gives the application object, or null before one is
    // created. The type is declared opaque here, apart from `cxx-qt-lib`'s binding of the same
    // class, because Rust allows the static only on a type of this crate.
    unsafe extern "C++" {
        include!(<QtCore/QCoreApplication>);
        /// Qt's `QCoreApplication`, for its static `instance` alone.
        #[cxx_name = "QCoreApplication"]
        type ApplicationObject;

        /// The application object, or null when there is none.
        #[must_use]
        #[Self = "ApplicationObject"]
        fn instance() -> *mut ApplicationObject;
    }

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructors CXX-Qt generates, `ZgandaHeartbeat(QObject *parent = nullptr)` and
    // `ZgandaStallProbe(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates the heartbeat's object with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "heartbeat_new"]
        fn make_unique() -> UniquePtr<ZgandaHeartbeat>;

        /// Creates a probe with no parent, owned by Rust, which detects the calling thread's
        /// stalls.
        #[must_use]
        #[rust_name = "stall_probe_new"]
        fn make_unique() -> UniquePtr<ZgandaStallProbe>;
    }

    impl UniquePtr<ZgandaHeartbeat> {}
    impl UniquePtr<ZgandaStallProbe> {}
}

/// The Rust side of `ZgandaHeartbeat`, which holds nothing: the object is only somewhere on the
/// GUI thread to queue closures to.
#[derive(Debug, Default)]
pub struct Heartbeat;

/// A hold of the event loop longer than [`STALL_LIMIT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stall {
    /// When the hold was first seen, counted from the moment the detector was armed.
    pub started: Duration,
    /// How long the loop took to answer.
    pub length: Duration,
}

/// What the detector has seen.
#[derive(Debug, Default)]
struct StallLog {
    /// When the detector was armed; `None` until then, and nothing is recorded.
    armed: Option<Instant>,
    /// Heartbeats answered since the detector was installed.
    turns: u64,
    /// The longest wait for an answer since the detector was armed.
    longest: Duration,
    /// The stalls since the detector was armed. Each lasted more than [`STALL_LIMIT`], so their
    /// number is bounded by the length of the run.
    stalls: Vec<Stall>,
    /// The number of the last heartbeat answered; heartbeats are numbered from 1.
    answered: u64,
    /// The heartbeat waiting for its answer, by number, and when it was sent.
    in_flight: Option<(u64, Instant)>,
}

impl StallLog {
    /// Heartbeat `number` was sent at `sent`. Its answer may already have come: the closure can
    /// run before the heartbeat's thread takes the lock, and then nothing waits.
    const fn sent(&mut self, number: u64, sent: Instant) {
        if self.answered < number {
            self.in_flight = Some((number, sent));
        }
    }

    /// Heartbeat `number` was answered at `now`. One answered before its sending was recorded
    /// waited for no time.
    fn answer(&mut self, number: u64, now: Instant) {
        self.answered = number;
        self.turns = self.turns.saturating_add(1);
        let sent = match self.in_flight.take() {
            Some((waiting, sent)) if waiting == number => sent,
            other => {
                self.in_flight = other;
                now
            }
        };
        if let Some(stall) = self.wait(sent, now) {
            self.longest = self.longest.max(stall.length);
            if stall.length > STALL_LIMIT {
                self.stalls.push(stall);
            }
        }
    }

    /// The wait from `sent` to `now`, counted only after arming, so that the work that arms the
    /// detector, such as loading the window, is not taken for a stall; `None` when unarmed.
    fn wait(&self, sent: Instant, now: Instant) -> Option<Stall> {
        let armed = self.armed?;
        let begun = sent.max(armed);
        Some(Stall {
            started: begun.saturating_duration_since(armed),
            length: now.saturating_duration_since(begun),
        })
    }

    /// The wait of the heartbeat not yet answered, up to `now`. A test that reads the detector
    /// on the GUI thread while that thread is held sees the hold this way, before the loop can
    /// answer.
    fn waiting(&self, now: Instant) -> Option<Stall> {
        let (_number, sent) = self.in_flight?;
        self.wait(sent, now)
    }

    /// The stalls recorded, then the hold under way if it is already longer than the limit.
    fn stalls(&self, now: Instant) -> Vec<Stall> {
        let mut stalls = self.stalls.clone();
        stalls.extend(self.waiting(now).filter(|stall| stall.length > STALL_LIMIT));
        stalls
    }

    /// The longest wait, the one under way included.
    fn longest(&self, now: Instant) -> Duration {
        self.waiting(now)
            .map_or(self.longest, |stall| self.longest.max(stall.length))
    }
}

/// The log, even if a thread panicked while holding it: each update leaves it whole.
fn lock(log: &Mutex<StallLog>) -> MutexGuard<'_, StallLog> {
    log.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reports each time the calling thread's event loop is held longer than [`STALL_LIMIT`].
///
/// It counts the heartbeats the loop answers from the moment it is installed, and records stalls
/// only once armed. It is installed, armed and read on the thread whose loop it watches.
pub struct StallDetector {
    /// Written by the closures the loop runs, which must be `Send`, and read by the detector.
    log: Arc<Mutex<StallLog>>,
    /// Set when the detector is dropped, to end the heartbeat's thread.
    stop: Arc<AtomicBool>,
    /// The heartbeat's thread, joined when the detector is dropped.
    beater: Option<JoinHandle<()>>,
    /// The object the closures are queued to. It is dropped after the thread is joined, so a
    /// closure is never queued to it once it is gone.
    _heartbeat: UniquePtr<ffi::ZgandaHeartbeat>,
}

impl StallDetector {
    /// Starts the heartbeat to the calling thread, which must run an event loop for the
    /// heartbeats to be answered.
    ///
    /// # Panics
    ///
    /// When the operating system cannot start the heartbeat's thread.
    #[must_use]
    pub fn install() -> Self {
        let heartbeat = ffi::heartbeat_new();
        let qt_thread = heartbeat.qt_thread();
        let log = Arc::new(Mutex::new(StallLog::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let beat_log = Arc::clone(&log);
        let beat_stop = Arc::clone(&stop);
        let beater = thread::Builder::new()
            .name("stall-heartbeat".to_owned())
            .spawn(move || beat(&qt_thread, &beat_log, &beat_stop))
            .expect("the operating system starts the heartbeat's thread");
        Self {
            log,
            stop,
            beater: Some(beater),
            _heartbeat: heartbeat,
        }
    }

    /// Forgets the stalls and the longest wait recorded so far and starts recording, with times
    /// counted from now. A heartbeat already waiting counts from now.
    pub fn arm(&self) {
        let mut log = lock(&self.log);
        log.armed = Some(Instant::now());
        log.longest = Duration::ZERO;
        log.stalls.clear();
    }

    /// How many heartbeats the loop has answered since the detector was installed; each was
    /// answered on a turn of the loop.
    #[must_use]
    pub fn turns(&self) -> u64 {
        lock(&self.log).turns
    }

    /// The stalls recorded since the detector was armed, oldest first, and last the hold under
    /// way if it already lasts longer than [`STALL_LIMIT`], with its length so far.
    #[must_use]
    pub fn stalls(&self) -> Vec<Stall> {
        lock(&self.log).stalls(Instant::now())
    }

    /// The longest the loop took to answer a heartbeat since the detector was armed, stall or
    /// not, the wait under way included; zero when it has waited for none.
    #[must_use]
    pub fn longest(&self) -> Duration {
        lock(&self.log).longest(Instant::now())
    }

    /// One line for each stall of [`Self::stalls`]: its length, and when it started.
    #[must_use]
    pub fn report(&self) -> String {
        let mut text = String::new();
        for stall in &self.stalls() {
            // Writing to a `String` cannot fail.
            writeln!(
                text,
                "the loop was held {:.1} ms, from {:.3} s after arming",
                milliseconds(stall.length),
                stall.started.as_secs_f64()
            )
            .unwrap_or_default();
        }
        text
    }
}

impl Drop for StallDetector {
    /// Ends the heartbeat's thread and waits for it, at most one pause and one wait for an
    /// answer later, so that nothing queues to the heartbeat's object after it is gone.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(beater) = self.beater.take() {
            // The thread's panic has been reported on standard error already; a drop has no
            // one to hand it to.
            beater.join().unwrap_or_default();
        }
    }
}

/// Names the type and nothing else: the object is Qt's, and nothing in it is the probe's.
impl fmt::Debug for ffi::ApplicationObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationObject")
    }
}

impl fmt::Debug for StallDetector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StallDetector")
            .field("log", &self.log)
            .finish_non_exhaustive()
    }
}

/// The heartbeat's thread: sends a heartbeat, waits for its answer, pauses, and again, until
/// `stop` is set or the heartbeat's object is gone.
///
/// It waits for each answer one pause at a time, so that it sees `stop` while the loop does not
/// run, as when the GUI thread is dropping the detector.
fn beat(
    qt_thread: &CxxQtThread<ffi::ZgandaHeartbeat>,
    log: &Arc<Mutex<StallLog>>,
    stop: &AtomicBool,
) {
    let mut number: u64 = 0;
    while !stop.load(Ordering::Relaxed) {
        thread::sleep(PAUSE);
        number = number.saturating_add(1);
        let (answered, answer) = mpsc::sync_channel(1);
        let answer_log = Arc::clone(log);
        let queued = qt_thread.queue(move |_heartbeat: Pin<&mut ffi::ZgandaHeartbeat>| {
            lock(&answer_log).answer(number, Instant::now());
            // The thread may have stopped waiting; nothing is lost if it has.
            answered.send(()).unwrap_or_default();
        });
        if queued.is_err() {
            return;
        }
        // The time is taken once the heartbeat is queued, not before: the GUI thread can answer
        // only from then on, and a delay of this thread before queueing, as on a loaded machine,
        // is not a hold of the GUI thread. A delay after queueing makes the wait measured short,
        // never long, so the detector misses rather than invents a stall.
        lock(log).sent(number, Instant::now());
        loop {
            match answer.recv_timeout(PAUSE) {
                Ok(()) => break,
                Err(RecvTimeoutError::Timeout) => {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

/// A duration in milliseconds, with its fraction.
#[must_use]
pub fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0_f64
}

/// The Rust side of `ZgandaStallProbe`: a detector of the thread that created it.
#[derive(Debug)]
pub struct StallProbe {
    detector: StallDetector,
}

impl Default for StallProbe {
    /// Installs the detector; QML creates the probe on the GUI thread.
    fn default() -> Self {
        Self {
            detector: StallDetector::install(),
        }
    }
}

impl ffi::ZgandaStallProbe {
    /// Forgets what was recorded so far and starts recording.
    pub fn arm(&self) {
        self.rust().detector.arm();
    }

    /// How many stalls were recorded since the probe was armed; the largest `i32` if more.
    #[must_use]
    pub fn stall_count(&self) -> i32 {
        i32::try_from(self.rust().detector.stalls().len()).unwrap_or(i32::MAX)
    }

    /// The longest hold of the loop since the probe was armed, in milliseconds.
    #[must_use]
    pub fn longest_ms(&self) -> f64 {
        milliseconds(self.rust().detector.longest())
    }

    /// One line for each stall since the probe was armed.
    #[must_use]
    pub fn report(&self) -> QString {
        QString::from(&self.rust().detector.report())
    }

    /// [`OPENING_LIMIT`] in milliseconds.
    #[must_use]
    pub fn opening_limit_ms(&self) -> f64 {
        milliseconds(OPENING_LIMIT)
    }

    /// [`SWITCH_LIMIT`] in milliseconds.
    #[must_use]
    pub fn switch_limit_ms(&self) -> f64 {
        milliseconds(SWITCH_LIMIT)
    }

    /// Turns the calling thread's event loop until `ms` milliseconds have passed; a negative
    /// number is taken as 0. See [`idle`].
    pub fn idle(&self, ms: i32) {
        idle(Duration::from_millis(u64::try_from(ms).unwrap_or(0)));
    }
}

/// Turns the calling thread's event loop until `length` has passed.
///
/// Each turn handles the events pending, then the thread pauses for `IDLE_PAUSE` before the
/// next. A turn that waits until an event arrives would not pause at all, but needs Qt's
/// `QEventLoop::ProcessEventsFlags`, a type inside a class, which cxx cannot name.
///
/// # Panics
///
/// When there is no application object: QML runs only inside one.
pub fn idle(length: Duration) {
    // SAFETY: Qt returns the application object or null, and both types name Qt's
    // `QCoreApplication`, so the pointer is one to `cxx-qt-lib`'s type as well. The object
    // outlives every QML call, which runs inside its event loop.
    let application = unsafe {
        ffi::ApplicationObject::instance()
            .cast::<QCoreApplication>()
            .as_ref()
    }
    .expect("QML runs inside an application object");
    let started = Instant::now();
    while started.elapsed() < length {
        application.process_events();
        thread::sleep(IDLE_PAUSE.min(length.saturating_sub(started.elapsed())));
    }
}
