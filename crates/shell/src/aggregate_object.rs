// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `AggregateObject`, one count as QML binds to it. Its code is in
//! `model::aggregate`; this file holds declarations only.

// CXX-Qt names the Rust side of an object only as `super::<type>`.
pub use super::aggregate::Aggregate;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        /// One count, seen from QML; 0 until the source sends one. Rust creates it and hands it
        /// to QML, so QML cannot create one.
        #[qobject]
        #[qml_element]
        #[qml_uncreatable]
        #[qproperty(i64, count, READ, NOTIFY = changed)]
        type AggregateObject = super::Aggregate;

        /// Emitted once a drain has applied its changes, when the count differs from before.
        #[qsignal]
        fn changed(self: Pin<&mut AggregateObject>);
    }

    // Drains are queued to the aggregate's own thread from the source's thread.
    impl cxx_qt::Threading for AggregateObject {}

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `AggregateObject(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates a count of 0 with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "aggregate_new"]
        fn make_unique() -> UniquePtr<AggregateObject>;
    }

    impl UniquePtr<AggregateObject> {}
}
