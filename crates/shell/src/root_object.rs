// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `ZgandaRoot`, the one object QML reads everything from. Its code is in
//! `objects::root`; this file holds declarations only.

pub use super::root::Root;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: an alias of the model another bridge of this crate declares, through the header
    // CXX-Qt generates for that bridge, which defines the class in the global namespace.
    unsafe extern "C++" {
        include!("zganda-shell/src/windows_model.cxxqt.h");
        /// The model of windows.
        type WindowsModel = crate::objects::windows_model::qobject::WindowsModel;
    }

    /// Where start-up is.
    #[qenum(ZgandaRoot)]
    enum Phase {
        /// Start-up is not finished.
        Starting,
        /// There is an account to show, and the windows are open.
        Ready,
        /// The store holds no account.
        NoAccount,
        /// Start-up could not finish.
        Failed,
    }

    extern "RustQt" {
        /// The program, seen from QML: where start-up is, and its windows. Creating it takes the
        /// running program it shows, which must have been started before.
        #[qobject]
        #[qml_element]
        #[qproperty(Phase, phase, READ, NOTIFY)]
        #[qproperty(*mut WindowsModel, windows, READ = windows_model, CONSTANT)]
        type ZgandaRoot = super::Root;

        /// The model of windows, which this object owns, so the pointer never changes.
        #[cxx_name = "windowsModel"]
        fn windows_model(self: &ZgandaRoot) -> *mut WindowsModel;
    }

    // Drains are queued to the object's own thread from the core's thread.
    impl cxx_qt::Threading for ZgandaRoot {}
    // The object is joined to the running program when it is created.
    impl cxx_qt::Initialize for ZgandaRoot {}

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `ZgandaRoot(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates the object with no parent, owned by Rust, as QML creates it.
        #[must_use]
        #[rust_name = "root_new"]
        fn make_unique() -> UniquePtr<ZgandaRoot>;
    }

    impl UniquePtr<ZgandaRoot> {}
}
