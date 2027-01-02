// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Qt's `QSignalSpy`, declared from its header, and what records with it: [`DataChangedSpy`] each
//! `dataChanged` of a model, [`ResetSpy`] its resets and [`ChangeSpy`] a property's changes.
//!
//! The spy connects to the signal through Qt's meta-object system by its C++ signature, as a view
//! does, so what it records is what a view receives.

use core::fmt;
use std::ptr;

use cxx::UniquePtr;
use cxx_qt::casting::Upcast;
use cxx_qt_lib::{QList, QModelIndex, QVariant};

use crate::testing::model_tester::ffi::QAbstractItemModel;

/// The declarations; public because cxx and CXX-Qt make their items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod ffi {
    // SAFETY: aliases of CXX-Qt's `QObject` and of `cxx-qt-lib`'s list of variants, each through
    // its own header.
    unsafe extern "C++" {
        include!(<QtCore/QObject>);
        /// The base class of every Qt object.
        type QObject = cxx_qt::QObject;
        include!("cxx-qt-lib/qlist.h");
        /// Qt's list of variants, as `cxx-qt-lib` binds it: the arguments of one emission.
        type QList_QVariant = cxx_qt_lib::QList<cxx_qt_lib::QVariant>;
    }

    // SAFETY: from QtTest/qsignalspy.h of Qt 6.12: `class QSignalSpy : public
    // QList<QList<QVariant>>`, outside any namespace, with `bool isValid() const`; and from
    // QtCore/qlist.h, its base's `bool isEmpty() const noexcept` and `T takeFirst()`, each the
    // only member of its name.
    unsafe extern "C++" {
        include!(<QtTest/QSignalSpy>);
        /// Qt's signal spy: a list holding the arguments of each emission of one signal.
        type QSignalSpy;

        /// Whether the spy is connected: the object has the signal it was given.
        #[cxx_name = "isValid"]
        fn is_valid(self: &QSignalSpy) -> bool;

        /// Whether no emission is recorded.
        #[cxx_name = "isEmpty"]
        fn is_empty(self: &QSignalSpy) -> bool;

        /// Removes the oldest emission recorded and returns its arguments.
        #[must_use]
        #[cxx_name = "takeFirst"]
        fn take_first(self: Pin<&mut QSignalSpy>) -> QList_QVariant;
    }

    // SAFETY: `cxx-qt-lib/common.h` declares `template <typename T, typename... Args>
    // std::unique_ptr<T> make_unique(Args... args)`, which returns `std::make_unique<T>(args...)`;
    // cxx instantiates it through the declared signature, and the constructor `QSignalSpy(const
    // QObject *obj, const char *aSignal)` of QtTest/qsignalspy.h connects to the signal at once.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates a spy on the signal `signal` of `object`, written as Qt's `SIGNAL` macro
        /// writes it.
        ///
        /// # Safety
        ///
        /// `object` points to a live object that outlives the spy, and `signal` to a string
        /// ending in a NUL byte.
        #[rust_name = "signal_spy_new"]
        unsafe fn make_unique(
            object: *const QObject,
            signal: *const c_char,
        ) -> UniquePtr<QSignalSpy>;
    }
}

/// Writes the opaque C++ type's name: Rust sees nothing else of it.
impl fmt::Debug for ffi::QSignalSpy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QSignalSpy")
    }
}

/// `QAbstractItemModel::dataChanged`, as Qt's `SIGNAL` macro writes it: the code 2 for a signal,
/// then the normalised signature.
const DATA_CHANGED: &core::ffi::CStr = c"2dataChanged(QModelIndex,QModelIndex,QList<int>)";

/// `QAbstractItemModel::modelReset`, written the same way.
const MODEL_RESET: &core::ffi::CStr = c"2modelReset()";

/// One emission of `dataChanged`: the first row, the last row and the roles it names.
pub type Emission = (i32, i32, Vec<i32>);

/// A spy on the signal `signal` of `object`.
///
/// # Panics
///
/// When the spy cannot connect, which means the object has no such signal.
fn connect(object: &ffi::QObject, signal: &'static core::ffi::CStr) -> UniquePtr<ffi::QSignalSpy> {
    // SAFETY: the object is live, and the caller keeps it alive while the spy is; the signal is a
    // C string literal.
    let spy = unsafe { ffi::signal_spy_new(ptr::from_ref(object), signal.as_ptr()) };
    assert!(spy.is_valid(), "the object has the signal {signal:?}");
    spy
}

/// How many emissions `spy` recorded since they were last counted.
fn count(spy: &mut UniquePtr<ffi::QSignalSpy>) -> usize {
    let mut emissions = 0_usize;
    while !spy.is_empty() {
        drop(spy.pin_mut().take_first());
        emissions = emissions.saturating_add(1);
    }
    emissions
}

/// The model `model` as the object it is.
fn object_of(model: &impl Upcast<QAbstractItemModel>) -> &ffi::QObject {
    let item_model: &QAbstractItemModel = model.upcast();
    item_model.upcast()
}

/// Counts the emissions of a property's change signal.
pub struct ChangeSpy {
    spy: UniquePtr<ffi::QSignalSpy>,
}

impl ChangeSpy {
    /// Starts recording the emissions of `signal` of `object`, which must outlive the spy. The
    /// signal is written as Qt's `SIGNAL` macro writes it: `2phaseChanged()`.
    ///
    /// # Panics
    ///
    /// When the spy cannot connect, which means the object has no such signal.
    #[must_use]
    pub fn on(object: &impl Upcast<ffi::QObject>, signal: &'static core::ffi::CStr) -> Self {
        Self {
            spy: connect(object.upcast(), signal),
        }
    }

    /// [`on`](Self::on) for an item model, which CXX-Qt casts to a `QObject` only by way of
    /// `QAbstractItemModel`.
    ///
    /// # Panics
    ///
    /// As [`on`](Self::on) does.
    #[must_use]
    pub fn on_model(
        model: &impl Upcast<QAbstractItemModel>,
        signal: &'static core::ffi::CStr,
    ) -> Self {
        Self {
            spy: connect(object_of(model), signal),
        }
    }

    /// How many times the signal was emitted since the last call.
    pub fn take(&mut self) -> usize {
        count(&mut self.spy)
    }
}

impl fmt::Debug for ChangeSpy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChangeSpy").finish_non_exhaustive()
    }
}

/// Counts the resets a model emits.
pub struct ResetSpy {
    spy: UniquePtr<ffi::QSignalSpy>,
}

impl ResetSpy {
    /// Starts recording the `modelReset` emissions of `model`, which must outlive the spy.
    ///
    /// # Panics
    ///
    /// When the spy cannot connect, which means the model has no such signal.
    #[must_use]
    pub fn on(model: &impl Upcast<QAbstractItemModel>) -> Self {
        Self {
            spy: connect(object_of(model), MODEL_RESET),
        }
    }

    /// How many resets were emitted since the last call.
    pub fn take(&mut self) -> usize {
        count(&mut self.spy)
    }
}

impl fmt::Debug for ResetSpy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResetSpy").finish_non_exhaustive()
    }
}

/// Records each `dataChanged` a model emits, as the first and the last row it names and its
/// roles.
pub struct DataChangedSpy {
    spy: UniquePtr<ffi::QSignalSpy>,
}

impl DataChangedSpy {
    /// Starts recording the `dataChanged` emissions of `model`, which must outlive the spy.
    ///
    /// # Panics
    ///
    /// When the spy cannot connect, which means the model has no such signal.
    #[must_use]
    pub fn on(model: &impl Upcast<QAbstractItemModel>) -> Self {
        Self {
            spy: connect(object_of(model), DATA_CHANGED),
        }
    }

    /// The rows of the emissions recorded since the last call, oldest first, each as its first
    /// and its last row.
    ///
    /// # Panics
    ///
    /// As [`Self::take_with_roles`] does.
    pub fn take(&mut self) -> Vec<(i32, i32)> {
        self.take_with_roles()
            .into_iter()
            .map(|(first, last, _)| (first, last))
            .collect()
    }

    /// The emissions recorded since the last call, oldest first.
    ///
    /// # Panics
    ///
    /// When an emission's arguments are not two model indexes and a list of roles, which
    /// `dataChanged`'s always are.
    pub fn take_with_roles(&mut self) -> Vec<Emission> {
        let mut emissions = Vec::new();
        while !self.spy.is_empty() {
            let arguments = self.spy.pin_mut().take_first();
            let row = |at: isize| {
                arguments
                    .get(at)
                    .and_then(QVariant::value::<QModelIndex>)
                    .expect("dataChanged's first two arguments are model indexes")
                    .row()
            };
            let roles = arguments
                .get(2)
                .and_then(QVariant::value::<QList<i32>>)
                .expect("dataChanged's third argument is a list of roles");
            emissions.push((row(0), row(1), roles.iter().copied().collect()));
        }
        emissions
    }
}

impl fmt::Debug for DataChangedSpy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DataChangedSpy").finish_non_exhaustive()
    }
}
