// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The C++ that Rust cannot write, declared to Rust.
//!
//! Each pair of files under `cpp/` subclasses a Qt class that is not a `QObject`, which CXX-Qt
//! cannot subclass, but one: `call_rust.h` and `call_rust.cpp` call a Rust function from C++,
//! for `zganda-test-abort` alone. The crate carries no `forbid(unsafe_code)`: the bridge below
//! is an `unsafe extern` block, whose declarations are checked against the C++ headers only
//! when the generated C++ is compiled.

pub use ffi::{QQmlEngine, call_rust, install_refusing_factory};

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qqmlengine.h");
        /// The QML engine, as `cxx-qt-lib` binds it.
        type QQmlEngine = cxx_qt_lib::QQmlEngine;

        include!("zganda-shim/cpp/refusing_factory.h");
        /// Makes the engine refuse every network request: each one answers at once with
        /// `QNetworkReply::ProtocolUnknownError`, and nothing is sent.
        ///
        /// Call it before the engine loads any QML; the engine creates its network managers on
        /// first use.
        // Safe to call: it only sets the engine's factory pointer, which Qt guards with a mutex
        // of its own (Qt 6.12's type loader), and the factory is a static that outlives every
        // engine.
        #[cxx_name = "zganda_install_refusing_factory"]
        fn install_refusing_factory(engine: Pin<&mut QQmlEngine>);

        include!("zganda-shim/cpp/call_rust.h");
        /// Runs `callback` once, from C++. It exists only for `zganda-test-abort`, to show what
        /// a panic does in Rust called from the shim's C++; nothing else may call it.
        // Safe to call: the C++ only runs the callback it is given, once, on this thread.
        #[cxx_name = "zganda_call_rust"]
        fn call_rust(callback: &Callback);
    }

    extern "Rust" {
        /// A Rust function for the shim's C++ to call.
        type Callback;

        /// Calls the function the callback holds.
        fn run(self: &Callback);
    }
}

/// A Rust function for the shim's C++ to call, through [`call_rust`]. C++ receives an opaque
/// type with one method, not a function pointer.
#[derive(Debug)]
pub struct Callback {
    /// The function `run` calls.
    function: fn(),
}

impl Callback {
    /// A callback that calls `function`.
    #[must_use]
    pub const fn new(function: fn()) -> Self {
        Self { function }
    }

    /// Calls the function; the shim's C++ calls this.
    fn run(&self) {
        (self.function)();
    }
}

// The first test shows only that the declaration links against the C++ and that the call does
// not crash; the refusal itself is tested from QML through the shell. A panic in the function
// `call_rust` calls is tested by `zganda-test-abort`, in the slow group: unit tests are built to
// unwind, so they cannot show the abort.
#[cfg(test)]
mod tests {
    use core::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    /// How many times `count` has run; each test runs in a process of its own (nextest).
    static CALLS: AtomicU32 = AtomicU32::new(0);

    fn count() {
        let _: u32 = CALLS.fetch_add(1, Ordering::SeqCst);
    }

    #[test]
    fn cpp_calls_the_rust_function_once() {
        call_rust(&Callback::new(count));
        assert_eq!(CALLS.load(Ordering::SeqCst), 1, "calls seen");
    }

    #[test]
    fn the_factory_installs_on_a_fresh_engine() {
        let _application = cxx_qt_lib::QCoreApplication::new();
        let mut engine = QQmlEngine::new();
        install_refusing_factory(engine.pin_mut());
    }
}
