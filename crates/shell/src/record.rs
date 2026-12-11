// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! `RecordObject`, one message as QML binds to it: whether it exists, and its subject.
//!
//! Each property has the change signal its declaration generates. An arrival writes every
//! property first and only then emits their signals, so that a binding reading both never sees
//! half of an update. Arrivals come from a source on another thread through
//! an [`Inbox`]; the source's [`Deliverer`](zganda_models::delivery::Deliverer) calls [`wake`]
//! to queue a drain. A drain shows only the newest arrival it takes: the older ones would be
//! replaced before anything could paint them.

use core::fmt;
use core::pin::Pin;

use cxx_qt::{CxxQtThread, CxxQtType as _, Threading as _};
use cxx_qt_lib::QString;
use zganda_domain::entity::Message;
use zganda_models::delivery::{DRAIN_SLICE, Drained, Inbox};
use zganda_models::port::RecordArrival;

use crate::model::queued::queue;
use crate::model::roles::subject;

/// The bridge; public because CXX-Qt makes its items `pub` (as in `kde.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: an alias of `cxx-qt-lib`'s own type, declared through its own header.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        /// One message, seen from QML: `present` is false, and `subject` empty, while there is
        /// none. Rust creates it and hands it to QML, so QML cannot create one.
        #[qobject]
        #[qml_element]
        #[qml_uncreatable]
        #[qproperty(bool, present, READ, NOTIFY)]
        #[qproperty(QString, subject, READ, NOTIFY)]
        type RecordObject = super::Record;
    }

    // Drains are queued to the record's own thread from the source's thread.
    impl cxx_qt::Threading for RecordObject {}

    // SAFETY: `cxx-qt-lib/common.h`'s `make_unique` template, instantiated for the default
    // constructor CXX-Qt generates, `RecordObject(QObject *parent = nullptr)`.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates an absent record with no parent, owned by Rust.
        #[must_use]
        #[rust_name = "record_new"]
        fn make_unique() -> UniquePtr<RecordObject>;
    }

    impl UniquePtr<RecordObject> {}
}

/// The Rust side of `RecordObject`: the properties, and where their changes come from.
#[derive(Default)]
pub struct Record {
    /// Whether the message exists: false until the source says it does, and again once it says
    /// the message is gone.
    present: bool,
    /// The message's subject, or empty text while it is absent or has none.
    subject: QString,
    /// What the source sends: the message as it now is, or that it is gone.
    inbox: Option<Inbox<RecordArrival<Message>>>,
}

/// Written by hand so that it never shows the subject, which is private.
impl fmt::Debug for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Record")
            .field("present", &self.present)
            .field("connected", &self.inbox.is_some())
            .finish_non_exhaustive()
    }
}

/// Queues a drain of the record's inbox. The source's deliverer calls it, from the source's
/// thread, when it puts an item in an inbox that had no drain queued.
pub fn wake(thread: &CxxQtThread<qobject::RecordObject>) {
    queue(thread, qobject::RecordObject::drain);
}

impl qobject::RecordObject {
    /// Connects the record to its source: `inbox` brings what the source sends. What arrived
    /// before is shown at once.
    pub fn connect(mut self: Pin<&mut Self>, inbox: Inbox<RecordArrival<Message>>) {
        self.as_mut().rust_mut().inbox = Some(inbox);
        self.drain();
    }

    /// Shows the newest of at most [`DRAIN_SLICE`] arrivals, then queues itself again if more
    /// may wait.
    fn drain(mut self: Pin<&mut Self>) {
        let mut newest = None;
        let drained = self.inbox.as_ref().map_or(Drained::Empty, |inbox| {
            inbox.drain(DRAIN_SLICE, |arrival| newest = Some(arrival))
        });
        if let Some(arrival) = newest {
            self.as_mut().show(&arrival);
        }
        if matches!(drained, Drained::More) {
            queue(&self.qt_thread(), Self::drain);
        }
    }

    /// Writes both properties from `arrival`, then emits the signal of each whose value changed.
    ///
    /// The fields are written directly rather than through the generated setters, which emit at
    /// once: a binding that runs on `presentChanged` and also reads `subject` would otherwise see
    /// the new presence beside the old subject. Only once both are written does either signal go
    /// out, so whichever runs first finds both values new.
    fn show(mut self: Pin<&mut Self>, arrival: &RecordArrival<Message>) {
        let (present, subject) = match arrival {
            RecordArrival::Present(message) => (true, QString::from(subject(message))),
            RecordArrival::Absent => (false, QString::default()),
        };
        let (present_differs, subject_differs) = {
            let mut record = self.as_mut().rust_mut();
            let differs = (record.present != present, record.subject != subject);
            record.present = present;
            record.subject = subject;
            differs
        };
        if present_differs {
            self.as_mut().present_changed();
        }
        if subject_differs {
            self.subject_changed();
        }
    }
}
