// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Reaching an object through its pointer, with no borrow of its owner held.
//!
//! Qt calls out of an object while it changes, and QML may then read a property of its owner. A
//! reference to the object taken through the owner would still borrow the owner at that moment.

use core::pin::Pin;

/// A pinned reference to the object `pointer` points to.
///
/// # Safety
///
/// `pointer` is null or points to a Qt object that lives as long as the returned reference, and no
/// other reference to that object is used for as long.
pub(crate) const unsafe fn pinned<'object, T>(pointer: *mut T) -> Pin<&'object mut T> {
    // SAFETY: the caller's promise; a Qt object never moves, so pinning it is sound.
    unsafe {
        Pin::new_unchecked(
            pointer
                .as_mut()
                .expect("an owner's object exists for as long as the owner"),
        )
    }
}
