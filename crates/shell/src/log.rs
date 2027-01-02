// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Where the program's events go: Qt's message output, so that a terminal shows them in one stream
//! with the messages of Qt and KDE, and the log file.

use cxx_qt_lib::{QMessageLogContext, QString, QtMsgType, qt_message_output};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt as _};
use zganda_runtime::log::{FileLayer, event_text};

/// Sends each event of level `INFO` or above to Qt's message output and, when there is one, to the
/// log file.
///
/// # Panics
///
/// When the process already has its sinks: a program sets them once.
pub fn install(file: Option<FileLayer>) {
    let subscriber = tracing_subscriber::registry().with(QtLayer).with(file);
    tracing::subscriber::set_global_default(subscriber).expect("a program sets its sinks once");
}

/// Hands each event to Qt's message output in the category `zganda`, its level as Qt's type of
/// message.
struct QtLayer;

impl<S: Subscriber> Layer<S> for QtLayer {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let kind = match *event.metadata().level() {
            Level::ERROR => QtMsgType::QtCriticalMsg,
            Level::WARN => QtMsgType::QtWarningMsg,
            Level::INFO => QtMsgType::QtInfoMsg,
            // Anything more verbose is not shown.
            _ => return,
        };
        let context = QMessageLogContext::new(c"", 0, c"", c"zganda");
        qt_message_output(kind, &context, &QString::from(&*event_text(event)));
    }
}
