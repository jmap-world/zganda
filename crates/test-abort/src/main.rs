// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `zganda-test-abort <mode>`: panics in one of the places where a panic meets Qt, C++ or a
//! thread of its own, so that the slow group can check that the program dies of `SIGABRT`. It
//! is built with the workspace's profiles, `panic = "abort"` among them, which Cargo ignores for
//! unit tests.
//!
//! The modes: `invokable` (an invokable QML calls panics), `queued` (a closure queued to the GUI
//! thread through CXX-Qt's queue panics), `thread` (a thread this program spawned panics) and
//! `from-cpp` (Rust called from the shim's C++ panics). Exit code 2 is a usage error; exit code 3
//! means the panic was survived; exit code 4 means the probe's QML did not load, so nothing
//! panicked.
//!
//! Only `thread` tells `panic = "abort"` from unwinding: in the other three modes the panic
//! crosses into C++, where cxx's own guard aborts whatever the profile says. Those modes show
//! that every boundary ends in an abort, not that the profile is set.

#![forbid(unsafe_code)]

use std::io::{self, Write as _};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use cxx_qt_lib::{ConnectionType, QByteArray, QCoreApplication, QQmlApplicationEngine, QUrl};
use zganda_test_abort::{ProbeCall, probe_qml};

/// The exit code of a program that survived its panic.
const SURVIVED: u8 = 3;

/// The exit code of a program whose QML did not load, so that the probe never ran.
const QML_FAILED: u8 = 4;

/// Writes one line to standard error; there is no one left to tell if it is closed.
fn report(message: &str) {
    writeln!(io::stderr().lock(), "zganda-test-abort: {message}").unwrap_or_default();
}

/// Loads the probe's QML, which makes `call`, and runs the event loop until the panic ends the
/// program or the exit the QML asks for ends the loop. A document that does not load would ask
/// for none and leave the loop running for ever, so a failed load ends the program at once.
/// Loading from data is synchronous: the failure is signalled before `load_data` returns.
fn through_qml(call: ProbeCall) -> ExitCode {
    let mut application = QCoreApplication::new();
    let mut engine = QQmlApplicationEngine::new();
    let failed = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&failed);
    let _connection = engine.pin_mut().connect_object_creation_failed(
        move |_engine, _url| seen.store(true, Ordering::SeqCst),
        ConnectionType::DirectConnection,
    );
    engine.pin_mut().load_data(
        &QByteArray::from(probe_qml(call).as_str()),
        &QUrl::from("zganda-test-abort.qml"),
    );
    if failed.load(Ordering::SeqCst) {
        report("the probe's QML did not load, so nothing panicked");
        return ExitCode::from(QML_FAILED);
    }
    let code = application.pin_mut().exec();
    report(&format!(
        "the event loop ended with {code}; the panic was survived"
    ));
    ExitCode::from(SURVIVED)
}

/// The body of the thread `on_a_thread` spawns.
fn panic_on_this_thread() {
    panic!("zganda-test-abort: a panic on a thread Rust spawned");
}

/// Spawns a thread that panics and waits for it.
fn on_a_thread() -> ExitCode {
    let joined = thread::spawn(panic_on_this_thread).join();
    report(&format!(
        "the thread ended ({}); the panic was survived",
        if joined.is_err() {
            "panicked"
        } else {
            "returned"
        }
    ));
    ExitCode::from(SURVIVED)
}

/// The function the shim's C++ calls.
fn panic_from_cpp() {
    panic!("zganda-test-abort: a panic in Rust called from the shim's C++");
}

/// Has the shim's C++ call a Rust function that panics.
fn from_cpp() -> ExitCode {
    zganda_shim::call_rust(&zganda_shim::Callback::new(panic_from_cpp));
    report("the call from C++ returned; the panic was survived");
    ExitCode::from(SURVIVED)
}

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("invokable") => through_qml(ProbeCall::Now),
        Some("queued") => through_qml(ProbeCall::Queued),
        Some("thread") => on_a_thread(),
        Some("from-cpp") => from_cpp(),
        _ => {
            report("usage: zganda-test-abort invokable|queued|thread|from-cpp");
            ExitCode::from(2)
        }
    }
}
