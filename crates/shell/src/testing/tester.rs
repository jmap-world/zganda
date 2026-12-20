// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! [`attach_tester`], which attaches Qt's `QAbstractItemModelTester` (declared in
//! `testing::model_tester`) to a model.
//!
//! The tester checks the whole model once when attached and again on every signal the model
//! emits: row counts before and after each insertion, removal and move, the parent of every
//! index, and the values `data` returns for the roles Qt defines.

use core::fmt;
use core::pin::Pin;
use std::ptr;

use cxx_qt::casting::Upcast;

use super::model_tester::ffi;

/// How the tester reports a failed check: Qt's `QAbstractItemModelTester::FailureReportingMode`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportingMode(i32);

impl ReportingMode {
    /// `Fatal`: a failed check calls `qFatal`, which prints the check with its file and line and
    /// ends the process. The default mode, `QtTest`, reports only to Qt Test's loggers, which
    /// exist only inside Qt Test's own runner, so a failure outside it would pass unseen.
    pub const FATAL: Self = Self(2);
}

// SAFETY: from QtTest/qabstractitemmodeltester.h of Qt 6.12: `enum class FailureReportingMode {
// QtTest, Warning, Fatal }`, nested in `QAbstractItemModelTester`, whose underlying type is
// `int` (an `enum class` with none written) and whose values are QtTest = 0, Warning = 1 and
// Fatal = 2; `ReportingMode` is one `i32` with the same layout, and holds only those values.
unsafe impl cxx::ExternType for ReportingMode {
    type Id = cxx::type_id!("QAbstractItemModelTester::FailureReportingMode");
    type Kind = cxx::kind::Trivial;
}

/// Writes the opaque C++ type's name: Rust sees nothing else of it.
impl fmt::Debug for ffi::QAbstractItemModelTester {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QAbstractItemModelTester")
    }
}

/// Attaches Qt's model tester to `model` in its `Fatal` mode, which checks the model at once and
/// again on every signal, and ends the process at the first check that fails.
///
/// The tester is the model's child, so Qt deletes it with the model, and it never outlives the
/// model it reads.
pub fn attach_tester(model: Pin<&mut impl Upcast<ffi::QAbstractItemModel>>) {
    let item_model: Pin<&mut ffi::QAbstractItemModel> = model.upcast_pin();
    // SAFETY: a Qt object does not move, so its address may be handed to Qt.
    let model_pointer = ptr::from_mut(unsafe { item_model.get_unchecked_mut() });
    // The parent is derived from the model's pointer, not from a second borrow of the model, so
    // that taking it cannot invalidate the first pointer.
    // SAFETY: `model_pointer` points to a live `QAbstractItemModel`, which derives from `QObject`.
    let parent_pointer = unsafe {
        <ffi::QAbstractItemModel as Upcast<ffi::QObject>>::upcast_ptr(model_pointer).cast_mut()
    };
    // SAFETY: both pointers are to the live model, which is the tester's parent and so outlives
    // it. The tester is owned by its parent, so the pointer returned is not needed.
    let _: *mut ffi::QAbstractItemModelTester =
        unsafe { ffi::tester_new(model_pointer, ReportingMode::FATAL, parent_pointer) };
}
