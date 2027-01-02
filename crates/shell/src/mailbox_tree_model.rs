// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `MailboxTreeModel`, the mailbox tree as a `QAbstractListModel`.
//!
//! The tree's code is in `model::mailbox_tree`; this file holds declarations only: of the object,
//! and of the members of its Qt base classes it reaches.

// CXX-Qt names the Rust side of an object only as `super::<type>`.
pub use super::mailbox_tree::MailboxTree;

// The trait the transitive cast below implements, which its macro names unqualified.
use cxx_qt::casting::Upcast;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: aliases of `cxx-qt-lib`'s own types, declared through its own headers, and of the
    // Qt model classes the message list's bridge declares, so that both models upcast to the
    // same Rust type.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qhash.h");
        /// Qt's hash from role number to role name, as `cxx-qt-lib` binds it.
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qlist.h");
        /// Qt's list of role numbers, as `cxx-qt-lib` binds it.
        type QList_i32 = cxx_qt_lib::QList<i32>;
        include!("cxx-qt-lib/qmodelindex.h");
        /// Qt's model index, as `cxx-qt-lib` binds it.
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qvariant.h");
        /// Qt's variant, as `cxx-qt-lib` binds it.
        type QVariant = cxx_qt_lib::QVariant;
        include!(<QtCore/QAbstractListModel>);
        /// Qt's base class for a model of one column and no children.
        type QAbstractListModel = crate::model::message_list_model::qobject::QAbstractListModel;
    }

    extern "RustQt" {
        /// The mailbox tree, seen from QML. Rust creates it and hands it to a view, so QML
        /// cannot create one.
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qml_uncreatable]
        #[qproperty(QString, selected_name, cxx_name = "selectedName", READ, NOTIFY)]
        #[qproperty(bool, loading, READ, NOTIFY)]
        type MailboxTreeModel = super::MailboxTree;
    }

    // Drains are queued to the tree's own thread from the source's thread.
    impl cxx_qt::Threading for MailboxTreeModel {}

    extern "RustQt" {
        /// How many rows are shown; `parent` is always invalid, as the rows form a list.
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &MailboxTreeModel, parent: &QModelIndex) -> i32;

        /// The value of `role` at the row of `index`, or an invalid variant when there is none.
        #[cxx_override]
        fn data(self: &MailboxTreeModel, index: &QModelIndex, role: i32) -> QVariant;

        /// The names under which QML delegates read each role as a `required property`.
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &MailboxTreeModel) -> QHash_i32_QByteArray;

        /// Shows the mailboxes under the row `row`. A row that is not shown is ignored: QML may
        /// ask for a row that has just left.
        #[qinvokable]
        fn expand(self: Pin<&mut MailboxTreeModel>, row: i32);

        /// Hides the mailboxes under the row `row`. A row that is not shown is ignored, as for
        /// `expand`.
        #[qinvokable]
        fn collapse(self: Pin<&mut MailboxTreeModel>, row: i32);
    }

    // Qt's protected members, as the message list declares them: each `begin` call opens a
    // change that only its matching `end` call closes, so they are `unsafe`.
    extern "RustQt" {
        /// Announces that rows `first` to `last` of `parent` are about to be inserted.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_insert_rows`], follows once the rows are in place.
        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(
            self: Pin<&mut MailboxTreeModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        /// Ends the insertion [`Self::begin_insert_rows`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_insert_rows` call.
        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut MailboxTreeModel>);

        /// Announces that rows `first` to `last` of `parent` are about to be removed.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_remove_rows`], follows once the rows are gone.
        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut MailboxTreeModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        /// Ends the removal [`Self::begin_remove_rows`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_remove_rows` call.
        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut MailboxTreeModel>);

        /// Announces that rows `first` to `last` of `source_parent` are about to move before
        /// row `destination_child` of `destination_parent`. Returns `false`, and announces
        /// nothing, when Qt refuses the move as a no-op or as a move into the moved rows.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_move_rows`], follows once the rows have moved,
        /// and only when this returned `true`.
        #[inherit]
        #[cxx_name = "beginMoveRows"]
        unsafe fn begin_move_rows(
            self: Pin<&mut MailboxTreeModel>,
            source_parent: &QModelIndex,
            first: i32,
            last: i32,
            destination_parent: &QModelIndex,
            destination_child: i32,
        ) -> bool;

        /// Ends the move [`Self::begin_move_rows`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_move_rows` call, and only when that returned
        /// `true`.
        #[inherit]
        #[cxx_name = "endMoveRows"]
        unsafe fn end_move_rows(self: Pin<&mut MailboxTreeModel>);

        /// Announces that every row is about to be replaced.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_reset_model`], follows once the rows are replaced.
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut MailboxTreeModel>);

        /// Ends the reset [`Self::begin_reset_model`] began.
        ///
        /// # Safety
        ///
        /// Call it only after the matching `begin_reset_model` call.
        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut MailboxTreeModel>);
    }

    // SAFETY: from QtCore/qabstractitemmodel.h of Qt 6.12: `QModelIndex index(int row, int column
    // = 0, const QModelIndex &parent = QModelIndex()) const` is a public member of
    // `QAbstractListModel`, which returns an invalid index for a row or column outside the list.
    unsafe extern "RustQt" {
        /// The index of `row` and `column` under `parent`; invalid when there is no such row.
        #[inherit]
        fn index(
            self: &MailboxTreeModel,
            row: i32,
            column: i32,
            parent: &QModelIndex,
        ) -> QModelIndex;
    }

    // SAFETY: from QtCore/qabstractitemmodel.h of Qt 6.12: `void dataChanged(const QModelIndex
    // &topLeft, const QModelIndex &bottomRight, const QList<int> &roles = QList<int>())` is a
    // signal of `QAbstractItemModel`, declared here with the same arguments.
    unsafe extern "RustQt" {
        /// `QAbstractItemModel`'s signal that tells the views that `roles` of the rows from
        /// `top_left` to `bottom_right` changed.
        #[inherit]
        #[qsignal]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut MailboxTreeModel>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QList_i32,
        );
    }

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `MailboxTreeModel(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates an empty tree with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "mailbox_tree_new"]
        fn make_unique() -> UniquePtr<MailboxTreeModel>;
    }

    impl UniquePtr<MailboxTreeModel> {}
}

// The tree reaches `QAbstractItemModel` through `QAbstractListModel`; CXX-Qt casts one step only.
cxx_qt::impl_transitive_cast!(
    qobject::MailboxTreeModel,
    crate::model::message_list_model::qobject::QAbstractListModel,
    crate::model::message_list_model::qobject::QAbstractItemModel
);
