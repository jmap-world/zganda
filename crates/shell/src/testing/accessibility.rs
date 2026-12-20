// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! [`load_main_window`], which loads the window's QML as the program does, and [`tree`], which
//! reads the accessible tree Qt computes for it through the declarations in
//! `testing::accessible`.
//!
//! The tree is what Qt hands each platform's bridge to assistive technology; what a bridge passes
//! on is read from the platform itself.

use core::fmt;
use core::ptr;
use core::sync::atomic::{AtomicPtr, Ordering};
use std::sync::Arc;

use cxx::UniquePtr;
use cxx_qt::casting::Upcast as _;
use cxx_qt_lib::{QQmlApplicationEngine, QUrl};

use super::accessible::ffi;

/// What a node is: Qt's `QAccessible::Role`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Role(u32);

impl Role {
    /// `List`: a view of items, such as the message list and the mailbox tree.
    pub const LIST: Self = Self(0x21);
    /// `ListItem`: one item of a list.
    pub const LIST_ITEM: Self = Self(0x22);

    /// Qt's number for the role, as its header gives it.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

// SAFETY: from QtGui/qaccessible_base.h of Qt 6.12: `enum Role`, nested in `QAccessible`, an
// unscoped enum with no type written whose values run from 0 to 0x0000ffff, none negative; the
// compilers Qt supports give such an enum the type `unsigned int`, 32 bits on every platform we
// build. `Role` is one `u32` with the same layout.
unsafe impl cxx::ExternType for Role {
    type Id = cxx::type_id!("QAccessible::Role");
    type Kind = cxx::kind::Trivial;
}

/// Which of a node's texts is asked for: Qt's `QAccessible::Text`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextKind(u32);

impl TextKind {
    /// `Name`: what the node is called.
    pub const NAME: Self = Self(0);
    /// `Description`: more about the node.
    pub const DESCRIPTION: Self = Self(1);
}

// SAFETY: from QtGui/qaccessible_base.h of Qt 6.12: `enum Text { Name = 0, Description, ...,
// UserText = 0x0000ffff }`, nested in `QAccessible`, unscoped with no type written and no
// negative value, so `unsigned int` as for `Role`. `TextKind` is one `u32` with the same layout,
// and holds only values the enum names.
unsafe impl cxx::ExternType for TextKind {
    type Id = cxx::type_id!("QAccessible::Text");
    type Kind = cxx::kind::Trivial;
}

/// Writes the opaque C++ type's name: Rust sees nothing else of it.
impl fmt::Debug for ffi::QAccessible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QAccessible")
    }
}

/// Writes the opaque C++ type's name: Rust sees nothing else of it.
impl fmt::Debug for ffi::QAccessibleInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QAccessibleInterface")
    }
}

/// One node of the accessible tree, with how deep it lies under the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// 0 for the window, 1 for its children, and so on.
    pub depth: usize,
    /// What the node is.
    pub role: Role,
    /// Its name.
    pub name: String,
    /// Its description.
    pub description: String,
}

/// The window's engine, kept alive while the window is read, and the window it created.
pub struct LoadedWindow {
    /// The engine owns the window; dropping it deletes the window.
    _engine: UniquePtr<QQmlApplicationEngine>,
    /// The window's root object, or null when the QML did not load.
    window: *mut ffi::QObject,
}

impl fmt::Debug for LoadedWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadedWindow").finish_non_exhaustive()
    }
}

/// Loads the window's QML into an engine set up as the program sets up its own.
///
/// Returns the engine with the window it created. The window exists when the call returns; its
/// views fill as the event loop runs.
///
/// # Panics
///
/// When the window's QML does not load.
#[must_use]
pub fn load_main_window() -> LoadedWindow {
    let mut engine = QQmlApplicationEngine::new();
    crate::set_up_engine(
        engine.pin_mut().upcast_pin(),
        &crate::StartupPaths::compiled_in().qml_import_paths,
    );
    // CXX-Qt asks a connected closure to be `Send`, so the pointer is passed in an atomic; the
    // connection is direct and the engine creates the window inside `load`, on this thread.
    let created = Arc::new(AtomicPtr::new(ptr::null_mut()));
    let seen = Arc::clone(&created);
    let _connection = engine
        .pin_mut()
        .on_object_created(move |_engine, object, _url| {
            seen.store(object, Ordering::Relaxed);
        });
    engine.pin_mut().load(&QUrl::from(crate::MAIN_QML));
    let window = created.load(Ordering::Relaxed);
    assert!(!window.is_null(), "the window's QML loads");
    LoadedWindow {
        _engine: engine,
        window,
    }
}

/// The accessible tree of `window`, depth first, from the window down.
///
/// # Panics
///
/// When the window has no accessible node.
#[must_use]
pub fn tree(window: &LoadedWindow) -> Vec<Node> {
    // SAFETY: the window is alive while its engine is, which `window` holds; Qt keeps the node.
    let root = unsafe { ffi::QAccessible::query_accessible_interface(window.window) };
    // SAFETY: Qt returns a live node or null, and keeps it while the window lives.
    let root_node = unsafe { root.as_ref() }.expect("the window has an accessible node");
    let mut nodes = Vec::new();
    walk(root_node, 0, &mut nodes);
    nodes
}

/// Adds `node` and its descendants, depth first, to `nodes`.
fn walk(node: &ffi::QAccessibleInterface, depth: usize, nodes: &mut Vec<Node>) {
    nodes.push(Node {
        depth,
        role: node.role(),
        name: node.text(TextKind::NAME).to_string(),
        description: node.text(TextKind::DESCRIPTION).to_string(),
    });
    for index in 0_i32..node.child_count() {
        // SAFETY: Qt returns a live node or null for an index below the count, and keeps it.
        if let Some(child) = unsafe { node.child(index).as_ref() } {
            walk(child, depth.saturating_add(1), nodes);
        }
    }
}
