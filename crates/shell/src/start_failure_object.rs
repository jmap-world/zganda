// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `ZgandaStartFailure`, why the program could not start. Its code is in
//! `objects::start_failure`; this file holds declarations only.

pub use super::start_failure::Failed;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: an alias of `cxx-qt-lib`'s own type, through its own header.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        /// A program that could not start, seen from QML: there is no root object beside it.
        /// Creating it takes the failure it shows, which must have been left for it before.
        #[qobject]
        #[qml_element]
        #[qproperty(i32, code, READ = code, CONSTANT)]
        #[qproperty(QString, code_name, cxx_name = "codeName", READ = code_name, CONSTANT)]
        #[qproperty(QString, log_folder, cxx_name = "logFolder", READ = log_folder, CONSTANT)]
        #[qproperty(bool, log_folder_refused, cxx_name = "logFolderRefused", READ, NOTIFY)]
        type ZgandaStartFailure = super::Failed;

        /// Why the program could not start: one of `ZgandaRoot`'s codes. It is a number, as Qt's type
        /// description would take the enum of another class for a type it does not know.
        fn code(self: &ZgandaStartFailure) -> i32;

        /// The code's name, which is shown and logged.
        #[cxx_name = "codeName"]
        fn code_name(self: &ZgandaStartFailure) -> QString;

        /// The folder of the log files, empty when there is none.
        #[cxx_name = "logFolder"]
        fn log_folder(self: &ZgandaStartFailure) -> QString;

        /// Opens the folder of the log files, if there is one, and says whether it was refused.
        #[qinvokable]
        #[cxx_name = "openLogFolder"]
        fn open_log_folder(self: Pin<&mut ZgandaStartFailure>);

        /// Forgets that the folder was not opened, once the user has seen it.
        #[qinvokable]
        #[cxx_name = "dismissLogFolderRefusal"]
        fn dismiss_log_folder_refusal(self: Pin<&mut ZgandaStartFailure>);
    }

    // The object takes its failure when it is created.
    impl cxx_qt::Initialize for ZgandaStartFailure {}

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `ZgandaStartFailure(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates the object with no parent, owned by Rust, as QML creates it.
        #[must_use]
        #[rust_name = "start_failure_new"]
        fn make_unique() -> UniquePtr<ZgandaStartFailure>;
    }

    impl UniquePtr<ZgandaStartFailure> {}
}
