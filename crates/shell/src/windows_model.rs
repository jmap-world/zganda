// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of `WindowsModel`, the program's windows as a `QAbstractListModel`.
//!
//! Its code is in `objects::windows`; this file holds declarations only: of the object, and of the
//! members of its Qt base classes it reaches.

pub use super::windows::Windows;

// The trait the transitive cast below implements, which its macro names unqualified.
use cxx_qt::casting::Upcast;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: aliases of `cxx-qt-lib`'s own types, declared through its own headers, and of the
    // Qt model class the message list's bridge declares, so that every model upcasts to the same
    // Rust type.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qhash.h");
        /// Qt's hash from role number to role name, as `cxx-qt-lib` binds it.
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qmodelindex.h");
        /// Qt's model index, as `cxx-qt-lib` binds it.
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvariant.h");
        /// Qt's variant, as `cxx-qt-lib` binds it.
        type QVariant = cxx_qt_lib::QVariant;
        include!(<QtCore/QAbstractListModel>);
        /// Qt's base class for a model of one column and no children.
        type QAbstractListModel = crate::model::message_list_model::qobject::QAbstractListModel;
    }

    extern "RustQt" {
        /// The program's windows, one row each, seen from QML. Rust creates it and hands it to a
        /// view, so QML cannot create one.
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qml_uncreatable]
        type WindowsModel = super::Windows;

        /// How many windows there are; `parent` is always invalid, as the rows form a list.
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &WindowsModel, parent: &QModelIndex) -> i32;

        /// The value of `role` at the row of `index`, or an invalid variant when there is none.
        #[cxx_override]
        fn data(self: &WindowsModel, index: &QModelIndex, role: i32) -> QVariant;

        /// The name under which a QML delegate reads the role as a `required property`.
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &WindowsModel) -> QHash_i32_QByteArray;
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
            self: Pin<&mut WindowsModel>,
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
        unsafe fn end_insert_rows(self: Pin<&mut WindowsModel>);

        /// Announces that rows `first` to `last` of `parent` are about to be removed.
        ///
        /// # Safety
        ///
        /// The matching end call, [`Self::end_remove_rows`], follows once the rows are gone.
        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut WindowsModel>,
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
        unsafe fn end_remove_rows(self: Pin<&mut WindowsModel>);
    }

    // SAFETY: from QtCore/qabstractitemmodel.h of Qt 6.12: `QModelIndex index(int row, int column
    // = 0, const QModelIndex &parent = QModelIndex()) const` is a public member of
    // `QAbstractListModel`, which returns an invalid index for a row or column outside the list.
    unsafe extern "RustQt" {
        /// The index of `row` and `column` under `parent`; invalid when there is no such row.
        #[inherit]
        fn index(self: &WindowsModel, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;
    }

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `WindowsModel(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates a model of no window with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "windows_new"]
        fn make_unique() -> UniquePtr<WindowsModel>;
    }

    impl UniquePtr<WindowsModel> {}
}

// The model reaches `QAbstractItemModel` through `QAbstractListModel`; CXX-Qt casts one step only.
cxx_qt::impl_transitive_cast!(
    qobject::WindowsModel,
    crate::model::message_list_model::qobject::QAbstractListModel,
    crate::model::message_list_model::qobject::QAbstractItemModel
);
