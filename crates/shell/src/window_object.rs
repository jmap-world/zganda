// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `ZgandaWindow`, what one window shows. Its code is in `objects::window`;
//! this file holds declarations only.

pub use super::window::Window;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: aliases of the models this crate's other bridges declare, each through the header
    // CXX-Qt generates for its bridge, which defines the class in the global namespace.
    unsafe extern "C++" {
        include!("zganda-shell/src/mailbox_tree_model.cxxqt.h");
        /// The mailbox tree.
        type MailboxTreeModel = crate::model::mailbox_tree_model::qobject::MailboxTreeModel;
        include!("zganda-shell/src/message_list_model.cxxqt.h");
        /// The message list.
        type MessageListModel = crate::model::message_list_model::qobject::MessageListModel;
    }

    /// Why a list shows nothing new.
    #[qenum(ZgandaWindow)]
    enum Failure {
        /// It has not failed.
        NoFailure,
        /// It holds more rows than a list of its kind may.
        TooManyRows,
        /// The open lists together hold more rows than is allowed.
        TooManyHeld,
        /// As many lists are open as may be.
        TooManyViews,
        /// The store could not read it.
        Store,
        /// The store is closed.
        Closed,
    }

    extern "RustQt" {
        /// One window, seen from QML: its two lists, and why either failed. Rust creates it and
        /// hands it to QML, so QML cannot create one.
        #[qobject]
        #[qml_element]
        #[qml_uncreatable]
        #[qproperty(*mut MailboxTreeModel, mailboxes, READ = mailboxes_model, CONSTANT)]
        #[qproperty(*mut MessageListModel, messages, READ = messages_model, CONSTANT)]
        #[qproperty(
            Failure,
            mailboxes_failure,
            cxx_name = "mailboxesFailure",
            READ,
            NOTIFY
        )]
        #[qproperty(Failure, messages_failure, cxx_name = "messagesFailure", READ, NOTIFY)]
        type ZgandaWindow = super::Window;

        /// The mailbox tree, which this object owns, so the pointer never changes.
        #[cxx_name = "mailboxesModel"]
        fn mailboxes_model(self: &ZgandaWindow) -> *mut MailboxTreeModel;

        /// The message list, which this object owns, so the pointer never changes.
        #[cxx_name = "messagesModel"]
        fn messages_model(self: &ZgandaWindow) -> *mut MessageListModel;

        /// Asks for the messages of the mailbox at the row `row` of the tree. A row the tree does
        /// not show is ignored: QML may name a row that has just left.
        #[qinvokable]
        #[cxx_name = "selectMailbox"]
        fn select_mailbox(self: &ZgandaWindow, row: i32);

        /// Says that the user closed the window. Its row leaves the model of windows later.
        #[qinvokable]
        fn close(self: &ZgandaWindow);
    }

    // SAFETY: from QtCore/qobject.h of Qt 6.12: `void QObject::deleteLater()`, a public slot.
    unsafe extern "RustQt" {
        /// Has Qt delete the object on a later turn of the event loop, after what was posted
        /// before. Qt owns the object from here on.
        #[inherit]
        #[cxx_name = "deleteLater"]
        fn delete_later(self: Pin<&mut ZgandaWindow>);
    }

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `ZgandaWindow(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates a window that shows nothing and has no parent, owned by Rust.
        #[must_use]
        #[rust_name = "window_new"]
        fn make_unique() -> UniquePtr<ZgandaWindow>;
    }

    impl UniquePtr<ZgandaWindow> {}
}
