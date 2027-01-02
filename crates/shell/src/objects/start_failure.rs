// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The code of `ZgandaStartFailure` (declared in `objects::start_failure_object`), and how a failure
//! to start reaches it.

use core::cell::Cell;
use core::pin::Pin;
use std::path::PathBuf;

use cxx_qt::CxxQtType as _;
use cxx_qt_lib::QString;
use zganda_app::StartFailure;

use super::root_object::qobject::StartFailure as Code;
use super::start_failure_object::qobject;
use crate::open;

/// Why the program could not start, and what the user can look at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotStarted {
    /// The code.
    pub failure: StartFailure,
    /// The folder of the log files, if there is one.
    pub log_folder: Option<PathBuf>,
}

thread_local! {
    /// The failure the next object takes. QML creates that object, so it cannot be handed over as
    /// an argument.
    static WAITING: Cell<Option<NotStarted>> = const { Cell::new(None) };
}

/// Leaves `not_started` for the object that QML creates next on this thread, in place of any that
/// none took.
pub fn put(not_started: NotStarted) {
    WAITING.set(Some(not_started));
}

/// The Rust side of `ZgandaStartFailure`.
#[derive(Debug, Default)]
pub struct Failed {
    /// What is shown; `None` only before the object is initialised.
    shown: Option<NotStarted>,
}

impl Failed {
    const fn shown(&self) -> &NotStarted {
        self.shown
            .as_ref()
            .expect("the object has its failure once initialised")
    }
}

impl cxx_qt::Initialize for qobject::ZgandaStartFailure {
    fn initialize(self: Pin<&mut Self>) {
        let waiting = WAITING
            .take()
            .expect("a failure is left before its window's QML is loaded");
        self.rust_mut().shown = Some(waiting);
    }
}

impl qobject::ZgandaStartFailure {
    /// Why the program could not start, as the number of a code of `ZgandaRoot`.
    #[must_use]
    pub fn code(&self) -> i32 {
        code_of(self.shown().failure).repr
    }

    /// The code's name.
    #[must_use]
    pub fn code_name(&self) -> QString {
        QString::from(self.shown().failure.name())
    }

    /// The folder of the log files, empty when there is none.
    #[must_use]
    pub fn log_folder(&self) -> QString {
        open::shown(self.shown().log_folder.as_deref())
    }

    /// Opens the folder of the log files, if there is one.
    pub fn open_log_folder(&self) {
        open::log_folder(self.shown().log_folder.as_deref());
    }
}

/// A failure to start as QML names it.
pub(crate) const fn code_of(failure: StartFailure) -> Code {
    match failure {
        StartFailure::Data => Code::Data,
        StartFailure::AlreadyRunning => Code::AlreadyRunning,
        StartFailure::TooNew => Code::TooNew,
        StartFailure::NotUsable => Code::NotUsable,
        StartFailure::NoDataDirectory => Code::NoDataDirectory,
        StartFailure::Thread => Code::Thread,
    }
}
