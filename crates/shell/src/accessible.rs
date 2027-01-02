// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The declarations of Qt's accessibility interface, from its headers.
//!
//! A test reads through them the accessible tree Qt computes for a window. The code that walks
//! the tree is in `testing::accessibility`; this file holds declarations only.
//!
//! A node's state is not declared: Qt's `QAccessible::State` is a `struct` of bit-fields, whose
//! layout cxx cannot declare. Which node has the focus is asked of the nodes themselves.

// cxx names a Rust type of a bridge only as `super::<type>`.
pub use super::accessibility::{EventKind, Politeness, Role, TextKind, UpdateHandler};

/// The declarations; public because cxx and CXX-Qt make their items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod ffi {
    // SAFETY: aliases of CXX-Qt's `QObject` and of `cxx-qt-lib`'s `QString`, each through its
    // own header. CXX-Qt declares `QObject` only in a bridge that declares a `QObject` type of
    // its own, which this one does not.
    unsafe extern "C++" {
        include!(<QtCore/QObject>);
        /// The base class of every Qt object.
        type QObject = cxx_qt::QObject;
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string.
        type QString = cxx_qt_lib::QString;
    }

    // SAFETY: from QtGui/qaccessible_base.h of Qt 6.12: the class `QAccessible`, outside any
    // namespace, with `static QAccessibleInterface *queryAccessibleInterface(QObject *)` and the
    // nested unscoped enums `Role` and `Text`, which `Role` and `TextKind` lay out as Qt does
    // (see their `ExternType`); and from QtGui/qaccessible.h, the class `QAccessibleInterface`
    // with `virtual QAccessible::Role role() const`, `virtual QString text(QAccessible::Text t)
    // const`, `virtual int childCount() const`, `virtual QAccessibleInterface *child(int
    // index) const` and `virtual QAccessibleInterface *focusChild() const`, each the only member
    // of its name. Qt owns every interface it returns. From the same two headers, `static
    // UpdateHandler installUpdateHandler(UpdateHandler)`, the classes `QAccessibleEvent`, with
    // `QAccessible::Event type() const`, and `QAccessibleAnnouncementEvent`, with `QString message()
    // const` and `QAccessible::AnnouncementPoliteness politeness() const`; the types each names are
    // laid out as Qt's (see their `ExternType`).
    unsafe extern "C++" {
        include!(<QtGui/QAccessible>);
        /// The class that holds Qt's accessibility functions and enums.
        type QAccessible;
        /// One node of the accessible tree.
        type QAccessibleInterface;

        /// Something that Qt tells assistive technology.
        type QAccessibleEvent;
        /// The event that asks for a message to be spoken.
        type QAccessibleAnnouncementEvent;

        /// Which event it is.
        #[namespace = "QAccessible"]
        #[cxx_name = "Event"]
        type EventKind = super::EventKind;
        /// Whether a message may interrupt what is being said.
        #[namespace = "QAccessible"]
        #[cxx_name = "AnnouncementPoliteness"]
        type Politeness = super::Politeness;
        /// What takes each event in place of the platform.
        #[namespace = "QAccessible"]
        type UpdateHandler = super::UpdateHandler;

        /// What a node is.
        #[namespace = "QAccessible"]
        type Role = super::Role;
        /// Which of a node's texts is asked for.
        #[namespace = "QAccessible"]
        #[cxx_name = "Text"]
        type TextKind = super::TextKind;

        /// The node of `object`, or null when it has none. Qt keeps the node and deletes it with
        /// the object.
        ///
        /// # Safety
        ///
        /// `object` points to a live object, and an application object exists.
        #[Self = "QAccessible"]
        #[cxx_name = "queryAccessibleInterface"]
        unsafe fn query_accessible_interface(object: *mut QObject) -> *mut QAccessibleInterface;

        /// Has `handler` take each event from now on, and returns what took them before.
        #[Self = "QAccessible"]
        #[cxx_name = "installUpdateHandler"]
        #[must_use]
        fn install_update_handler(handler: UpdateHandler) -> UpdateHandler;

        /// Which event it is.
        #[cxx_name = "type"]
        fn kind(self: &QAccessibleEvent) -> EventKind;

        /// What is to be spoken.
        fn message(self: &QAccessibleAnnouncementEvent) -> QString;

        /// How it is to be spoken.
        fn politeness(self: &QAccessibleAnnouncementEvent) -> Politeness;

        /// What the node is.
        fn role(self: &QAccessibleInterface) -> Role;

        /// The node's text of `kind`.
        fn text(self: &QAccessibleInterface, kind: TextKind) -> QString;

        /// How many children the node has.
        #[cxx_name = "childCount"]
        fn child_count(self: &QAccessibleInterface) -> i32;

        /// The child at `index`, or null when there is none.
        fn child(self: &QAccessibleInterface, index: i32) -> *mut QAccessibleInterface;

        /// The node below this one that has the keyboard focus, which need not be a direct child,
        /// or null when there is none.
        #[cxx_name = "focusChild"]
        fn focus_child(self: &QAccessibleInterface) -> *mut QAccessibleInterface;
    }
}
