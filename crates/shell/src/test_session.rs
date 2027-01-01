// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `TestSession`, a running program on a store made for a test, which test
//! files create. Its code is in `testing::session`; this file holds declarations only.

pub use super::session::QmlSession;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        /// A running program on a store of its own, which the root object created next shows. It
        /// is stopped, and its store removed, when this object goes.
        #[qobject]
        #[qml_element]
        type TestSession = super::QmlSession;

        /// Starts on a store of one account with `mailboxes` mailboxes and `messages` messages, in
        /// place of what ran before. A negative number is taken as 0.
        #[qinvokable]
        fn start(self: Pin<&mut TestSession>, mailboxes: i32, messages: i32);

        /// Starts on a store with no account, in place of what ran before.
        #[qinvokable]
        #[cxx_name = "startEmpty"]
        fn start_empty(self: Pin<&mut TestSession>);

        /// Asks for one more window.
        #[qinvokable]
        #[cxx_name = "requestWindow"]
        fn request_window(self: &TestSession);

        /// Stops what runs and removes its store.
        #[qinvokable]
        fn stop(self: Pin<&mut TestSession>);
    }
}
