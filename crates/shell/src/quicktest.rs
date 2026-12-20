// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Qt Quick Test's entry point, declared from its header, and the object it calls back.
//!
//! Qt Quick Test hands the set-up object each engine it creates, so that the tests' engine is
//! set up as the window's is: KDE's translation context, the import paths and the refusing
//! network factory.

use core::pin::Pin;
use std::path::PathBuf;

use cxx_qt::CxxQtType as _;

/// The declarations and the set-up object; public because cxx and CXX-Qt make their items `pub`
/// (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod ffi {
    // SAFETY: an alias of `cxx-qt-lib`'s own type, declared through its own header. `QObject`
    // needs no alias: CXX-Qt declares it in every bridge as `cxx_qt::QObject`.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qqmlengine.h");
        /// Qt's QML engine, as `cxx-qt-lib` binds it.
        type QQmlEngine = cxx_qt_lib::QQmlEngine;
    }

    // SAFETY: from QtQuickTest/quicktest.h of Qt 6.12: `int quick_test_main_with_setup(int argc,
    // char **argv, const char *name, const char *sourceDir, QObject *setup)`. It reads `argv`
    // and the two strings during the call only, and calls `setup` back by name during the call.
    unsafe extern "C++" {
        include!(<QtQuickTest/quicktest.h>);

        /// Runs the Qt Quick tests the arguments select (`-input`), or those under
        /// `source_dir`; returns how many failed.
        ///
        /// # Safety
        ///
        /// `vector` points to `count` NUL-terminated strings and then a null pointer; `name` and
        /// `source_dir` are NUL-terminated; `setup` is null or a live object. All stay valid for
        /// the call.
        #[cxx_name = "quick_test_main_with_setup"]
        unsafe fn quick_test_main(
            count: i32,
            vector: *mut *mut c_char,
            name: *const c_char,
            source_dir: *const c_char,
            setup: *mut QObject,
        ) -> i32;
    }

    extern "RustQt" {
        /// The object Qt Quick Test calls back; its invokables are found by their C++ names.
        #[qobject]
        type ZgandaTestSetup = super::TestSetup;

        /// Called by Qt Quick Test with its engine before any test file loads.
        #[qinvokable]
        #[cxx_name = "qmlEngineAvailable"]
        unsafe fn qml_engine_available(self: Pin<&mut ZgandaTestSetup>, engine: *mut QQmlEngine);
    }

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `ZgandaTestSetup(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates the set-up object with no parent.
        #[must_use]
        #[rust_name = "test_setup_new"]
        fn make_unique() -> UniquePtr<ZgandaTestSetup>;
    }

    impl UniquePtr<ZgandaTestSetup> {}
}

/// The Rust side of `ZgandaTestSetup`: the import paths the engine is given.
#[derive(Debug, Default)]
pub struct TestSetup {
    pub(crate) qml_import_paths: Vec<PathBuf>,
}

impl ffi::ZgandaTestSetup {
    /// Sets up Qt Quick Test's engine as the window's is.
    ///
    /// # Safety
    ///
    /// `engine` is null or points to a live engine, as Qt Quick Test passes it.
    unsafe fn qml_engine_available(self: Pin<&mut Self>, engine: *mut ffi::QQmlEngine) {
        // SAFETY: the caller's promise; a Qt object does not move, so pinning it is sound.
        let Some(live) = (unsafe { engine.as_mut() }) else {
            return;
        };
        // SAFETY: as above.
        let pinned = unsafe { Pin::new_unchecked(live) };
        crate::set_up_engine(pinned, &self.rust().qml_import_paths);
    }
}
