// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The log file: the program's own events, one line each, in a file only the user can read.
//!
//! A line is handed to the system before the event that made it returns, so a program that aborts
//! loses none. Nothing here fails aloud: a line that cannot be written is dropped, because a
//! program that cannot write its log still does its work.

use core::fmt::{self, Write as _};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, Layer};
use zganda_store::create_private_directory;

/// The most bytes the log file holds before it becomes the older one. Faults are rare, so the two
/// files hold months of them, and both fit in an attachment.
pub const ROTATE_BYTES: u64 = 1024 * 1024;

/// The name of the log's directory in the data directory.
const DIRECTORY_NAME: &str = "log";

/// The name of the file that is written.
const FILE_NAME: &str = "zganda.log";

/// The name of the older file.
const OLDER_NAME: &str = "zganda.log.1";

/// The directory of the log files of the program whose data is in `data`. Nothing is created.
#[must_use]
pub fn directory(data: &Path) -> PathBuf {
    data.join(DIRECTORY_NAME)
}

/// Opens the log of the program whose data is in `data`, making both directories and the file when
/// they are missing. There is no log when one of them cannot be made or the file not be written.
#[must_use]
pub fn open(data: &Path) -> Option<Log> {
    open_bounded(data, ROTATE_BYTES)
}

/// As [`open`], with `most` bytes in place of [`ROTATE_BYTES`].
#[cfg(feature = "testing")]
#[must_use]
pub fn open_with_bound(data: &Path, most: u64) -> Option<Log> {
    open_bounded(data, most)
}

fn open_bounded(data: &Path, most: u64) -> Option<Log> {
    let directory = directory(data);
    // The data directory is made first and by the store's function, so that it is private however
    // the two are made.
    create_private_directory(data).ok()?;
    create_private_directory(&directory).ok()?;
    let path = directory.join(FILE_NAME);
    drop(appending().open(&path).ok()?);
    Some(Log {
        files: Arc::new(Files {
            older: directory.join(OLDER_NAME),
            path,
            most,
            swapping: Mutex::new(Swapping::NotYet),
        }),
    })
}

/// The program's log file.
#[derive(Debug)]
pub struct Log {
    files: Arc<Files>,
}

impl Log {
    /// The layer that writes the program's events to the file.
    #[must_use]
    pub fn layer(&self) -> FileLayer {
        FileLayer {
            files: Arc::clone(&self.files),
        }
    }

    /// Lets the file become the older one when it is full. Until then lines are only added.
    ///
    /// It is called once this process is known to be the only one that uses the data, so that a
    /// second one never swaps the files of the first.
    ///
    /// # Panics
    ///
    /// When a thread panicked while it wrote a line, which ends the process before this point
    /// under `panic = "abort"`; only a test build, which unwinds, gets here.
    pub fn rotate(&self) {
        *self.files.swapping.lock().expect(POISONED) = Swapping::Allowed;
    }
}

/// Writes each event of level `INFO` or above to the log file.
#[derive(Debug)]
pub struct FileLayer {
    files: Arc<Files>,
}

impl<S: Subscriber> Layer<S> for FileLayer {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let metadata = event.metadata();
        // A more verbose level is the greater one.
        if *metadata.level() > Level::INFO {
            return;
        }
        // The level and the target are names written in the program, which need no escaping.
        let line = format!(
            "{:.3} {} {} {}\n",
            Timestamp::now(),
            metadata.level(),
            metadata.target(),
            event_text(event),
        );
        self.files.write(&line);
    }
}

/// What `event` says on one line: its message, then each field as `key=value`.
#[must_use]
pub fn event_text(event: &Event<'_>) -> String {
    let mut said = Said::default();
    event.record(&mut said);
    let Said { message, fields } = said;
    one_line(&format!("{message}{fields}"))
}

/// `text` with each control character escaped, so that no value can end a line, begin one that
/// looks like another event, or control the terminal the log is read in.
fn one_line(text: &str) -> String {
    let mut line = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_control() {
            line.extend(character.escape_default());
        } else {
            line.push(character);
        }
    }
    line
}

/// What an event says, as text.
#[derive(Default)]
struct Said {
    message: String,
    /// Each field with a space before it.
    fields: String,
}

impl Visit for Said {
    /// A text field is a name written in the program, which needs no quotes.
    fn record_str(&mut self, field: &Field, value: &str) {
        add(&mut self.fields, format_args!(" {field}={value}"));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        let shown = Shown(value);
        if field.name() == "message" {
            add(&mut self.message, format_args!("{shown}"));
        } else {
            add(&mut self.fields, format_args!(" {field}={shown}"));
        }
    }
}

/// Adds `written` to `text`. That fails only when a value's own `Debug` does, and the rest of the
/// line is still worth keeping.
fn add(text: &mut String, written: fmt::Arguments<'_>) {
    if text.write_fmt(written).is_err() {
        text.push_str("<unprintable>");
    }
}

/// A field's value as its `Debug` form, the one form `tracing` gives a layer.
struct Shown<'a>(&'a dyn fmt::Debug);

impl fmt::Display for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Why the lock is never poisoned.
const POISONED: &str = "nothing panics while it holds the lock of the log's files";

/// The file that is written, and the older one beside it.
///
/// The file is opened for each line, which is cheap beside how rare a line is. The user may delete
/// it while the program runs, and the next line then starts a new one.
///
/// The lock is the standard library's, also in the unit tests, whose threads are `shuttle`'s: an
/// event comes from any thread of the process, and no thread waits for another while it holds it.
#[derive(Debug)]
struct Files {
    path: PathBuf,
    /// What the full file is renamed to.
    older: PathBuf,
    /// The most bytes each file holds.
    most: u64,
    /// Held while a line is written, so that no line goes to a file that is being renamed.
    swapping: Mutex<Swapping>,
}

/// Whether the full file may become the older one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Swapping {
    NotYet,
    Allowed,
}

impl Files {
    /// Adds `line`, which is dropped when it cannot be written: nothing could be told of it.
    fn write(&self, line: &str) {
        let swapping = self.swapping.lock().expect(POISONED);
        drop(self.add(line, *swapping));
        drop(swapping);
    }

    /// Adds `line`, in one call so that the lines of two processes do not mix. A line that would
    /// pass the bound goes to a new file, where files may be swapped.
    fn add(&self, line: &str, swapping: Swapping) -> io::Result<()> {
        let mut file = appending().open(&self.path)?;
        let held = file.metadata()?.len();
        // A write that failed, as on a full disk, can leave the beginning of a line.
        let whole = if ends_a_line(&mut file, held)? {
            line.to_owned()
        } else {
            format!("\n{line}")
        };
        let full = match swapping {
            Swapping::NotYet => false,
            Swapping::Allowed => !self.within(held, &whole),
        };
        if !full {
            return file.write_all(whole.as_bytes());
        }
        drop(file);
        // A line too long for an empty file is dropped before it costs the older lines.
        if self.within(0, line) {
            self.swap()?;
            appending().open(&self.path)?.write_all(line.as_bytes())?;
        }
        Ok(())
    }

    /// Whether a file that holds `held` bytes stays within its bound with `line` added.
    fn within(&self, held: u64, line: &str) -> bool {
        u64::try_from(line.len())
            .ok()
            .and_then(|added| held.checked_add(added))
            .is_some_and(|size| size <= self.most)
    }

    /// Renames the file to the older one, in place of the one before. When that fails, as when a
    /// directory has the older file's name, the file is emptied: the new lines are worth more than
    /// the old ones.
    fn swap(&self) -> io::Result<()> {
        fs::rename(&self.path, &self.older).or_else(|_refused| {
            OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&self.path)
                .map(drop)
        })
    }
}

/// Whether `file`, which holds `held` bytes, is empty or ends with a line feed.
fn ends_a_line(file: &mut File, held: u64) -> io::Result<bool> {
    let Some(last) = held.checked_sub(1) else {
        return Ok(true);
    };
    let mut byte = [0_u8];
    let _: u64 = file.seek(SeekFrom::Start(last))?;
    file.read_exact(&mut byte)?;
    Ok(byte == *b"\n")
}

/// How a log file is opened: for adding at its end, made when it is missing, and then readable by
/// the user alone. It is read too, for how it ends.
fn appending() -> OpenOptions {
    let mut options = OpenOptions::new();
    let _: &mut OpenOptions = options.read(true).append(true).create(true);
    private(&mut options);
    options
}

/// Makes a file that `options` creates owner-only, with mode 0600.
#[cfg(unix)]
fn private(options: &mut OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt as _;

    let _: &mut OpenOptions = options.mode(0o600);
}

/// Leaves `options` as they are: on Windows a new file inherits the access list of its directory.
#[cfg(windows)]
const fn private(_options: &mut OpenOptions) {}

#[cfg(test)]
#[cfg(feature = "testing")]
mod tests {
    use super::*;

    /// The lengths of the two files, where each is there.
    fn lengths(log: &Log) -> [Option<u64>; 2] {
        [&log.files.path, &log.files.older]
            .map(|path| fs::metadata(path).ok().map(|file| file.len()))
    }

    #[test]
    fn a_file_is_filled_to_its_bound_and_not_past_it() {
        let data = tempfile::tempdir().unwrap();
        let log = open_with_bound(data.path(), 10).unwrap();
        let layer = log.layer();
        let write = |line: &str| layer.files.write(line);
        assert_eq!(lengths(&log), [Some(0), None]);
        log.rotate();
        write("1234\n");
        write("6789\n");
        assert_eq!(lengths(&log), [Some(10), None], "filled to the last byte");
        write("\n");
        assert_eq!(lengths(&log), [Some(1), Some(10)], "one byte more");
        write("a line longer than a file may be\n");
        assert_eq!(
            lengths(&log),
            [Some(1), Some(10)],
            "a line that fits nowhere"
        );
    }

    #[test]
    fn the_program_s_log_is_beside_its_data() {
        let data = tempfile::tempdir().unwrap();
        let log = open(data.path()).unwrap();
        assert_eq!(log.files.path, directory(data.path()).join("zganda.log"));
        assert_eq!(log.files.most, ROTATE_BYTES);
    }
}
