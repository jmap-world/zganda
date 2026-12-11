// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! `MessageListModel`, the list of messages a `ListView` shows, as a `QAbstractListModel`.
//!
//! Qt calls the three overrides to read the list; the inherited `begin` and `end` functions and
//! `dataChanged` are how the list tells Qt and the views what changed.

// The trait the transitive cast below implements, which its macro names unqualified.
use cxx_qt::casting::Upcast;
use cxx_qt_lib::{
    ItemDataRole, QByteArray, QHash, QHashPair_i32_QByteArray, QModelIndex, QVariant,
};

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: aliases of `cxx-qt-lib`'s own types, declared through its own headers.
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
        include!("cxx-qt-lib/qvariant.h");
        /// Qt's variant, as `cxx-qt-lib` binds it.
        type QVariant = cxx_qt_lib::QVariant;
    }

    // SAFETY: `QAbstractItemModel` derives from `QObject` alone, and `QAbstractListModel` from
    // `QAbstractItemModel` alone (QtCore/qabstractitemmodel.h), which is what `#[qobject]` and
    // `#[base]` tell CXX-Qt for its casts.
    unsafe extern "C++Qt" {
        include!(<QtCore/QAbstractItemModel>);
        /// Qt's base class of every item model, which code that reads any model takes.
        #[qobject]
        type QAbstractItemModel;

        include!(<QtCore/QAbstractListModel>);
        /// Qt's base class for a model of one column and no children.
        #[qobject]
        #[base = QAbstractItemModel]
        type QAbstractListModel;
    }

    extern "RustQt" {
        /// The message list, seen from QML. Rust creates it and hands it to a view, so QML
        /// cannot create one.
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qml_uncreatable]
        type MessageListModel = super::MessageList;

        /// How many rows the list holds; `parent` is always invalid, as a list has no children.
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &MessageListModel, parent: &QModelIndex) -> i32;

        /// The value of `role` at the row of `index`, or an invalid variant when there is none.
        #[cxx_override]
        fn data(self: &MessageListModel, index: &QModelIndex, role: i32) -> QVariant;

        /// The names under which QML delegates read each role as a `required property`.
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &MessageListModel) -> QHash_i32_QByteArray;
    }

    // Qt's protected members, reached through the wrappers `#[inherit]` generates in the
    // subclass. Each `begin` call opens a change that only its matching `end` call closes; Qt
    // keeps the model in an inconsistent state in between, so they are `unsafe`.
    extern "RustQt" {
        /// Announces that rows `first` to `last` of `parent` are about to be inserted.
        ///
        /// # Safety
        ///
        /// The matching end call follows: [`Self::end_insert_rows`], after the rows are in place.
        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(
            self: Pin<&mut MessageListModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        /// Ends the insertion [`Self::begin_insert_rows`] began.
        ///
        /// # Safety
        ///
        /// The matching end call follows: it is called only after `begin_insert_rows`.
        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut MessageListModel>);

        /// Announces that rows `first` to `last` of `parent` are about to be removed.
        ///
        /// # Safety
        ///
        /// The matching end call follows: [`Self::end_remove_rows`], after the rows are gone.
        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut MessageListModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        /// Ends the removal [`Self::begin_remove_rows`] began.
        ///
        /// # Safety
        ///
        /// The matching end call follows: it is called only after `begin_remove_rows`.
        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut MessageListModel>);

        /// Announces that rows `first` to `last` of `source_parent` are about to move before
        /// row `destination_child` of `destination_parent`. Returns `false`, and announces
        /// nothing, when Qt refuses the move as a no-op or as a move into the moved rows.
        ///
        /// # Safety
        ///
        /// The matching end call follows: [`Self::end_move_rows`], after the rows have moved,
        /// and only when this returned `true`.
        #[inherit]
        #[cxx_name = "beginMoveRows"]
        unsafe fn begin_move_rows(
            self: Pin<&mut MessageListModel>,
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
        /// The matching end call follows: it is called only after `begin_move_rows` returned
        /// `true`.
        #[inherit]
        #[cxx_name = "endMoveRows"]
        unsafe fn end_move_rows(self: Pin<&mut MessageListModel>);

        /// Announces that every row is about to be replaced.
        ///
        /// # Safety
        ///
        /// The matching end call follows: [`Self::end_reset_model`], after the rows are replaced.
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut MessageListModel>);

        /// Ends the reset [`Self::begin_reset_model`] began.
        ///
        /// # Safety
        ///
        /// The matching end call follows: it is called only after `begin_reset_model`.
        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut MessageListModel>);
    }

    // SAFETY: from QtCore/qabstractitemmodel.h and qtmetamacros.h of Qt 6.12: `void
    // dataChanged(const QModelIndex &topLeft, const QModelIndex &bottomRight, const QList<int>
    // &roles = QList<int>())` is a signal of `QAbstractItemModel`, and a signal is a public member
    // function (`Q_SIGNALS` is `public`) whose call emits it (`Q_EMIT` is empty).
    unsafe extern "RustQt" {
        /// Tells the views that `roles` of the rows from `top_left` to `bottom_right` changed.
        ///
        /// Declared as an inherited function that emits the signal, rather than with
        /// `#[qsignal]`: nothing in Rust connects to it, and `#[qsignal]` would also generate the
        /// connection functions, which carry no `#[must_use]` and no `Debug`.
        #[inherit]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut MessageListModel>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QList_i32,
        );
    }

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `MessageListModel(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates an empty list with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "message_list_new"]
        fn make_unique() -> UniquePtr<MessageListModel>;
    }

    impl UniquePtr<MessageListModel> {}
}

// The list reaches `QAbstractItemModel` through `QAbstractListModel`; CXX-Qt casts one step only.
cxx_qt::impl_transitive_cast!(
    qobject::MessageListModel,
    qobject::QAbstractListModel,
    qobject::QAbstractItemModel
);

/// The role under which a delegate reads a message's subject: the first role Qt leaves to
/// applications.
const SUBJECT_ROLE: i32 = ItemDataRole::UserRole.repr;

/// The Rust side of `MessageListModel`, which holds no rows.
#[derive(Debug, Default)]
pub struct MessageList;

// Public, as Qt's `rowCount`, `data` and `roleNames` are, so that Rust can read the model the way
// a view does.
impl qobject::MessageListModel {
    /// How many rows the list holds: none.
    #[must_use]
    pub const fn row_count(&self, _parent: &QModelIndex) -> i32 {
        0
    }

    /// The value of `role` at the row of `index`: with no rows, no index names one, so always
    /// an invalid variant.
    #[must_use]
    pub fn data(&self, _index: &QModelIndex, _role: i32) -> QVariant {
        QVariant::default()
    }

    /// One role, `subject`.
    #[must_use]
    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut roles = QHash::<QHashPair_i32_QByteArray>::default();
        roles.insert(SUBJECT_ROLE, QByteArray::from("subject"));
        roles
    }
}
