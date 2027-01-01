// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `WindowsModel` (declared in `objects::windows_model`): one row for each window, in
//! the order of their identifiers, whose one role gives the window's object.

use core::cell::RefCell;
use core::fmt;
use core::pin::Pin;
use std::ptr;

use cxx::UniquePtr;
use cxx_qt::QObject;
use cxx_qt::casting::Upcast as _;
use cxx_qt_lib::{
    ItemDataRole, QByteArray, QHash, QHashPair_i32_QByteArray, QModelIndex, QObjectMutPtr, QVariant,
};
use zganda_app::WindowId;

use super::window_object::qobject::ZgandaWindow;
use super::windows_model::qobject;

/// The number of the role `windowObject`: the first Qt leaves to a model.
const WINDOW_OBJECT: i32 = ItemDataRole::UserRole.repr;

/// The Rust side of `WindowsModel`: the rows, which only the GUI thread touches.
#[derive(Default)]
pub struct Windows {
    rows: RefCell<Vec<Row>>,
}

/// One window.
struct Row {
    id: WindowId,
    window: UniquePtr<ZgandaWindow>,
    /// The same object as the role gives it, made once, as `data` cannot pin the object.
    object: QObjectMutPtr,
}

/// Written by hand, as a window is shown by its identifier alone.
impl fmt::Debug for Windows {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.rows.borrow().iter().map(|row| row.id))
            .finish()
    }
}

/// A row as Qt's `int`.
fn qt_row(row: usize) -> i32 {
    i32::try_from(row).expect("the store bounds the open views, and so the windows, far below 2^31")
}

impl qobject::WindowsModel {
    /// How many windows there are; none under a valid parent, as the rows form a list.
    #[must_use]
    pub fn row_count(&self, parent: &QModelIndex) -> i32 {
        if parent.is_valid() {
            return 0;
        }
        qt_row(self.rows.borrow().len())
    }

    /// The window's object at the row of `index`, or an invalid variant for another role or a row
    /// the model does not have.
    #[must_use]
    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Ok(at) = usize::try_from(index.row()) else {
            return QVariant::default();
        };
        if !index.is_valid() || index.column() != 0_i32 || role != WINDOW_OBJECT {
            return QVariant::default();
        }
        self.rows
            .borrow()
            .get(at)
            .map_or_else(QVariant::default, |row| QVariant::from(&row.object))
    }

    /// The name of the one role, as a QML delegate reads it.
    #[must_use]
    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut names = QHash::<QHashPair_i32_QByteArray>::default();
        names.insert(WINDOW_OBJECT, QByteArray::from("windowObject"));
        names
    }

    /// The object of the window `id`, if it has a row. The model owns it until the row is removed.
    pub(super) fn window(&self, id: WindowId) -> Option<*mut ZgandaWindow> {
        self.rows
            .borrow()
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.window.as_mut_ptr())
    }

    /// Gives `window` the row its identifier, `id`, places it at.
    pub(super) fn insert(
        mut self: Pin<&mut Self>,
        id: WindowId,
        mut window: UniquePtr<ZgandaWindow>,
    ) {
        let base: Pin<&mut QObject> = window.pin_mut().upcast_pin();
        // SAFETY: a Qt object is not moved through the pointer, and the row that gives the pointer
        // out owns the object.
        let object = unsafe { QObjectMutPtr::from_raw(ptr::from_mut(base.get_unchecked_mut())) };
        let at = self.rows.borrow().partition_point(|row| row.id < id);
        let root = QModelIndex::default();
        // SAFETY: the matching end call follows once the row is in place.
        unsafe {
            self.as_mut()
                .begin_insert_rows(&root, qt_row(at), qt_row(at));
        }
        self.rows
            .borrow_mut()
            .insert(at, Row { id, window, object });
        // SAFETY: the matching begin call is above.
        unsafe {
            self.end_insert_rows();
        }
    }

    /// Takes the row of the window `id` out and ends its object.
    ///
    /// The object is deleted later, not dropped here. The view that showed the row deletes its QML
    /// window later too, and that window's bindings would run once more on an object that is gone.
    /// Qt deletes in the order it was asked, and the view asked first.
    ///
    /// # Panics
    ///
    /// When there is no such row.
    pub(super) fn remove(mut self: Pin<&mut Self>, id: WindowId) {
        let at = self
            .rows
            .borrow()
            .iter()
            .position(|row| row.id == id)
            .expect("a window that is closed has a row");
        let root = QModelIndex::default();
        // SAFETY: the matching end call follows once the row is gone.
        unsafe {
            self.as_mut()
                .begin_remove_rows(&root, qt_row(at), qt_row(at));
        }
        let removed = self.rows.borrow_mut().remove(at);
        // SAFETY: the matching begin call is above.
        unsafe {
            self.end_remove_rows();
        }
        let Row {
            id: _,
            mut window,
            object: _,
        } = removed;
        window.pin_mut().detach();
        window.pin_mut().delete_later();
        // Qt owns the object now.
        let _: *mut ZgandaWindow = window.into_raw();
    }

    /// The window at the row `row`. It lives until its row is removed.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn window_at(&self, row: usize) -> Option<&ZgandaWindow> {
        let window = self.rows.borrow().get(row)?.window.as_mut_ptr();
        // SAFETY: the row owns the window, and the caller reads it only while the row is there.
        unsafe { window.as_ref() }
    }
}
