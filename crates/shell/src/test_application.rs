// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! [`TestApplication`], the application object a test program runs models under, started as the
//! window starts its own but on Qt's `offscreen` platform, so that no display is needed.

use core::fmt;
use std::ffi::OsString;
use std::ptr;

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
}

/// The arguments the test application object is given: a name, and Qt's `offscreen` platform.
const ARGUMENTS: [&str; 3] = ["zganda-test", "-platform", "offscreen"];

/// An application object for tests, on Qt's `offscreen` platform, with the plugin paths the
/// window uses. One exists at a time, on the thread that runs the test.
pub struct TestApplication {
    /// Kept for its life alone: Qt reaches the application object through its statics.
    _application: Application,
}

impl TestApplication {
    /// Starts the application object as the window does, before any QML loads.
    #[must_use]
    pub fn start() -> Self {
        let paths = StartupPaths::compiled_in();
        Self {
            _application: Application::start(ARGUMENTS.map(OsString::from), &paths.plugin_paths),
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
}

impl fmt::Debug for TestApplication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TestApplication").finish_non_exhaustive()
    }
}
