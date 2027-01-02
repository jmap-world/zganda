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
    // SAFETY: an alias of `cxx-qt-lib`'s own type, through its own header, and one of the model
    // another bridge of this crate declares, through the header CXX-Qt generates for that bridge,
    // which defines the class in the global namespace.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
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

    /// Why the program could not start.
    #[qenum(ZgandaRoot)]
    enum StartFailure {
        /// It did not fail.
        NoFailure,
        /// The data could not be read.
        Data,
        /// Another instance has the data open.
        AlreadyRunning,
        /// The data was written by a newer version of the program.
        TooNew,
        /// The data found is not data this program can use.
        NotUsable,
        /// The system names no directory for the user's data.
        NoDataDirectory,
        /// The system started no further thread.
        Thread,
    }

    extern "RustQt" {
        /// The program, seen from QML: where start-up is, its windows, the size of the text in
        /// percent of the system's, and whether a key pressed alone is a shortcut. Creating it
        /// takes the running program it shows, which must have been started before.
        #[qobject]
        #[qml_element]
        #[qproperty(Phase, phase, READ, NOTIFY)]
        #[qproperty(StartFailure, failure_code, cxx_name = "failureCode", READ, NOTIFY)]
        #[qproperty(QString, failure_name, cxx_name = "failureName", READ, NOTIFY)]
        #[qproperty(QString, log_folder, cxx_name = "logFolder", READ = log_folder, CONSTANT)]
        #[qproperty(i32, text_size, cxx_name = "textSize", READ, NOTIFY)]
        #[qproperty(bool, single_keys, cxx_name = "singleKeys", READ, NOTIFY)]
        #[qproperty(*mut WindowsModel, windows, READ = windows_model, CONSTANT)]
        #[qproperty(bool, log_folder_refused, cxx_name = "logFolderRefused", READ, NOTIFY)]
        type ZgandaRoot = super::Root;

        /// The model of windows, which this object owns, so the pointer never changes.
        #[cxx_name = "windowsModel"]
        fn windows_model(self: &ZgandaRoot) -> *mut WindowsModel;

        /// The folder of the log files, empty when there is none.
        #[cxx_name = "logFolder"]
        fn log_folder(self: &ZgandaRoot) -> QString;

        /// Opens the folder of the log files, if there is one.
        #[qinvokable]
        #[cxx_name = "openLogFolder"]
        fn open_log_folder(self: &ZgandaRoot);

        /// Forgets that the folder asked for by no window was not opened, once the user has seen
        /// it.
        #[qinvokable]
        #[cxx_name = "dismissLogFolderRefusal"]
        fn dismiss_log_folder_refusal(self: Pin<&mut ZgandaRoot>);

        /// Makes the text one step larger.
        #[qinvokable]
        #[cxx_name = "zoomIn"]
        fn zoom_in(self: &ZgandaRoot);

        /// Makes the text one step smaller.
        #[qinvokable]
        #[cxx_name = "zoomOut"]
        fn zoom_out(self: &ZgandaRoot);

        /// Gives the text the system's size again.
        #[qinvokable]
        #[cxx_name = "resetZoom"]
        fn reset_zoom(self: &ZgandaRoot);

        /// Turns the keys pressed alone on or off.
        #[qinvokable]
        #[cxx_name = "setSingleKeys"]
        fn set_single_keys(self: &ZgandaRoot, on: bool);

        /// Asks for one more window.
        #[qinvokable]
        #[cxx_name = "requestWindow"]
        fn request_window(self: &ZgandaRoot);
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
