// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Generated mail written to a directory for a script to load into a real server.
//!
//! Each message is a file `NNNNNNN.eml`, and `records.jsonl` has one line per message, in index
//! order, with what a server's view of the message must agree with: its mailbox, keywords, date
//! and size.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write as _};
use std::ops::Range;
use std::path::Path;

use serde::Serialize;
use zganda_mailgen::{Corpus, Mix, Record};

use crate::oracle;

/// The name of the file of record lines.
const RECORDS: &str = "records.jsonl";

/// A record line: the fields of a message a server can be asked about.
#[derive(Serialize)]
struct Line {
    index: u64,
    file: String,
    mailbox: &'static str,
    keywords: Vec<&'static str>,
    date: i64,
    size: u64,
}

impl Line {
    fn of(record: &Record) -> Self {
        Self {
            index: record.index,
            file: format!("{:07}.eml", record.index),
            mailbox: record.mailbox.as_str(),
            keywords: record
                .keywords
                .iter()
                .map(|keyword| keyword.as_str())
                .collect(),
            date: record.date,
            size: record.size,
        }
    }
}

/// Writes messages `indices` of the corpus of `seed` into `dir`, made when missing, and one line
/// per message into `dir/records.jsonl`.
///
/// # Errors
///
/// A file cannot be written, or the range reaches beyond the seven digits a file name holds.
pub fn write(dir: &Path, seed: u64, indices: Range<u64>) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let records = oracle::write(dir, &Corpus::new(seed, Mix::default()), indices)?;
    let mut out = BufWriter::new(File::create(dir.join(RECORDS))?);
    for record in &records {
        serde_json::to_writer(&mut out, &Line::of(record))?;
        out.write_all(b"\n")?;
    }
    out.flush()
}
