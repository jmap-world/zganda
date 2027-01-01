// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The command line: the second front end. It sends the press through the same runtime handle
//! as the window and prints the two fields. It links no Qt.

#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use zganda_app::placeholder::{Event, ViewModel};
use zganda_runtime::{RuntimeHandle, helper_path_beside_current_exe};

/// How long the command line waits for both answers. The placeholder's exchange takes
/// milliseconds; a helper that has not answered in thirty seconds is taken to hang, and the
/// command line reports it rather than waiting for ever.
const ANSWER_BOUND: Duration = Duration::from_secs(30);

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // Nothing is left to do if standard error is closed too.
            writeln!(io::stderr().lock(), "zganda-cli: {message}").unwrap_or_default();
            ExitCode::FAILURE
        }
    }
}

/// Presses once, waits for the answer and prints it; every failure is one line of text.
fn run() -> Result<(), String> {
    let helper = helper_path_beside_current_exe().map_err(|error| error.to_string())?;
    let (changes, views) = mpsc::channel();
    let runtime = RuntimeHandle::start(
        helper,
        // Once this program has stopped listening, a later view model has no reader.
        Box::new(move |view| changes.send(view).unwrap_or_default()),
    )
    .map_err(|error| error.to_string())?;
    runtime.send(Event::Pressed);
    // Without an answer the runtime is not stopped: its thread may be waiting on a hung helper,
    // and joining it would hang this program too. Leaving `run` drops the handle, and the
    // thread ends with the process.
    let answer = wait_for_answer(&views, ANSWER_BOUND)?;
    runtime.stop();
    write_answer(io::stdout().lock(), &answer)
        .map_err(|error| format!("could not write the answer: {error}"))
}

/// Waits up to `bound` for a view model with both fields set or the helper's error.
fn wait_for_answer(views: &Receiver<ViewModel>, bound: Duration) -> Result<ViewModel, String> {
    let began = Instant::now();
    loop {
        match views.recv_timeout(bound.saturating_sub(began.elapsed())) {
            Ok(view) => {
                if view.helper_error.is_some()
                    || (view.service_answer.is_some() && view.helper_bytes.is_some())
                {
                    return Ok(view);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                return Err(format!("no answer within {} s", bound.as_secs()));
            }
            Err(RecvTimeoutError::Disconnected) => {
                return Err("the core's thread ended without an answer".to_owned());
            }
        }
    }
}

/// Writes the fields that are set, one `name=value` line each.
fn write_answer(mut output: impl Write, answer: &ViewModel) -> io::Result<()> {
    if let Some(number) = answer.service_answer {
        writeln!(output, "service_answer={number}")?;
    }
    if let Some(bytes) = answer.helper_bytes {
        writeln!(output, "helper_bytes={bytes}")?;
    }
    if let Some(error) = &answer.helper_error {
        writeln!(output, "helper_error={error}")?;
    }
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answered(helper_bytes: Option<u64>) -> ViewModel {
        ViewModel {
            service_answer: Some(42),
            helper_bytes,
            helper_error: None,
        }
    }

    #[test]
    fn the_wait_ends_at_the_first_full_answer() {
        let (sender, views) = mpsc::channel();
        sender.send(answered(None)).unwrap();
        sender.send(answered(Some(6))).unwrap();
        assert_eq!(
            wait_for_answer(&views, Duration::ZERO),
            Ok(answered(Some(6)))
        );
    }

    #[test]
    fn the_wait_is_bounded() {
        // A zero bound times out at once on an empty channel; no real time passes.
        let (sender, views) = mpsc::channel();
        sender.send(answered(None)).unwrap();
        assert_eq!(
            wait_for_answer(&views, Duration::ZERO),
            Err("no answer within 0 s".to_owned())
        );
        drop(sender);
        assert_eq!(
            wait_for_answer(&views, Duration::ZERO),
            Err("the core's thread ended without an answer".to_owned())
        );
    }

    #[test]
    fn each_field_that_is_set_is_one_line() {
        let mut output = Vec::new();
        let answer = ViewModel {
            service_answer: Some(42),
            helper_bytes: None,
            helper_error: Some("the helper failed: exit status: 3".to_owned()),
        };
        write_answer(&mut output, &answer).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "service_answer=42\nhelper_error=the helper failed: exit status: 3\n"
        );
    }
}
