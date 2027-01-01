// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `ZgandaShell`, the QML type that joins the window to the runtime.
//!
//! It serves the placeholder core: a press goes to the core's thread, and each view model the
//! thread hands back is queued to the GUI thread and set on three properties.

use core::pin::Pin;

use cxx_qt::{CxxQtType as _, Threading as _, ThreadingQueueError};
use cxx_qt_lib::QString;
use zganda_app::placeholder::{Event, ViewModel};
use zganda_runtime::{RuntimeHandle, helper_path_beside_current_exe};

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
        /// The placeholder thread, seen from QML: `serviceAnswer` and `helperBytes` are -1 until
        /// answered, and `helperError` is empty unless the helper failed or could not start.
        #[qobject]
        #[qml_element]
        #[qproperty(i32, service_answer, cxx_name = "serviceAnswer")]
        #[qproperty(i64, helper_bytes, cxx_name = "helperBytes")]
        #[qproperty(QString, helper_error, cxx_name = "helperError")]
        type ZgandaShell = super::Shell;

        /// Sends the press to the core's thread; the answers arrive as property changes.
        #[qinvokable]
        fn press(self: &ZgandaShell);
    }

    impl cxx_qt::Threading for ZgandaShell {}
    impl cxx_qt::Initialize for ZgandaShell {}
}

/// The Rust side of `ZgandaShell`.
#[derive(Debug)]
pub struct Shell {
    service_answer: i32,
    helper_bytes: i64,
    helper_error: QString,
    /// The core's thread, once started; dropping it lets the thread end.
    runtime: Option<RuntimeHandle>,
}

impl Default for Shell {
    fn default() -> Self {
        Self {
            service_answer: -1,
            helper_bytes: -1,
            helper_error: QString::default(),
            runtime: None,
        }
    }
}

impl cxx_qt::Initialize for qobject::ZgandaShell {
    /// Starts the core's thread with the helper beside this program. Each view model it hands
    /// back is queued to this object's thread.
    ///
    /// Only [`ThreadingQueueError::ObjectDestroyed`] is ignored: the object is gone, so the view
    /// model has no one to show it. Any other queue error means Qt could not call into a live
    /// object, which would leave the window stale for good without a word, so it stops the
    /// program.
    fn initialize(self: Pin<&mut Self>) {
        let thread = self.qt_thread();
        let started = helper_path_beside_current_exe().and_then(|helper| {
            RuntimeHandle::start(
                helper,
                Box::new(move |view| {
                    thread
                        .queue(move |shell| show(shell, &view))
                        .or_else(|error| {
                            if matches!(error, ThreadingQueueError::ObjectDestroyed) {
                                Ok(())
                            } else {
                                Err(error)
                            }
                        })
                        .expect("a view model can be queued to a live window object");
                }),
            )
        });
        match started {
            Ok(runtime) => self.rust_mut().get_mut().runtime = Some(runtime),
            Err(error) => self.set_helper_error(QString::from(&error.to_string())),
        }
    }
}

impl qobject::ZgandaShell {
    /// Sends [`Event::Pressed`] to the core's thread; does nothing if it could not start, which
    /// `helperError` already says.
    fn press(&self) {
        if let Some(runtime) = &self.rust().runtime {
            runtime.send(Event::Pressed);
        }
    }
}

/// Sets the three properties from a view model; a field not yet answered stays at -1 or empty,
/// and a count beyond the property's range shows as its largest value.
fn show(mut shell: Pin<&mut qobject::ZgandaShell>, view: &ViewModel) {
    let service_answer = view
        .service_answer
        .map_or(-1_i32, |answer| i32::try_from(answer).unwrap_or(i32::MAX));
    let helper_bytes = view
        .helper_bytes
        .map_or(-1_i64, |bytes| i64::try_from(bytes).unwrap_or(i64::MAX));
    let helper_error = view
        .helper_error
        .as_deref()
        .map_or_else(QString::default, QString::from);
    shell.as_mut().set_service_answer(service_answer);
    shell.as_mut().set_helper_bytes(helper_bytes);
    shell.set_helper_error(helper_error);
}
