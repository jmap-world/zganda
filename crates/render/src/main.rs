// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The helper process that will draw HTML mail. It is still a placeholder: it reads its
//! standard input to the end and writes back how many bytes it read, one decimal line. It exits
//! 1, without a panic, when it cannot read its input or write its answer.

#![forbid(unsafe_code)]

use std::io::{self, Read, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    if answer(io::stdin().lock(), io::stdout().lock()).is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Reads `input` to the end and writes the number of bytes read to `output`, one decimal line.
fn answer(mut input: impl Read, mut output: impl Write) -> io::Result<()> {
    let count = io::copy(&mut input, &mut io::sink())?;
    writeln!(output, "{count}")?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_the_byte_count_on_one_line() {
        let mut output = Vec::new();
        answer(&b"zganda"[..], &mut output).unwrap();
        assert_eq!(output, b"6\n");
    }
}
