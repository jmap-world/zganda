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
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qvariant.h");
        /// Qt's variant, as `cxx-qt-lib` binds it.
        type QVariant = cxx_qt_lib::QVariant;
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
        Closing,
    }

    /// Where the reading pane is.
    #[qenum(ZgandaWindow)]
    enum ReadingPane {
        /// Beside the message list.
        Beside,
        /// Below the message list.
        Below,
        /// Nowhere.
        Hidden,
    }

    /// Whether the details panel shows.
    #[qenum(ZgandaWindow)]
    enum Details {
        /// It shows while the window has room for it as a column.
        Automatic,
        /// The user opened it.
        Open,
        /// The user closed it.
        Closed,
    }

    /// A divider, named after the pane whose size it sets.
    #[qenum(ZgandaWindow)]
    enum Divider {
        /// Sets the width of the tree of mailboxes.
        TreeDivider,
        /// Sets the width of the message list, when the reading pane is beside it.
        ListDivider,
        /// Sets the height of the message list, when the reading pane is below it.
        ListBelowDivider,
    }

    /// Something that failed and belongs to no pane.
    #[qenum(ZgandaWindow)]
    enum Notice {
        /// The folder of the log files could not be opened.
        LogFolderNotOpened,
    }

    extern "RustQt" {
        /// One window, seen from QML: its two lists, why either failed, and what the user chose
        /// about its frame. Rust creates it and hands it to QML, so QML cannot create one.
        ///
        /// A width or a height is in tenths of a unit that the window measures from the height of
        /// its font.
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
        #[qproperty(QString, mailboxes_code, cxx_name = "mailboxesCode", READ, NOTIFY)]
        #[qproperty(QString, messages_code, cxx_name = "messagesCode", READ, NOTIFY)]
        #[qproperty(
            bool,
            can_reconnect,
            cxx_name = "canReconnect",
            READ = can_reconnect,
            NOTIFY
        )]
        #[qproperty(bool, mailboxes_mendable, cxx_name = "mailboxesMendable", READ, NOTIFY)]
        #[qproperty(bool, messages_mendable, cxx_name = "messagesMendable", READ, NOTIFY)]
        #[qproperty(ReadingPane, reading_pane, cxx_name = "readingPane", READ, NOTIFY)]
        #[qproperty(bool, tree_shown, cxx_name = "treeShown", READ, NOTIFY)]
        #[qproperty(Details, details, READ, NOTIFY)]
        #[qproperty(i32, tree_width, cxx_name = "treeWidth", READ, NOTIFY)]
        #[qproperty(i32, list_width, cxx_name = "listWidth", READ, NOTIFY)]
        #[qproperty(i32, list_height, cxx_name = "listHeight", READ, NOTIFY)]
        #[qproperty(QVariant, notices, READ = notices, NOTIFY)]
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

        /// The notices, the oldest first: a list of the numbers of `Notice`. It is a variant, as
        /// Qt's type description does not know `cxx-qt-lib`'s name for a list of numbers.
        #[cxx_name = "getNotices"]
        fn notices(self: &ZgandaWindow) -> QVariant;

        /// Puts the reading pane beside the list or below it, or hides it. A value that is no
        /// place is ignored, as are those of the methods below.
        #[qinvokable]
        #[cxx_name = "placeReadingPane"]
        fn place_reading_pane(self: &ZgandaWindow, place: ReadingPane);

        /// Shows or hides the tree of mailboxes.
        #[qinvokable]
        #[cxx_name = "showTree"]
        fn show_tree(self: &ZgandaWindow, shown: bool);

        /// Opens or closes the details panel, or leaves it to the window.
        #[qinvokable]
        #[cxx_name = "setDetails"]
        fn set_details(self: &ZgandaWindow, details: Details);

        /// Gives the pane of `divider` the width or height `size`, which is held within the
        /// divider's bounds.
        #[qinvokable]
        #[cxx_name = "moveDivider"]
        fn move_divider(self: &ZgandaWindow, divider: Divider, size: i32);

        /// Whether asking again can mend the fault of either pane: the getter of `canReconnect`.
        #[cxx_name = "getCanReconnect"]
        fn can_reconnect(self: &ZgandaWindow) -> bool;

        /// Asks for the failed lists of the window again.
        #[qinvokable]
        fn reconnect(self: &ZgandaWindow);

        /// Opens the folder of the log files. A refusal becomes a notice of this window.
        #[qinvokable]
        #[cxx_name = "openLogFolder"]
        fn open_log_folder(self: &ZgandaWindow);

        /// Takes a notice away.
        #[qinvokable]
        #[cxx_name = "dismissNotice"]
        fn dismiss_notice(self: &ZgandaWindow, notice: Notice);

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
