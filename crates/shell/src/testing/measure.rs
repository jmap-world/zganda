// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `ZgandaMeasureProbe` (declared in `testing::probe`), through which a Qt Quick
//! test measures the lists in a real window and writes what it measured to a JSON record.
//!
//! A test names each scenario as it begins and ends it. For each, the probe records the swap
//! times of the window it is attached to, the longest turn of the GUI thread's event loop (from a
//! [`StallDetector`]), the calls of the message list's `data` and the delegates the test's
//! delegates report creating and reusing, and the program's resident memory at the start and at
//! the end. The record also names the machine, the Qt version, the renderer, the render loop and
//! the build profile, without which a figure cannot be compared with another.
//!
//! Two times are kept beside the scenarios. A hop is the time from a selection asked of a window
//! to the change that shows it being applied, both on the GUI thread ([`hop_asked`],
//! [`hop_applied`]). The ask-to-arrival time runs from a list's request being taken by the store to
//! that list draining the first rows of it ([`AskTimer`]).
//!
//! The frame times are swap times from the window's `frameSwapped` signal: the time between two
//! frames shown, stamped on the thread that shows them (the render thread under a threaded render
//! loop) through a direct connection. The first frame time of a scenario runs from its start,
//! each later one from the frame before, and an interval in which nothing on screen changed
//! counts too; so a scenario is made of continuous motion, and a long frame time reads as how
//! long the screen went without a new frame.
//!
//! While a scenario runs, the test waits through [`idle`], which pauses the GUI thread for at
//! most 1 ms between turns of its loop; work the loop would start in that pause starts up to
//! 1 ms late, which is the most this way of waiting adds to a frame time or a loop turn.

use core::cell::{Cell, RefCell};
use core::fmt::{self, Write as _};
use core::pin::Pin;
use std::ffi::CStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cxx_qt::{ConnectionType, CxxQtType as _, QMetaObjectConnectionGuard};
use cxx_qt_lib::QString;

use zganda_models::list::{ASKED_MOST, CACHE_ROWS};

use super::probe::ffi;
use super::stall::{OPENING_LIMIT, STALL_LIMIT, StallDetector, idle, milliseconds};

/// The most frame times one scenario keeps: about 18 minutes at 60 Hz, far longer than any
/// scenario runs. Frames beyond it are counted and not kept.
pub const FRAMES_MOST: usize = 65_536;

/// The most scenarios one record keeps; a test names each of its scenarios by hand.
pub const SCENARIOS_MOST: usize = 1_024;

/// The most hops, and the most ask-to-arrival times, one record keeps.
pub const SAMPLES_MOST: usize = 10_000;

/// Where the record and the captures go when `ZGANDA_MEASURE_DIR` is not set, relative to the
/// working directory.
const DEFAULT_DIR: &str = "target/measure";

/// The calls of the message list's `data` since the program started. The list counts them on
/// the GUI thread; a counter shared by every list keeps the list's own state free of test code.
static DATA_CALLS: AtomicU64 = AtomicU64::new(0);

/// Counts one call of the message list's `data`.
pub fn count_data_call() {
    let _: u64 = DATA_CALLS.fetch_add(1, Ordering::Relaxed);
}

thread_local! {
    /// When the selection under way was asked for, until its change is applied.
    static HOP_ASKED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// The hops timed since [`forget_hops`], at most [`SAMPLES_MOST`].
    static HOPS: RefCell<Vec<Duration>> = const { RefCell::new(Vec::new()) };
}

/// A selection is about to be sent to the core.
pub fn hop_asked() {
    HOP_ASKED.set(Some(Instant::now()));
}

/// The change that shows a selection has been applied.
pub fn hop_applied() {
    let Some(asked) = HOP_ASKED.take() else {
        return;
    };
    HOPS.with_borrow_mut(|hops| {
        if hops.len() < SAMPLES_MOST {
            hops.push(asked.elapsed());
        }
    });
}

/// The ask-to-arrival time of one list.
#[derive(Debug, Default)]
pub struct AskTimer {
    /// When the store took the oldest request whose rows have not arrived.
    asked: Cell<Option<Instant>>,
    /// The time the last request timed took.
    answered: Cell<Option<Duration>>,
}

impl AskTimer {
    /// The store took a request.
    pub fn taken(&self) {
        if self.asked.get().is_none() {
            self.asked.set(Some(Instant::now()));
        }
    }

    /// The list drained rows.
    pub fn arrived(&self) {
        if let Some(asked) = self.asked.take() {
            self.answered.set(Some(asked.elapsed()));
        }
    }

    /// Drops the request being timed and the time of the last one.
    pub fn forget(&self) {
        self.asked.set(None);
        self.answered.set(None);
    }

    /// The time of the last request timed, which is then gone.
    fn take(&self) -> Option<Duration> {
        self.answered.take()
    }
}

/// The frames of the scenario under way, written on the thread that shows them.
#[derive(Debug, Default)]
struct Frames {
    /// When the last frame of the scenario was shown, or the scenario started; `None` while no
    /// scenario runs, and frames shown then are not recorded.
    last: Option<Instant>,
    /// The time to each frame since the one before, at most [`FRAMES_MOST`].
    times: Vec<Duration>,
    /// Frames shown once `times` was full.
    dropped: u64,
    /// Every frame shown since the window was attached, in a scenario or not.
    total: u64,
}

impl Frames {
    /// A frame was shown at `now`.
    fn shown(&mut self, now: Instant) {
        self.total = self.total.saturating_add(1);
        let Some(last) = self.last.as_mut() else {
            return;
        };
        let since = now.saturating_duration_since(*last);
        *last = now;
        if self.times.len() < FRAMES_MOST {
            self.times.push(since);
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }
}

/// The frames, even if a thread panicked while holding them: each update leaves them whole.
fn lock(frames: &Mutex<Frames>) -> MutexGuard<'_, Frames> {
    frames.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the probe's counters read when a scenario starts.
#[derive(Debug, Clone, Copy)]
struct Counts {
    data: u64,
    created: u64,
    reused: u64,
}

/// A scenario under way.
#[derive(Debug)]
struct Running {
    name: String,
    waits: bool,
    budget: Duration,
    rows_touched: Option<u64>,
    started: Instant,
    counts: Counts,
    resident_before: Option<u64>,
}

/// What one scenario measured.
#[derive(Debug)]
struct Scenario {
    name: String,
    waits: bool,
    /// The longest a turn of the loop may take in this scenario.
    budget: Duration,
    rows_touched: Option<u64>,
    duration: Duration,
    frames: usize,
    frames_dropped: u64,
    worst_frame: Option<Duration>,
    p99_frame: Option<Duration>,
    longest_turn: Duration,
    stalls: usize,
    data_calls: u64,
    created: u64,
    reused: u64,
    resident_before: Option<u64>,
    resident_after: Option<u64>,
}

/// The Rust side of `ZgandaMeasureProbe`.
pub struct MeasureProbe {
    detector: StallDetector,
    /// Shared with the connection's closure, which runs on the thread that shows the frames.
    frames: Arc<Mutex<Frames>>,
    /// The connection to the window's `frameSwapped`, closed when the probe is dropped.
    connection: Option<QMetaObjectConnectionGuard>,
    created: u64,
    reused: u64,
    renderer: String,
    device_pixel_ratio: f64,
    running: Option<Running>,
    scenarios: Vec<Scenario>,
    /// The hops kept for the record.
    hops: Vec<Duration>,
    /// The ask-to-arrival times kept for the record, at most [`SAMPLES_MOST`].
    asks: Vec<Duration>,
    /// The longest turn of the loop in the last scenario ended, and that scenario's budget, kept
    /// even when the record is full.
    last_longest_turn: Duration,
    last_budget: Duration,
}

impl Default for MeasureProbe {
    /// Installs the detector; QML creates the probe on the GUI thread.
    fn default() -> Self {
        Self {
            detector: StallDetector::install(),
            frames: Arc::default(),
            connection: None,
            created: 0,
            reused: 0,
            renderer: String::new(),
            device_pixel_ratio: 0.0_f64,
            running: None,
            scenarios: Vec::new(),
            hops: Vec::new(),
            asks: Vec::new(),
            last_longest_turn: Duration::ZERO,
            last_budget: STALL_LIMIT,
        }
    }
}

/// Written by hand, as the connection has no `Debug`.
impl fmt::Debug for MeasureProbe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MeasureProbe")
            .field("attached", &self.connection.is_some())
            .field("running", &self.running)
            .field("scenarios", &self.scenarios.len())
            .finish_non_exhaustive()
    }
}

/// Names the type and nothing else: the object is Qt's.
impl fmt::Debug for ffi::QQuickWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QQuickWindow")
    }
}

impl ffi::ZgandaMeasureProbe {
    /// Connects to `window`'s `frameSwapped`, replacing any window attached before.
    ///
    /// # Safety
    ///
    /// `window` is null or points to a live window.
    pub unsafe fn attach(mut self: Pin<&mut Self>, window: *mut ffi::QQuickWindow) {
        // SAFETY: the caller's promise.
        let Some(live) = (unsafe { window.as_mut() }) else {
            return;
        };
        // SAFETY: a Qt object never moves, so pinning it is sound.
        let pinned = unsafe { Pin::new_unchecked(live) };
        let frames = Arc::clone(&self.frames);
        // A direct connection runs on the thread that shows the frame, so the time is taken when
        // the frame is shown, not when the GUI thread next turns.
        let connection = pinned.connect_frame_swapped(
            move |_window| lock(&frames).shown(Instant::now()),
            ConnectionType::DirectConnection,
        );
        self.as_mut().rust_mut().connection = Some(connection);
    }

    /// Ends any scenario under way, then starts one named `name`, whose budget is
    /// [`OPENING_LIMIT`] when `opening` holds and [`STALL_LIMIT`] otherwise.
    pub fn begin_scenario(mut self: Pin<&mut Self>, name: &QString, waits: bool, opening: bool) {
        // A scenario ended by starting the next one has its frames in the record already.
        let _: usize = self.as_mut().close_scenario();
        let counts = self.counts();
        let resident_before = resident();
        self.detector.arm();
        {
            let mut frames = lock(&self.frames);
            frames.last = Some(Instant::now());
            frames.times.clear();
            frames.dropped = 0;
        }
        self.as_mut().rust_mut().running = Some(Running {
            name: name.to_string(),
            waits,
            budget: if opening { OPENING_LIMIT } else { STALL_LIMIT },
            rows_touched: None,
            started: Instant::now(),
            counts,
            resident_before,
        });
    }

    /// Ends the scenario under way and keeps what it measured, unless the record is full;
    /// returns how many frames were shown during it.
    #[must_use]
    pub fn end_scenario(self: Pin<&mut Self>) -> i64 {
        saturating_i64(u64::try_from(self.close_scenario()).unwrap_or(u64::MAX))
    }

    /// Ends the scenario under way, keeps what it measured unless the record is full, and returns
    /// how many frames were shown during it.
    fn close_scenario(mut self: Pin<&mut Self>) -> usize {
        let Some(running) = self.as_mut().rust_mut().running.take() else {
            return 0;
        };
        let duration = running.started.elapsed();
        let running_budget = running.budget;
        let (mut times, dropped) = {
            let mut frames = lock(&self.frames);
            frames.last = None;
            (
                core::mem::take(&mut frames.times),
                core::mem::take(&mut frames.dropped),
            )
        };
        let longest_turn = self.detector.longest();
        let stalls = self.detector.stalls().len();
        let counts = self.counts();
        times.sort_unstable();
        let shown = times.len();
        let scenario = Scenario {
            name: running.name,
            waits: running.waits,
            budget: running.budget,
            rows_touched: running.rows_touched,
            duration,
            frames: times.len(),
            frames_dropped: dropped,
            worst_frame: times.last().copied(),
            p99_frame: percentile_99(&times),
            longest_turn,
            stalls,
            data_calls: counts.data.saturating_sub(running.counts.data),
            created: counts.created.saturating_sub(running.counts.created),
            reused: counts.reused.saturating_sub(running.counts.reused),
            resident_before: running.resident_before,
            resident_after: resident(),
        };
        let probe = self.as_mut().rust_mut().get_mut();
        probe.last_longest_turn = longest_turn;
        probe.last_budget = running_budget;
        if probe.scenarios.len() < SCENARIOS_MOST {
            probe.scenarios.push(scenario);
        }
        shown
    }

    /// The longest turn of the loop in the last scenario ended, in milliseconds.
    #[must_use]
    pub fn last_longest_turn_ms(&self) -> f64 {
        milliseconds(self.last_longest_turn)
    }

    /// The budget of the last scenario ended, in milliseconds.
    #[must_use]
    pub fn last_budget_ms(&self) -> f64 {
        milliseconds(self.last_budget)
    }

    /// Every frame the attached window has shown.
    #[must_use]
    pub fn frames_shown(&self) -> i64 {
        saturating_i64(lock(&self.frames).total)
    }

    /// Notes the rows the scenario under way brought on show; a negative number is taken as 0.
    pub fn rows_touched(self: Pin<&mut Self>, rows: i64) {
        if let Some(running) = self.rust_mut().get_mut().running.as_mut() {
            running.rows_touched = Some(u64::try_from(rows).unwrap_or(0));
        }
    }

    /// The models' [`CACHE_ROWS`].
    #[must_use]
    pub fn cache_rows(&self) -> i64 {
        saturating_i64(u64::try_from(CACHE_ROWS.get()).unwrap_or(u64::MAX))
    }

    /// The models' [`ASKED_MOST`].
    #[must_use]
    pub fn asked_most(&self) -> i64 {
        saturating_i64(u64::try_from(ASKED_MOST.get()).unwrap_or(u64::MAX))
    }

    /// Drops the hops timed so far.
    pub fn forget_hops(&self) {
        HOP_ASKED.set(None);
        HOPS.with_borrow_mut(Vec::clear);
    }

    /// How many hops have been timed since they were last dropped.
    #[must_use]
    pub fn hop_count(&self) -> i64 {
        saturating_i64(HOPS.with_borrow(|hops| u64::try_from(hops.len()).unwrap_or(u64::MAX)))
    }

    /// Keeps the hops timed so far for the record.
    pub fn keep_hops(self: Pin<&mut Self>) {
        self.rust_mut().hops = HOPS.take();
    }

    /// Drops what `list` is timing.
    ///
    /// # Safety
    ///
    /// `list` is null or points to a live list.
    pub unsafe fn forget_ask(&self, list: *mut ffi::MessageListModel) {
        // SAFETY: the caller's promise.
        if let Some(live) = unsafe { list.as_ref() } {
            live.ask_timer().forget();
        }
    }

    /// Keeps the ask-to-arrival time of `list`'s last request timed for the record, and returns it
    /// in milliseconds; -1 when there is none.
    ///
    /// # Safety
    ///
    /// `list` is null or points to a live list.
    #[must_use]
    pub unsafe fn keep_ask(self: Pin<&mut Self>, list: *mut ffi::MessageListModel) -> f64 {
        // SAFETY: the caller's promise.
        let timed = unsafe { list.as_ref() }.and_then(|live| live.ask_timer().take());
        let Some(time) = timed else {
            return -1.0_f64;
        };
        let mut probe = self.rust_mut();
        if probe.asks.len() < SAMPLES_MOST {
            probe.asks.push(time);
        }
        milliseconds(time)
    }

    /// The counters as they read now.
    fn counts(&self) -> Counts {
        Counts {
            data: DATA_CALLS.load(Ordering::Relaxed),
            created: self.created,
            reused: self.reused,
        }
    }

    /// The resident memory in KiB, or -1.
    #[must_use]
    pub fn resident_kib(&self) -> i64 {
        resident()
            .and_then(|kib| i64::try_from(kib).ok())
            .unwrap_or(-1)
    }

    /// The calls of the message list's `data`.
    #[must_use]
    pub fn count_data(&self) -> i64 {
        saturating_i64(DATA_CALLS.load(Ordering::Relaxed))
    }

    /// The delegates reported created.
    #[must_use]
    pub fn count_delegates(&self) -> i64 {
        saturating_i64(self.created)
    }

    /// The delegates reported reused.
    #[must_use]
    pub fn count_reuses(&self) -> i64 {
        saturating_i64(self.reused)
    }

    /// Counts one delegate created.
    pub fn delegate_created(self: Pin<&mut Self>) {
        let mut probe = self.rust_mut();
        probe.created = probe.created.saturating_add(1);
    }

    /// Counts one delegate reused.
    pub fn delegate_reused(self: Pin<&mut Self>) {
        let mut probe = self.rust_mut();
        probe.reused = probe.reused.saturating_add(1);
    }

    /// Keeps the renderer's name and the device pixel ratio for the record.
    pub fn describe(self: Pin<&mut Self>, renderer: &QString, device_pixel_ratio: f64) {
        let mut probe = self.rust_mut();
        probe.renderer = renderer.to_string();
        probe.device_pixel_ratio = device_pixel_ratio;
    }

    /// The output directory, created; empty when it cannot be.
    #[must_use]
    pub fn output_dir(&self) -> QString {
        let dir = std::env::var_os("ZGANDA_MEASURE_DIR")
            .map_or_else(|| PathBuf::from(DEFAULT_DIR), PathBuf::from);
        let made = fs::create_dir_all(&dir).and_then(|()| fs::canonicalize(&dir));
        made.map_or_else(
            |_error| QString::default(),
            |path| QString::from(&*path.to_string_lossy()),
        )
    }

    /// Writes the record to `path`; `false` when it cannot.
    #[must_use]
    pub fn write(&self, path: &QString) -> bool {
        let record = record(
            &Environment::now(&self.renderer, self.device_pixel_ratio),
            &self.scenarios,
            &self.hops,
            &self.asks,
        );
        fs::write(Path::new(&path.to_string()), record).is_ok()
    }

    /// Turns the event loop for `ms` milliseconds; a negative number is taken as 0.
    pub fn idle(&self, ms: i32) {
        idle(Duration::from_millis(u64::try_from(ms).unwrap_or(0)));
    }
}

/// A count as QML's integer, the largest one if it does not fit.
fn saturating_i64(count: u64) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

/// The 99th percentile of `sorted`, ascending: the smallest time at least 99 in 100 frames do
/// not exceed. `None` for no frames.
fn percentile_99(sorted: &[Duration]) -> Option<Duration> {
    let rank = sorted.len().saturating_mul(99).div_ceil(100);
    sorted.get(rank.checked_sub(1)?).copied()
}

/// The program's resident memory in KiB, as `ps` reports it on macOS and on Linux alike.
fn resident() -> Option<u64> {
    let pid = std::process::id().to_string();
    output_of("ps", &["-o", "rss=", "-p", &pid])?
        .trim()
        .parse()
        .ok()
}

/// The standard output of `program` run with `arguments`, if it ran and succeeded.
fn output_of(program: &str, arguments: &[&str]) -> Option<String> {
    let output = Command::new(program).args(arguments).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

/// The value after the first `:` of the first line of `text` that starts with `key`.
fn field(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == key).then(|| value.trim().to_owned())
    })
}

/// The processor's model: from `sysctl` on macOS, from `/proc/cpuinfo` or `lscpu` on Linux,
/// whose ARM processors have no "model name" in `/proc/cpuinfo`.
fn cpu_model() -> Option<String> {
    let from_sysctl = || {
        output_of("sysctl", &["-n", "machdep.cpu.brand_string"]).map(|text| text.trim().to_owned())
    };
    let from_cpuinfo = || field(&fs::read_to_string("/proc/cpuinfo").ok()?, "model name");
    let from_lscpu = || field(&output_of("lscpu", &[])?, "Model name");
    let named = |model: &String| !model.is_empty();
    from_sysctl()
        .filter(named)
        .or_else(|| from_cpuinfo().filter(named))
        .or_else(|| from_lscpu().filter(named))
}

/// What the record says of where it was measured.
struct Environment {
    machine: Option<String>,
    cpu: Option<String>,
    qt: Option<String>,
    renderer: String,
    render_loop: String,
    profile: &'static str,
    /// `QT_SCALE_FACTOR`, 1 when it is unset, `None` when it is not a number.
    scale_factor: Option<f64>,
    /// The ratio of device pixels to the window's own, the platform's ratio times the scale
    /// factor: 2 on a Retina display at scale factor 1.
    device_pixel_ratio: f64,
}

impl Environment {
    /// The machine, the Qt version, the render loop and the build profile as they are now, with
    /// what QML gave.
    fn now(renderer: &str, device_pixel_ratio: f64) -> Self {
        let pointer = ffi::qt_version();
        let qt = (!pointer.is_null()).then(|| {
            // SAFETY: the pointer is not null, and Qt returns a static string ending in a NUL
            // byte.
            unsafe { CStr::from_ptr(pointer) }
                .to_string_lossy()
                .into_owned()
        });
        Self {
            machine: output_of("uname", &["-sm"]).map(|text| text.trim().to_owned()),
            cpu: cpu_model(),
            qt,
            renderer: renderer.to_owned(),
            render_loop: std::env::var("QSG_RENDER_LOOP")
                .ok()
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| "default".to_owned()),
            profile: if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            },
            scale_factor: std::env::var("QT_SCALE_FACTOR")
                .map_or(Some(1.0_f64), |value| value.trim().parse().ok()),
            device_pixel_ratio,
        }
    }
}

/// `text` as a JSON string.
fn json_string(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len().saturating_add(2));
    quoted.push('"');
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            control if control.is_control() => {
                // Writing to a `String` cannot fail.
                write!(quoted, "\\u{:04x}", u32::from(control)).unwrap_or_default();
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// An optional string as JSON.
fn json_text(text: Option<&str>) -> String {
    text.map_or_else(|| "null".to_owned(), json_string)
}

/// A number as JSON, `null` when it is not finite.
fn json_number(value: f64) -> String {
    if value.is_finite() {
        format!("{value:.3}")
    } else {
        "null".to_owned()
    }
}

/// A duration in milliseconds as JSON.
fn json_ms(duration: Option<Duration>) -> String {
    duration.map_or_else(
        || "null".to_owned(),
        |length| json_number(milliseconds(length)),
    )
}

/// An optional count as JSON.
fn json_count(count: Option<u64>) -> String {
    count.map_or_else(|| "null".to_owned(), |value| value.to_string())
}

/// The calls of `data` per row a delegate was bound to, created or reused; `null` with none.
fn per_row(calls: u64, rows: u64) -> String {
    match (u32::try_from(calls), u32::try_from(rows)) {
        (Ok(small_calls), Ok(small_rows)) if small_rows > 0 => {
            json_number(f64::from(small_calls) / f64::from(small_rows))
        }
        _ => "null".to_owned(),
    }
}

/// Times in milliseconds as a JSON array.
fn json_times(times: &[Duration]) -> String {
    let items: Vec<String> = times.iter().map(|&time| json_ms(Some(time))).collect();
    format!("[{}]", items.join(", "))
}

/// The hops as JSON: how many, the median, the worst and each one; `null` with none.
fn json_hops(hops: &[Duration]) -> String {
    let mut sorted = hops.to_vec();
    sorted.sort_unstable();
    let Some(&worst) = sorted.last() else {
        return "null".to_owned();
    };
    format!(
        "{{\"count\": {}, \"median\": {}, \"worst\": {}, \"samples\": {}}}",
        sorted.len(),
        json_ms(sorted.get(sorted.len().div_euclid(2)).copied()),
        json_ms(Some(worst)),
        json_times(hops)
    )
}

/// The record, as JSON.
fn record(
    environment: &Environment,
    scenarios: &[Scenario],
    hops: &[Duration],
    asks: &[Duration],
) -> String {
    let mut text = String::new();
    let lines = [
        format!(
            "  \"machine\": {},",
            json_text(environment.machine.as_deref())
        ),
        format!("  \"cpu\": {},", json_text(environment.cpu.as_deref())),
        format!("  \"qt\": {},", json_text(environment.qt.as_deref())),
        format!("  \"renderer\": {},", json_string(&environment.renderer)),
        format!(
            "  \"render_loop\": {},",
            json_string(&environment.render_loop)
        ),
        format!("  \"profile\": {},", json_string(environment.profile)),
        format!(
            "  \"scale_factor\": {},",
            environment
                .scale_factor
                .map_or_else(|| "null".to_owned(), json_number)
        ),
        format!(
            "  \"device_pixel_ratio\": {},",
            json_number(environment.device_pixel_ratio)
        ),
        format!("  \"hop_ms\": {},", json_hops(hops)),
        format!("  \"ask_to_arrival_ms\": {},", json_times(asks)),
    ];
    text.push_str("{\n");
    for line in lines {
        text.push_str(&line);
        text.push('\n');
    }
    text.push_str("  \"scenarios\": [");
    for (number, scenario) in scenarios.iter().enumerate() {
        if number > 0 {
            text.push(',');
        }
        let bound = scenario.created.saturating_add(scenario.reused);
        // Writing to a `String` cannot fail.
        write!(
            text,
            "\n    {{\n      \"name\": {},\n      \"waits_for_rows\": {},\n      \
             \"rows_touched\": {},\n      \"duration_ms\": {},\n      \"frames\": {},\n      \
             \"frames_not_kept\": {},\n      \"worst_frame_ms\": {},\n      \
             \"p99_frame_ms\": {},\n      \"longest_loop_turn_ms\": {},\n      \"budget_ms\": {},\n      \"over_budget\": {},\n      \
             \"stalls\": {},\n      \
             \"data_calls\": {},\n      \"data_calls_per_row\": {},\n      \
             \"delegates_created\": {},\n      \"delegates_reused\": {},\n      \
             \"resident_kib_before\": {},\n      \"resident_kib_after\": {}\n    }}",
            json_string(&scenario.name),
            scenario.waits,
            json_count(scenario.rows_touched),
            json_ms(Some(scenario.duration)),
            scenario.frames,
            scenario.frames_dropped,
            json_ms(scenario.worst_frame),
            json_ms(scenario.p99_frame),
            json_ms(Some(scenario.longest_turn)),
            json_ms(Some(scenario.budget)),
            scenario.longest_turn > scenario.budget,
            scenario.stalls,
            scenario.data_calls,
            per_row(scenario.data_calls, bound),
            scenario.created,
            scenario.reused,
            json_count(scenario.resident_before),
            json_count(scenario.resident_after),
        )
        .unwrap_or_default();
    }
    text.push_str("\n  ]\n}\n");
    text
}
