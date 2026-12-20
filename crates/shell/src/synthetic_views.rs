// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `SyntheticViews`, the object QML creates to show the synthetic source: it owns the message
//! list, the mailbox tree, the record and the count, and the source's thread that feeds them.
//!
//! This is a placeholder: it stands where the store's readers will. The four objects are created
//! with it and live as long as it does, so QML reads each through a constant property. Dropping
//! it stops the source's thread and joins it before the four objects go.

use core::fmt;
use core::pin::Pin;
use std::ptr;
#[cfg(feature = "testing")]
use std::sync::Weak;

use cxx::UniquePtr;
use cxx_qt::{CxxQtType as _, Threading as _};

use super::source::{Outlet, Outlets, Source};
use crate::model::aggregate_object::qobject::{AggregateObject, aggregate_new};
use crate::model::mailbox_tree_model::qobject::{MailboxTreeModel, mailbox_tree_new};
use crate::model::message_list_model::qobject::{MessageListModel, message_list_new};
use crate::model::record_object::qobject::{RecordObject, record_new};
use crate::model::{aggregate, mailbox_tree, message_list, record};
use zganda_models::delivery::{DELIVERY_BOUND, delivery};

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: aliases of the objects this crate's other bridges declare, each through the header
    // CXX-Qt generates for its bridge, which defines the class in the global namespace.
    unsafe extern "C++" {
        include!("zganda-shell/src/message_list_model.cxxqt.h");
        /// The message list.
        type MessageListModel = crate::model::message_list_model::qobject::MessageListModel;
        include!("zganda-shell/src/mailbox_tree_model.cxxqt.h");
        /// The mailbox tree.
        type MailboxTreeModel = crate::model::mailbox_tree_model::qobject::MailboxTreeModel;
        include!("zganda-shell/src/record_object.cxxqt.h");
        /// One message's record.
        type RecordObject = crate::model::record_object::qobject::RecordObject;
        include!("zganda-shell/src/aggregate_object.cxxqt.h");
        /// One count.
        type AggregateObject = crate::model::aggregate_object::qobject::AggregateObject;
    }

    extern "RustQt" {
        /// The four views of the synthetic source, seen from QML. Each property points to an
        /// object this one owns, created with it, so the pointer never changes.
        #[qobject]
        #[qml_element]
        #[qproperty(*mut MessageListModel, messages, READ, CONSTANT)]
        #[qproperty(*mut MailboxTreeModel, mailboxes, READ, CONSTANT)]
        #[qproperty(*mut RecordObject, record, READ, CONSTANT)]
        #[qproperty(*mut AggregateObject, count, READ, CONSTANT)]
        type SyntheticViews = super::Views;

        /// Starts the source with a list of `rows` messages and a forest of `mailboxes`
        /// mailboxes, replacing any source started before. A negative number is taken as 0;
        /// `rows` is capped at `MOST_ROWS` and `mailboxes` at `EAGER_MOST`.
        #[qinvokable]
        fn start(self: Pin<&mut SyntheticViews>, rows: i32, mailboxes: i32);

        /// Plays `per_second` changes a second; a number below 1 plays one a second.
        #[qinvokable]
        fn play(self: Pin<&mut SyntheticViews>, per_second: i32);

        /// Stops playing changes; rows asked for are still answered.
        #[qinvokable]
        fn pause(self: Pin<&mut SyntheticViews>);
    }

    // The four objects are created when the object is.
    impl cxx_qt::Initialize for SyntheticViews {}

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `SyntheticViews(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates the views, with no source started, owned by Rust.
        #[must_use]
        #[rust_name = "synthetic_views_new"]
        fn make_unique() -> UniquePtr<SyntheticViews>;
    }

    impl UniquePtr<SyntheticViews> {}
}

/// The four objects, owned.
struct Owned {
    messages: UniquePtr<MessageListModel>,
    mailboxes: UniquePtr<MailboxTreeModel>,
    record: UniquePtr<RecordObject>,
    count: UniquePtr<AggregateObject>,
}

/// The Rust side of `SyntheticViews`. Fields drop in order: the source, whose thread is joined,
/// before the objects it sends to.
pub struct Views {
    /// The source, once started.
    source: Option<Source>,
    /// The objects the properties point to; `None` only before the object is initialised.
    owned: Option<Owned>,
    messages: *mut MessageListModel,
    mailboxes: *mut MailboxTreeModel,
    record: *mut RecordObject,
    count: *mut AggregateObject,
}

impl Default for Views {
    fn default() -> Self {
        Self {
            source: None,
            owned: None,
            messages: ptr::null_mut(),
            mailboxes: ptr::null_mut(),
            record: ptr::null_mut(),
            count: ptr::null_mut(),
        }
    }
}

/// Written by hand, as the objects are shown by whether they exist alone.
impl fmt::Debug for Views {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Views")
            .field("source", &self.source)
            .field("initialised", &self.owned.is_some())
            .finish_non_exhaustive()
    }
}

impl cxx_qt::Initialize for qobject::SyntheticViews {
    /// Creates the four objects and points the properties at them.
    fn initialize(self: Pin<&mut Self>) {
        let owned = Owned {
            messages: message_list_new(),
            mailboxes: mailbox_tree_new(),
            record: record_new(),
            count: aggregate_new(),
        };
        let mut views = self.rust_mut();
        views.messages = owned.messages.as_mut_ptr();
        views.mailboxes = owned.mailboxes.as_mut_ptr();
        views.record = owned.record.as_mut_ptr();
        views.count = owned.count.as_mut_ptr();
        views.owned = Some(owned);
    }
}

/// A pinned reference to the object `pointer` points to.
///
/// # Safety
///
/// `pointer` comes from one of the views' [`Owned`] objects, which live as long as the views, and
/// no other reference to that object is held for the returned reference's life.
const unsafe fn pinned<'object, T>(pointer: *mut T) -> Pin<&'object mut T> {
    // SAFETY: the caller's promise; a Qt object never moves, so pinning it is sound.
    unsafe {
        Pin::new_unchecked(
            pointer
                .as_mut()
                .expect("the views' objects exist once initialised"),
        )
    }
}

impl qobject::SyntheticViews {
    /// Stops any source started before, then starts one with `rows` messages and `mailboxes`
    /// mailboxes and connects the four objects to it. The objects show the source's first state
    /// once this returns.
    ///
    /// The objects are reached through their pointers, with no borrow of the views held: Qt calls
    /// out of each object while it is connected, and QML may read the views' properties then.
    pub fn start(mut self: Pin<&mut Self>, rows: i32, mailboxes: i32) {
        drop(self.as_mut().rust_mut().source.take());
        let (messages, mailbox_tree, record_object, count_object) =
            (self.messages, self.mailboxes, self.record, self.count);
        // SAFETY: each pointer is to an object the views own, and no reference to it is held.
        let (mut list, mut tree, mut shown, mut counted) = unsafe {
            (
                pinned(messages),
                pinned(mailbox_tree),
                pinned(record_object),
                pinned(count_object),
            )
        };
        let (list_out, list_in) = delivery(DELIVERY_BOUND);
        let (tree_out, tree_in) = delivery(DELIVERY_BOUND);
        let (record_out, record_in) = delivery(DELIVERY_BOUND);
        let (count_out, count_in) = delivery(DELIVERY_BOUND);
        let list_thread = list.qt_thread();
        let tree_thread = tree.qt_thread();
        let record_thread = shown.qt_thread();
        let count_thread = counted.qt_thread();
        let outlets = Outlets {
            list: Outlet::new(list_out, Box::new(move || message_list::wake(&list_thread))),
            tree: Outlet::new(tree_out, Box::new(move || mailbox_tree::wake(&tree_thread))),
            record: Outlet::new(record_out, Box::new(move || record::wake(&record_thread))),
            count: Outlet::new(count_out, Box::new(move || aggregate::wake(&count_thread))),
        };
        let (source, requests) = Source::start(
            u32::try_from(rows).unwrap_or(0),
            usize::try_from(mailboxes).unwrap_or(0),
            outlets,
        );
        list.as_mut().connect(list_in, Box::new(requests));
        tree.as_mut().connect(tree_in);
        shown.as_mut().connect(record_in);
        counted.as_mut().connect(count_in);
        self.as_mut().rust_mut().source = Some(source);
    }

    /// Plays `per_second` changes a second, if the source has started.
    pub fn play(self: Pin<&mut Self>, per_second: i32) {
        if let Some(source) = &self.source {
            source.play(u32::try_from(per_second).unwrap_or(0));
        }
    }

    /// Stops playing changes, if the source has started.
    pub fn pause(self: Pin<&mut Self>) {
        if let Some(source) = &self.source {
            source.pause();
        }
    }

    /// The objects the views own.
    #[cfg(feature = "testing")]
    fn owned(&self) -> &Owned {
        self.owned
            .as_ref()
            .expect("the views' objects exist once initialised")
    }

    /// The message list.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn message_list(&self) -> &MessageListModel {
        &self.owned().messages
    }

    /// The mailbox tree.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn mailbox_tree(&self) -> &MailboxTreeModel {
        &self.owned().mailboxes
    }

    /// The record.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn record_object(&self) -> &RecordObject {
        &self.owned().record
    }

    /// The count.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn aggregate_object(&self) -> &AggregateObject {
        &self.owned().count
    }

    /// How many requests for rows the source has taken; 0 before it starts.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn requests_offered(&self) -> u64 {
        self.source.as_ref().map_or(0, Source::requests_offered)
    }

    /// A reference that can be upgraded exactly while the source's thread runs, or `None`
    /// before the source starts.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn source_running(&self) -> Option<Weak<()>> {
        self.source.as_ref().map(Source::running)
    }
}
