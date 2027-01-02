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
    // SAFETY: an alias of `cxx-qt-lib`'s own type, through its own header.
    unsafe extern "C++" {
        include!("zganda-shell/src/window_object.cxxqt.h");
        /// A window of the program, which a test hands back.
        type ZgandaWindow = crate::objects::window_object::qobject::ZgandaWindow;

        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qstringlist.h");
        /// Qt's list of strings, as `cxx-qt-lib` binds it.
        type QStringList = cxx_qt_lib::QStringList;
    }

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

        /// [`start`](Self::start), with every message in the first mailbox.
        #[qinvokable]
        #[cxx_name = "startInbox"]
        fn start_inbox(self: Pin<&mut TestSession>, mailboxes: i32, messages: i32);

        /// Starts on the store of 300 mailboxes and a million messages in the first, and 100 in the
        /// second, which is kept under `target/` and filled by the first run that needs it, in
        /// place of what ran before.
        #[qinvokable]
        #[cxx_name = "startMillion"]
        fn start_million(self: Pin<&mut TestSession>);

        /// Commits `per_second` changes a second to the store of a million messages until
        /// [`pause`](Self::pause): a message added and removed, and a keyword set and cleared.
        #[qinvokable]
        fn play(self: Pin<&mut TestSession>, per_second: i32);

        /// Stops the changes of [`play`](Self::play), once the store holds what it held before
        /// them.
        #[qinvokable]
        fn pause(self: Pin<&mut TestSession>);

        /// [`start`](Self::start), with a folder of log files.
        #[qinvokable]
        #[cxx_name = "startWithLogFolder"]
        fn start_with_log_folder(self: Pin<&mut TestSession>, mailboxes: i32, messages: i32);

        /// The name of the code of each failure of a pane.
        #[qinvokable]
        #[cxx_name = "viewCodeNames"]
        fn view_code_names(self: &TestSession) -> QStringList;

        /// The name of the code of each notice, at the number QML has for it.
        #[qinvokable]
        #[cxx_name = "noticeCodeNames"]
        fn notice_code_names(self: &TestSession) -> QStringList;

        /// Refuses each folder the program is asked to open from now on, or takes it again.
        #[qinvokable]
        #[cxx_name = "refuseFolders"]
        fn refuse_folders(self: &TestSession, refused: bool);

        /// Fails the view of the tree of `window`, or else that of its list, for the reason
        /// `failure`, one of `ZgandaWindow`'s.
        ///
        /// # Safety
        ///
        /// `window` points to a window of the program, on the GUI thread.
        #[qinvokable]
        #[cxx_name = "failView"]
        unsafe fn fail_view(
            self: &TestSession,
            window: *mut ZgandaWindow,
            tree: bool,
            failure: i32,
        );

        /// Starts on a store with no account, in place of what ran before.
        #[qinvokable]
        #[cxx_name = "startEmpty"]
        fn start_empty(self: Pin<&mut TestSession>);

        /// Starts on a store whose mailboxes cannot be read, so that a request of start-up fails,
        /// in place of what ran before. The program has a folder of log files.
        #[qinvokable]
        #[cxx_name = "startWithAFailedRequest"]
        fn start_with_a_failed_request(self: Pin<&mut TestSession>);

        /// Leaves the failure `code`, one of `ZgandaRoot`'s, for the `ZgandaStartFailure` created
        /// next, as a program that could not start does, in place of what ran before. There is a
        /// folder of log files unless the failure is that there is no data directory.
        #[qinvokable]
        #[cxx_name = "startFailed"]
        fn start_failed(self: Pin<&mut TestSession>, code: i32);

        /// The folders the program was asked to open since the last call, in order. None is
        /// opened.
        #[qinvokable]
        #[cxx_name = "takeOpenedFolders"]
        fn take_opened_folders(self: &TestSession) -> QStringList;

        /// Asks for one more window.
        #[qinvokable]
        #[cxx_name = "requestWindow"]
        fn request_window(self: &TestSession);

        /// Starts on a store with one mailbox more than a mailbox tree may hold, and a few
        /// messages, in place of what ran before.
        #[qinvokable]
        #[cxx_name = "startWithTooManyMailboxes"]
        fn start_with_too_many_mailboxes(self: Pin<&mut TestSession>);

        /// Commits the message numbered `message`, from one, as read.
        #[qinvokable]
        #[cxx_name = "markSeen"]
        fn mark_seen(self: &TestSession, message: i32);

        /// Commits one mailbox more than the store started with. It may be called once after a
        /// start.
        #[qinvokable]
        #[cxx_name = "addMailbox"]
        fn add_mailbox(self: Pin<&mut TestSession>);

        /// Commits the mailbox numbered `mailbox`, from one, under the name `name`.
        #[qinvokable]
        #[cxx_name = "renameMailbox"]
        fn rename_mailbox(self: &TestSession, mailbox: i32, name: &QString);

        /// Commits `count` more messages.
        #[qinvokable]
        #[cxx_name = "addMessages"]
        fn add_messages(self: Pin<&mut TestSession>, count: i32);

        /// Removes the `count` messages numbered last.
        #[qinvokable]
        #[cxx_name = "removeMessages"]
        fn remove_messages(self: Pin<&mut TestSession>, count: i32);

        /// Removes the mailbox at the row `row` of a tree with every row expanded, which has no
        /// mailbox under it, and its messages.
        #[qinvokable]
        #[cxx_name = "removeMailbox"]
        fn remove_mailbox(self: Pin<&mut TestSession>, row: i32);

        /// Has the store's views answer nothing until [`release_views`](Self::release_views).
        #[qinvokable]
        #[cxx_name = "holdViews"]
        fn hold_views(self: Pin<&mut TestSession>);

        /// Lets the store's views go on.
        #[qinvokable]
        #[cxx_name = "releaseViews"]
        fn release_views(self: Pin<&mut TestSession>);

        /// Asks for rows until the store's views, held, refuse.
        #[qinvokable]
        #[cxx_name = "fillViewsQueue"]
        fn fill_views_queue(self: &TestSession);

        /// Stops what runs and removes its store.
        #[qinvokable]
        fn stop(self: Pin<&mut TestSession>);
    }
}
