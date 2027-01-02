// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! [`load_main`], which loads the window's QML as the program does, and [`tree`] and [`focused`],
//! which read the accessible tree Qt computes for the program through the declarations in
//! `testing::accessible`.
//!
//! The tree is what Qt hands each platform's bridge to assistive technology; what a bridge passes
//! on is read from the platform itself.

use core::cell::RefCell;
use core::fmt;
use core::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use cxx::UniquePtr;
use cxx_qt::casting::Upcast as _;
use cxx_qt_lib::{QQmlApplicationEngine, QString, QUrl};

use super::accessible::ffi;
use super::app::TestApplication;

/// What a node is: Qt's `QAccessible::Role`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Role(u32);

impl Role {
    /// `List`: a view of items, such as the message list and the mailbox tree.
    pub const LIST: Self = Self(0x21);
    /// `ListItem`: one item of a list.
    pub const LIST_ITEM: Self = Self(0x22);
    /// `Separator`: a line between two parts, such as a divider between two panes.
    pub const SEPARATOR: Self = Self(0x15);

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
    /// `Value`: what the node stands at, such as the text of a field.
    pub const VALUE: Self = Self(2);
}

// SAFETY: from QtGui/qaccessible_base.h of Qt 6.12: `enum Text { Name = 0, Description, ...,
// UserText = 0x0000ffff }`, nested in `QAccessible`, unscoped with no type written and no
// negative value, so `unsigned int` as for `Role`. `TextKind` is one `u32` with the same layout,
// and holds only values the enum names.
unsafe impl cxx::ExternType for TextKind {
    type Id = cxx::type_id!("QAccessible::Text");
    type Kind = cxx::kind::Trivial;
}

/// Which event Qt tells assistive technology of: Qt's `QAccessible::Event`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventKind(u32);

impl EventKind {
    /// `Announcement`: a message is to be spoken.
    pub const ANNOUNCEMENT: Self = Self(0x80D0);
}

// SAFETY: from QtGui/qaccessible_base.h of Qt 6.12: `enum Event`, nested in `QAccessible`, unscoped
// with no type written and no negative value, so `unsigned int` as for `Role`. `EventKind` is one
// `u32` with the same layout.
unsafe impl cxx::ExternType for EventKind {
    type Id = cxx::type_id!("QAccessible::Event");
    type Kind = cxx::kind::Trivial;
}

/// Whether a message may interrupt what is being said: Qt's
/// `QAccessible::AnnouncementPoliteness`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Politeness(i32);

impl Politeness {
    /// `Polite`: the message waits its turn.
    pub const POLITE: Self = Self(0);
    /// `Assertive`: the message is spoken at once.
    pub const ASSERTIVE: Self = Self(1);
}

// SAFETY: from QtGui/qaccessible_base.h of Qt 6.12: `enum class AnnouncementPoliteness { Polite,
// Assertive }`, nested in `QAccessible`. A scoped enum with no type written is an `int`, 32 bits on
// every platform we build. `Politeness` is one `i32` with the same layout.
unsafe impl cxx::ExternType for Politeness {
    type Id = cxx::type_id!("QAccessible::AnnouncementPoliteness");
    type Kind = cxx::kind::Trivial;
}

/// What takes each event in place of the platform's bridge: Qt's `QAccessible::UpdateHandler`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub struct UpdateHandler(Option<unsafe extern "C" fn(*mut ffi::QAccessibleEvent)>);

// SAFETY: from QtGui/qaccessible_base.h of Qt 6.12: `typedef void(*UpdateHandler)(QAccessibleEvent
// *event)`, nested in `QAccessible`. `UpdateHandler` is one pointer to a function of that form, and
// `None` is its null.
unsafe impl cxx::ExternType for UpdateHandler {
    type Id = cxx::type_id!("QAccessible::UpdateHandler");
    type Kind = cxx::kind::Trivial;
}

/// Writes the opaque C++ type's name: Rust sees nothing else of it.
impl fmt::Debug for ffi::QAccessibleEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QAccessibleEvent")
    }
}

/// Writes the opaque C++ type's name: Rust sees nothing else of it.
impl fmt::Debug for ffi::QAccessibleAnnouncementEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QAccessibleAnnouncementEvent")
    }
}

/// A message that a screen reader was asked to speak.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announcement {
    /// Its words.
    pub text: String,
    /// Whether it may interrupt.
    pub politeness: Politeness,
}

thread_local! {
    /// What was announced since a [`Listener`] started. Qt calls the handler on the GUI thread,
    /// which is the one that reads this.
    static HEARD: RefCell<Vec<Announcement>> = const { RefCell::new(Vec::new()) };
}

/// Hears what Qt asks the platform to speak, in place of the platform, until it is dropped.
#[derive(Debug)]
pub struct Listener {
    before: UpdateHandler,
}

impl Listener {
    /// Starts to hear, with nothing heard yet.
    #[must_use]
    pub fn start() -> Self {
        HEARD.with_borrow_mut(Vec::clear);
        Self {
            before: ffi::QAccessible::install_update_handler(UpdateHandler(Some(hear))),
        }
    }

    /// What was announced so far, in order.
    #[must_use]
    pub fn announcements(&self) -> Vec<Announcement> {
        HEARD.with_borrow(Clone::clone)
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ours: UpdateHandler = ffi::QAccessible::install_update_handler(self.before);
    }
}

/// Keeps the message of `event` when it is an announcement.
///
/// # Safety
///
/// `event` points to a live event, as Qt gives its handler.
unsafe extern "C" fn hear(event: *mut ffi::QAccessibleEvent) {
    // SAFETY: the caller gives a live event, which nothing changes during this call.
    let kind = unsafe { &*event }.kind();
    if kind != EventKind::ANNOUNCEMENT {
        return;
    }
    // SAFETY: Qt gives this kind to a `QAccessibleAnnouncementEvent` alone. `QAccessibleEvent` is
    // its only base, so both begin at the same address.
    let announcement = unsafe { &*event.cast::<ffi::QAccessibleAnnouncementEvent>() };
    let said = Announcement {
        text: announcement.message().to_string(),
        politeness: announcement.politeness(),
    };
    HEARD.with_borrow_mut(|heard| heard.push(said));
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

/// One node of the accessible tree, with how deep it lies under the application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// 0 for the application, 1 for its windows, and so on.
    pub depth: usize,
    /// What the node is.
    pub role: Role,
    /// Its name.
    pub name: String,
    /// Its description.
    pub description: String,
    /// Its value, empty for a node that gives none.
    pub value: String,
}

/// The engine that holds the program's windows; dropping it deletes them.
pub struct LoadedMain {
    _engine: UniquePtr<QQmlApplicationEngine>,
}

impl fmt::Debug for LoadedMain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadedMain").finish_non_exhaustive()
    }
}

/// Loads the window's QML into an engine set up as the program sets up its own.
///
/// Returns the engine, which shows the program a test started before. Its windows open and fill as
/// the event loop runs.
///
/// # Panics
///
/// When the window's QML does not load.
#[must_use]
pub fn load_main() -> LoadedMain {
    load(&QUrl::from(crate::MAIN_QML))
}

/// [`load_main`] for the QML file at `path`, which makes a program of its own around the window's.
///
/// # Panics
///
/// When the file does not load.
#[must_use]
pub fn load_file(path: &str) -> LoadedMain {
    load(&QUrl::from_local_file(&QString::from(path)))
}

/// Loads the QML at `url` into an engine set up as the program sets up its own.
fn load(url: &QUrl) -> LoadedMain {
    let mut engine = QQmlApplicationEngine::new();
    crate::set_up_engine(
        engine.pin_mut().upcast_pin(),
        &crate::StartupPaths::compiled_in().qml_import_paths,
    );
    // CXX-Qt asks a connected closure to be `Send`, so what it saw is passed in an atomic; the
    // connection is direct and the engine creates the objects inside `load`, on this thread.
    let created = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&created);
    let _connection = engine
        .pin_mut()
        .on_object_created(move |_engine, object, _url| {
            seen.store(!object.is_null(), Ordering::Relaxed);
        });
    engine.pin_mut().load(url);
    assert!(created.load(Ordering::Relaxed), "the window's QML loads");
    LoadedMain { _engine: engine }
}

/// The accessible tree of `application`, depth first: the application, then each of its windows.
///
/// # Panics
///
/// When the application has no accessible node.
#[must_use]
pub fn tree(application: &TestApplication) -> Vec<Node> {
    let mut nodes = Vec::new();
    walk(root_of(application), 0, &mut nodes);
    nodes
}

/// The node that has the keyboard focus, as Qt's tree gives it; its depth is not counted. `None`
/// when no node of `application` has the focus.
///
/// # Panics
///
/// As [`tree`] does.
#[must_use]
pub fn focused(application: &TestApplication) -> Option<Node> {
    let root = root_of(application);
    let mut at = root;
    // The application names its window with the focus, and the window the item.
    // SAFETY: Qt returns a live node or null, and keeps it while the application lives.
    while let Some(below) = unsafe { at.focus_child().as_ref() } {
        if core::ptr::eq(below, at) {
            break;
        }
        at = below;
    }
    (!core::ptr::eq(at, root)).then(|| node_of(at, 0))
}

/// The node of `application`.
fn root_of(application: &TestApplication) -> &ffi::QAccessibleInterface {
    // SAFETY: the object is the application's, alive for this call; Qt keeps the node. Qt takes a
    // pointer to an object it may change, and no reference to this one is used meanwhile.
    let root =
        unsafe { ffi::QAccessible::query_accessible_interface(application.object().cast_mut()) };
    // SAFETY: Qt returns a live node or null, and keeps it while the application lives.
    unsafe { root.as_ref() }.expect("the application has an accessible node")
}

/// What `node`, which lies `depth` deep, says of itself.
fn node_of(node: &ffi::QAccessibleInterface, depth: usize) -> Node {
    Node {
        depth,
        role: node.role(),
        name: node.text(TextKind::NAME).to_string(),
        description: node.text(TextKind::DESCRIPTION).to_string(),
        value: node.text(TextKind::VALUE).to_string(),
    }
}

/// Adds `node` and its descendants, depth first, to `nodes`.
fn walk(node: &ffi::QAccessibleInterface, depth: usize, nodes: &mut Vec<Node>) {
    nodes.push(node_of(node, depth));
    for index in 0_i32..node.child_count() {
        // SAFETY: Qt returns a live node or null for an index below the count, and keeps it.
        if let Some(child) = unsafe { node.child(index).as_ref() } {
            walk(child, depth.saturating_add(1), nodes);
        }
    }
}
