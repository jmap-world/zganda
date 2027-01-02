// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! [`TestApplication`], the application object a test program runs models under, started as the
//! window starts its own but on Qt's `offscreen` platform, so that no display is needed.

use core::fmt;
use core::pin::Pin;
use std::ffi::OsString;
use std::ptr;

use cxx_qt::casting::Upcast as _;
use cxx_qt_lib::QGuiApplication;

use crate::testing::opener;
use crate::{Application, StartupPaths};

/// The declarations; public because cxx and CXX-Qt make their items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod ffi {
    // SAFETY: aliases of CXX-Qt's `QObject` and of the declaration in `kde.rs`, each through
    // Qt's header. CXX-Qt declares `QObject` only in a bridge that declares a `QObject` type of
    // its own, which this one does not.
    unsafe extern "C++" {
        include!(<QtCore/QObject>);
        /// The base class of every Qt object.
        type QObject = cxx_qt::QObject;
        include!(<QtCore/QCoreApplication>);
        /// The base of every application object.
        type QCoreApplication = crate::kde::ffi::QCoreApplication;
        include!("cxx-qt-lib/qguiapplication.h");
        /// Qt's GUI application object, as `cxx-qt-lib` binds it.
        type QGuiApplication = cxx_qt_lib::QGuiApplication;
    }

    // SAFETY: from QtCore/qcoreapplication.h of Qt 6.12: `static void
    // QCoreApplication::sendPostedEvents(QObject *receiver = nullptr, int event_type = 0)`,
    // where a null receiver and an event type of 0 mean every object and every type.
    unsafe extern "C++" {
        /// Delivers, on this thread, the events posted to `receiver` (every object when null)
        /// of `event_type` (every type when 0).
        ///
        /// # Safety
        ///
        /// `receiver` is null or points to a live object, and an application object exists.
        #[Self = "QCoreApplication"]
        #[cxx_name = "sendPostedEvents"]
        unsafe fn send_posted_events(receiver: *mut QObject, event_type: i32);
    }

    // SAFETY: the `static_cast` of CXX-Qt's own casts, a template instantiated for the two types
    // named here. `cxx-qt-lib` declares `QCoreApplication`, which lies between them, without its
    // base, so CXX-Qt's casts do not lead from one to the other.
    #[namespace = "rust::cxxqt1"]
    unsafe extern "C++" {
        include!("cxx-qt/casting.h");

        /// The application object as a `QObject`.
        ///
        /// # Safety
        ///
        /// `application` points to a live object.
        #[cxx_name = "upcastPtr"]
        unsafe fn object_of(application: *const QGuiApplication) -> *const QObject;
    }
}

/// The arguments the test application object is given: a name, and Qt's `offscreen` platform.
const ARGUMENTS: [&str; 3] = ["zganda-test", "-platform", "offscreen"];

/// An application object for tests, on Qt's `offscreen` platform, with the plugin paths the
/// window uses. One exists at a time, on the thread that runs the test.
pub struct TestApplication {
    /// Qt reaches the application object through its statics; the field keeps it alive, and
    /// runs its event loop.
    application: Application,
}

impl TestApplication {
    /// Starts the application object as the window does, before any QML loads.
    #[must_use]
    pub fn start() -> Self {
        let paths = StartupPaths::compiled_in();
        opener::record();
        Self {
            application: Application::start(
                ARGUMENTS.map(OsString::from),
                &paths.plugin_paths,
                &paths.locale_paths,
                crate::WIDGET_STYLE,
            ),
        }
    }

    /// Delivers every event posted so far, as the event loop would on its next turn; a test
    /// calls it after a change to see what Qt does with the change.
    pub fn process_posted(&self) {
        // SAFETY: a null receiver is allowed, and the application object exists while `self`
        // does.
        unsafe {
            ffi::QCoreApplication::send_posted_events(ptr::null_mut(), 0);
        }
    }

    /// The application as the Qt object it is.
    pub(crate) fn object(&self) -> *const ffi::QObject {
        let gui: &QGuiApplication = (*self.application.application).upcast();
        // SAFETY: the application object exists while `self` does, and `QGuiApplication` derives
        // from `QObject`.
        unsafe { ffi::object_of(ptr::from_ref(gui)) }
    }

    /// Runs the event loop until something calls `QCoreApplication::exit`, and returns the code
    /// given to it. A test uses it, rather than [`Self::process_posted`], to see what happens on
    /// each turn of the loop: delivering posted events alone does not turn it.
    pub fn exec(&mut self) -> i32 {
        let gui: Pin<&mut QGuiApplication> = self.application.application.pin_mut().upcast_pin();
        gui.exec()
    }
}

impl fmt::Debug for TestApplication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TestApplication").finish_non_exhaustive()
    }
}
