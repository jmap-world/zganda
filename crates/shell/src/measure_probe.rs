// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `ZgandaMeasureProbe` and of what it reads from Qt: the window's
//! `frameSwapped` signal and Qt's version. The probe's code is in `testing::measure`; this file
//! holds declarations only.

// CXX-Qt names the Rust side of an object only as `super::<type>`.
pub use super::measure::MeasureProbe;

/// The bridge; public because cxx and CXX-Qt make their items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod ffi {
    // SAFETY: an alias of `cxx-qt-lib`'s own type, declared through its own header.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
    }

    // SAFETY: an alias of the model this crate's other bridge declares, through the header CXX-Qt
    // generates for it, which defines the class in the global namespace.
    unsafe extern "C++" {
        include!("zganda-shell/src/message_list_model.cxxqt.h");
        /// The message list.
        type MessageListModel = crate::model::message_list_model::qobject::MessageListModel;
    }

    // SAFETY: from QtQuick/qquickwindow.h of Qt 6.12: `class QQuickWindow : public QWindow`,
    // whose `Q_SIGNALS` hold `void frameSwapped()`.
    unsafe extern "C++Qt" {
        include!(<QtQuick/QQuickWindow>);
        /// The window Qt Quick draws into.
        #[qobject]
        type QQuickWindow;

        /// Emitted once a frame has been shown: on the render thread when the render loop has
        /// one, else on the GUI thread.
        #[qsignal]
        #[cxx_name = "frameSwapped"]
        fn frame_swapped(self: Pin<&mut QQuickWindow>);
    }

    // SAFETY: from QtCore/qtversion.h of Qt 6.12: `const char *qVersion() noexcept`, which
    // returns the version of the Qt library loaded at run time as a static string ending in a NUL
    // byte.
    unsafe extern "C++" {
        include!(<QtCore/QtVersion>);
        /// The version of the Qt library the program runs with.
        #[must_use]
        #[cxx_name = "qVersion"]
        fn qt_version() -> *const c_char;
    }

    extern "RustQt" {
        /// The probe, seen from QML.
        #[qobject]
        #[qml_element]
        type ZgandaMeasureProbe = super::MeasureProbe;

        /// Starts a scenario named `name`, ending any scenario under way first. `waits` says
        /// whether the scenario includes waiting for rows to arrive from the source, which the
        /// record notes beside its times. `startup` says whether it shows the process's first
        /// window, whose turns of the loop have the startup limit as their budget rather than the
        /// stall limit.
        #[qinvokable]
        #[cxx_name = "beginScenario"]
        fn begin_scenario(
            self: Pin<&mut ZgandaMeasureProbe>,
            name: &QString,
            waits: bool,
            startup: bool,
        );

        /// Notes, for the scenario under way, how many rows it brought on show.
        #[qinvokable]
        #[cxx_name = "rowsTouched"]
        fn rows_touched(self: Pin<&mut ZgandaMeasureProbe>, rows: i64);

        /// The number of rows the message list's cache holds at most.
        #[qinvokable]
        #[cxx_name = "cacheRows"]
        fn cache_rows(self: &ZgandaMeasureProbe) -> i64;

        /// The number of rows the message list asks for at once at most.
        #[qinvokable]
        #[cxx_name = "askedMost"]
        fn asked_most(self: &ZgandaMeasureProbe) -> i64;

        /// Ends the scenario under way, if any, keeps what it measured for the record, and returns
        /// how many frames the window showed during it; 0 when no scenario was under way.
        #[qinvokable]
        #[cxx_name = "endScenario"]
        fn end_scenario(self: Pin<&mut ZgandaMeasureProbe>) -> i64;

        /// The longest turn of the event loop in the last scenario ended, in milliseconds; 0
        /// before any scenario has ended.
        #[qinvokable]
        #[cxx_name = "lastLongestTurnMs"]
        fn last_longest_turn_ms(self: &ZgandaMeasureProbe) -> f64;

        /// The longest a turn of the event loop could take in the last scenario ended, in
        /// milliseconds: the startup limit for a scenario begun as the startup, else the stall
        /// limit.
        #[qinvokable]
        #[cxx_name = "lastBudgetMs"]
        fn last_budget_ms(self: &ZgandaMeasureProbe) -> f64;

        /// How many frames the attached window has shown since it was attached, in a scenario
        /// or not.
        #[qinvokable]
        #[cxx_name = "framesShown"]
        fn frames_shown(self: &ZgandaMeasureProbe) -> i64;

        /// The program's resident memory in KiB, or -1 when it cannot be read.
        #[qinvokable]
        #[cxx_name = "residentKib"]
        fn resident_kib(self: &ZgandaMeasureProbe) -> i64;

        /// The calls of the message list's `data` since the program started.
        #[qinvokable]
        #[cxx_name = "countData"]
        fn count_data(self: &ZgandaMeasureProbe) -> i64;

        /// The delegates reported created since the probe was made.
        #[qinvokable]
        #[cxx_name = "countDelegates"]
        fn count_delegates(self: &ZgandaMeasureProbe) -> i64;

        /// The delegates reported reused since the probe was made.
        #[qinvokable]
        #[cxx_name = "countReuses"]
        fn count_reuses(self: &ZgandaMeasureProbe) -> i64;

        /// A delegate of the test was created; called from its `Component.onCompleted`.
        #[qinvokable]
        #[cxx_name = "delegateCreated"]
        fn delegate_created(self: Pin<&mut ZgandaMeasureProbe>);

        /// A delegate of the test was taken from the view's pool; called from its
        /// `ListView.onReused`.
        #[qinvokable]
        #[cxx_name = "delegateReused"]
        fn delegate_reused(self: Pin<&mut ZgandaMeasureProbe>);

        /// Names the renderer (from `GraphicsInfo.api`) and the device pixel ratio the window
        /// draws at, which only QML knows, for the record.
        #[qinvokable]
        fn describe(
            self: Pin<&mut ZgandaMeasureProbe>,
            renderer: &QString,
            device_pixel_ratio: f64,
        );

        /// Drops the hops timed so far: each runs from a selection asked of a window to the change
        /// that shows it being applied.
        #[qinvokable]
        #[cxx_name = "forgetHops"]
        fn forget_hops(self: &ZgandaMeasureProbe);

        /// How many hops have been timed since they were last dropped.
        #[qinvokable]
        #[cxx_name = "hopCount"]
        fn hop_count(self: &ZgandaMeasureProbe) -> i64;

        /// Keeps the hops timed so far for the record.
        #[qinvokable]
        #[cxx_name = "keepHops"]
        fn keep_hops(self: Pin<&mut ZgandaMeasureProbe>);

        /// The directory the record and the captures go to, created if missing:
        /// `ZGANDA_MEASURE_DIR`, else `target/measure`; empty when it cannot be created.
        #[qinvokable]
        #[cxx_name = "outputDir"]
        fn output_dir(self: &ZgandaMeasureProbe) -> QString;

        /// Writes the record to `path` as JSON, and returns whether it was written.
        #[qinvokable]
        fn write(self: &ZgandaMeasureProbe, path: &QString) -> bool;

        /// Runs the event loop for `ms` milliseconds, as `ZgandaStallProbe.idle` does: Qt Quick
        /// Test's `wait` would sleep the GUI thread, which the probe would measure.
        #[qinvokable]
        fn idle(self: &ZgandaMeasureProbe, ms: i32);
    }

    // SAFETY: the window pointer comes from QML, which hands a live window or null.
    unsafe extern "RustQt" {
        /// Records the swap times of `window` from now on, in place of any window attached
        /// before; a null window is ignored.
        ///
        /// # Safety
        ///
        /// `window` is null or points to a live window.
        #[qinvokable]
        unsafe fn attach(self: Pin<&mut ZgandaMeasureProbe>, window: *mut QQuickWindow);

        /// Drops what `list` is timing, from a request the store takes to its first rows.
        ///
        /// # Safety
        ///
        /// `list` is null or points to a live list.
        #[qinvokable]
        #[cxx_name = "forgetAsk"]
        unsafe fn forget_ask(self: &ZgandaMeasureProbe, list: *mut MessageListModel);

        /// Keeps the time `list`'s last timed request took for the record, and returns it in
        /// milliseconds; -1 when there is none.
        ///
        /// # Safety
        ///
        /// `list` is null or points to a live list.
        #[qinvokable]
        #[cxx_name = "keepAsk"]
        unsafe fn keep_ask(self: Pin<&mut ZgandaMeasureProbe>, list: *mut MessageListModel) -> f64;
    }
}
