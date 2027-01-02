// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `ZgandaAbortProbe`, a QML type that panics when asked to, in the QML module
//! `org.zganda.test.abort`, for the program `zganda-test-abort` alone; nothing of this crate ships.
//!
//! It shows that a panic in an invokable QML calls, and in a closure queued to the GUI thread
//! through CXX-Qt's queue, ends the program with an abort. The crate carries no
//! `forbid(unsafe_code)`, as the shell carries none: its bridge is CXX-Qt's, whose generated
//! code needs `unsafe`.

use core::pin::Pin;

use cxx_qt::Threading as _;
use cxx_qt_lib::QString;

/// The bridge; public because CXX-Qt makes its items `pub` (as in the shell's `object.rs`).
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: an alias of `cxx-qt-lib`'s own type, declared through its own header.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        /// Panics on request, with `message`, which the QML sets; for `zganda-test-abort` only.
        #[qobject]
        #[qml_element]
        #[qproperty(QString, message)]
        type ZgandaAbortProbe = super::AbortProbe;

        /// Panics in the invokable itself.
        #[qinvokable]
        #[cxx_name = "panicNow"]
        fn panic_now(self: &ZgandaAbortProbe);

        /// Queues a closure that panics to this object's thread, and returns.
        #[qinvokable]
        #[cxx_name = "panicQueued"]
        fn panic_queued(self: Pin<&mut ZgandaAbortProbe>);
    }

    impl cxx_qt::Threading for ZgandaAbortProbe {}
}

/// The Rust side of `ZgandaAbortProbe`: the message it panics with.
#[derive(Debug, Default)]
pub struct AbortProbe {
    message: QString,
}

impl qobject::ZgandaAbortProbe {
    /// Panics with the message, as the abort test asks.
    fn panic_now(&self) {
        panic!("{}", self.message());
    }

    /// Queues the panic to the GUI thread. A queue error means the object is gone; the test
    /// program then ends without an abort, which its test reports.
    fn panic_queued(self: Pin<&mut Self>) {
        self.qt_thread()
            .queue(|probe| panic!("{}", probe.message()))
            .unwrap_or_default();
    }
}

/// Which of the probe's invokables the QML of [`probe_qml`] calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeCall {
    /// `panicNow()`: the panic happens in the invokable.
    Now,
    /// `panicQueued()`: the panic happens in the closure it queues.
    Queued,
}

/// A QML document that creates a probe and makes `call` once it is complete.
///
/// Should the program survive the panic, the event loop ends with exit code 3: the engine queues
/// the exit to the thread the probe queues its closure to, so the closure runs first.
///
/// The module `QML` is compiled into the engine. Any other module of Qt, `QtQml` included, is a
/// plugin, which a static build holds only when the program links it, and this one links none.
#[must_use]
pub fn probe_qml(call: ProbeCall) -> String {
    let (invokable, message) = match call {
        ProbeCall::Now => ("panicNow", "a panic in an invokable called from QML"),
        ProbeCall::Queued => (
            "panicQueued",
            "a panic in a closure queued to the GUI thread",
        ),
    };
    format!(
        "import QML\n\
         import org.zganda.test.abort\n\
         QtObject {{\n\
         \x20   property ZgandaAbortProbe probe: ZgandaAbortProbe {{\n\
         \x20       message: \"zganda-test-abort: {message}\"\n\
         \x20   }}\n\
         \x20   Component.onCompleted: {{\n\
         \x20       probe.{invokable}();\n\
         \x20       Qt.exit(3);\n\
         \x20   }}\n\
         }}\n"
    )
}
