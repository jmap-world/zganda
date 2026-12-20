// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of Qt's `QAbstractItemModelTester`, from its header. The code that attaches
//! it is in `testing::tester`; this file holds declarations only.

// cxx names a Rust type of a bridge only as `super::<type>`.
pub use super::tester::ReportingMode;

/// The declarations; public because cxx and CXX-Qt make their items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod ffi {
    // SAFETY: aliases of CXX-Qt's `QObject` and of the item model base the models' bridge
    // declares, each through Qt's header. CXX-Qt declares `QObject` only in a bridge that
    // declares a `QObject` type of its own, which this one does not.
    unsafe extern "C++" {
        include!(<QtCore/QObject>);
        /// The base class of every Qt object.
        type QObject = cxx_qt::QObject;
        include!(<QtCore/QAbstractItemModel>);
        /// Qt's base class of every item model.
        type QAbstractItemModel = crate::model::message_list_model::qobject::QAbstractItemModel;
    }

    // SAFETY: from QtTest/qabstractitemmodeltester.h of Qt 6.12: the class
    // `QAbstractItemModelTester`, outside any namespace, and its nested `enum class
    // FailureReportingMode`, which `ReportingMode` lays out as Qt does (see its `ExternType`).
    unsafe extern "C++" {
        include!(<QtTest/QAbstractItemModelTester>);
        /// Qt's model tester, a `QObject` that checks the model it is given.
        type QAbstractItemModelTester;

        /// How the tester reports a failed check.
        #[namespace = "QAbstractItemModelTester"]
        #[cxx_name = "FailureReportingMode"]
        type ReportingMode = super::ReportingMode;
    }

    // SAFETY: `cxx-qt-lib/common.h` declares `template <typename T, typename... Args> T
    // *new_ptr(Args... args)`, which returns `new T(args...)`; cxx instantiates it through the
    // declared signature, and the constructor `QAbstractItemModelTester(QAbstractItemModel
    // *model, FailureReportingMode mode, QObject *parent = nullptr)` of the same header takes
    // the mode by value, as `ReportingMode` is a trivial type.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates a tester of `model` that reports in `mode`, as a child of `parent`, and runs
        /// every check once.
        ///
        /// # Safety
        ///
        /// `model` points to a live model, and `parent` to a live object or is null. A tester
        /// with no parent is never deleted.
        #[rust_name = "tester_new"]
        unsafe fn new_ptr(
            model: *mut QAbstractItemModel,
            mode: ReportingMode,
            parent: *mut QObject,
        ) -> *mut QAbstractItemModelTester;
    }
}
