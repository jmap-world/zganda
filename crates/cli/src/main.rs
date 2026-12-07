// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The command line: the second front end. It sends the press through the same runtime handle
//! as the window and prints the two fields. It links no Qt.

#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::mpsc;

use zganda_app::{Event, ViewModel};
use zganda_runtime::{RuntimeHandle, helper_path_beside_current_exe};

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
    let answer = views.iter().find(|view: &ViewModel| {
        view.helper_error.is_some()
            || (view.service_answer.is_some() && view.helper_bytes.is_some())
    });
    runtime.stop();
    let answer = answer.ok_or("the core's thread ended without an answer")?;
    write_answer(io::stdout().lock(), &answer)
        .map_err(|error| format!("could not write the answer: {error}"))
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
