// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `RecordObject`, one message as QML binds to it. Its code is in
//! `model::record`; this file holds declarations only.

// CXX-Qt names the Rust side of an object only as `super::<type>`.
pub use super::record::Record;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: an alias of `cxx-qt-lib`'s own type, declared through its own header.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        /// One message, seen from QML: `present` is false, and `subject` empty, while there is
        /// none. Rust creates it and hands it to QML, so QML cannot create one.
        #[qobject]
        #[qml_element]
        #[qml_uncreatable]
        #[qproperty(bool, present, READ, NOTIFY = changed)]
        #[qproperty(QString, subject, READ, NOTIFY = changed)]
        type RecordObject = super::Record;

        /// Emitted once all the properties an arrival brings are written, when any of them
        /// differs from before.
        #[qsignal]
        fn changed(self: Pin<&mut RecordObject>);
    }

    // Drains are queued to the record's own thread from the source's thread.
    impl cxx_qt::Threading for RecordObject {}

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `RecordObject(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates an absent record with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "record_new"]
        fn make_unique() -> UniquePtr<RecordObject>;
    }

    impl UniquePtr<RecordObject> {}
}
