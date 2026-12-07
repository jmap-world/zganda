// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The C++ that Rust cannot write, declared to Rust.
//!
//! Each file under `cpp/` subclasses a Qt class that is not a `QObject`, which CXX-Qt cannot
//! subclass (`docs/REGISTER.md`, "Shim files"). The crate carries no `forbid(unsafe_code)`: the
//! bridge below is an `unsafe extern` block, whose declarations are checked against the C++
//! header only when the generated C++ is compiled.

pub use ffi::{QQmlEngine, install_refusing_factory};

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
    }
}

// This test shows only that the declaration links against the C++ and that the call does not
// crash; the refusal itself is tested from QML through the shell (spec §13).
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_factory_installs_on_a_fresh_engine() {
        let _application = cxx_qt_lib::QCoreApplication::new();
        let mut engine = QQmlEngine::new();
        install_refusing_factory(engine.pin_mut());
    }
}
