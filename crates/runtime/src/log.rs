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
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use file_rotate::compression::Compression;
use file_rotate::suffix::AppendCount;
use file_rotate::{ContentLimit, FileRotate};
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

/// The name of the file that is written. The older file has `.1` added.
const FILE_NAME: &str = "zganda.log";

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
        let mut said = Said::default();
        event.record(&mut said);
        let Said { message, fields } = said;
        self.files.write(&format!(
            "{:.3} {} {} {message}{fields}\n",
            Timestamp::now(),
            metadata.level(),
            metadata.target(),
        ));
    }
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
    /// Adds `line`, in one call so that the lines of two processes do not mix.
    fn write(&self, line: &str) {
        let swapping = self.swapping.lock().expect(POISONED);
        let fits = match *swapping {
            Swapping::NotYet => true,
            Swapping::Allowed => {
                // A line too long for an empty file is dropped before it costs the older lines.
                self.within(0, line)
                    && (self.within(self.held(), line) || {
                        self.swap();
                        self.within(self.held(), line)
                    })
            }
        };
        if fits {
            drop(
                appending()
                    .open(&self.path)
                    .and_then(|mut file| file.write_all(line.as_bytes())),
            );
        }
        drop(swapping);
    }

    /// The bytes the file holds: none when it is missing.
    fn held(&self) -> u64 {
        fs::metadata(&self.path).map_or(0, |file| file.len())
    }

    /// Whether a file that holds `held` bytes stays within its bound with `line` added.
    fn within(&self, held: u64, line: &str) -> bool {
        u64::try_from(line.len())
            .ok()
            .and_then(|added| held.checked_add(added))
            .is_some_and(|size| size <= self.most)
    }

    /// Renames the file to the older one, in place of the one before, and starts a new file. It
    /// does nothing when the directory is not as `file-rotate` expects it.
    ///
    /// The writer of `file-rotate` is made anew each time, as it reads the directory only when it
    /// is made and panics when a file it read of has gone since.
    fn swap(&self) {
        if self.can_be_swapped() {
            let mut files = FileRotate::new(
                &self.path,
                AppendCount::new(1),
                ContentLimit::None,
                Compression::None,
                Some(appending()),
            );
            drop(files.rotate());
        }
    }

    /// Whether `file-rotate` can rename the files without a panic: the file is there, and every
    /// name in the directory that it reads as an older file's is exactly the one it gives a file.
    fn can_be_swapped(&self) -> bool {
        let expected = |entry: io::Result<fs::DirEntry>| {
            entry.is_ok_and(|found| {
                let name = found.file_name();
                let name_text = name.to_string_lossy();
                let Some(suffix) = name_text
                    .strip_prefix(FILE_NAME)
                    .and_then(|rest| rest.strip_prefix('.'))
                else {
                    return true;
                };
                suffix
                    .strip_suffix(".gz")
                    .unwrap_or(suffix)
                    .parse::<usize>()
                    .map_or(true, |number| {
                        number.to_string() == suffix && found.path().is_file()
                    })
            })
        };
        self.path.is_file()
            && self
                .path
                .parent()
                .and_then(|directory| fs::read_dir(directory).ok())
                .is_some_and(|mut entries| entries.all(expected))
    }
}

/// How a log file is opened: for adding at its end, made when it is missing, and then readable by
/// the user alone. `file-rotate` asks for reading too.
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
        let older = log.files.path.with_file_name("zganda.log.1");
        [&log.files.path, &older].map(|path| fs::metadata(path).ok().map(|file| file.len()))
    }

    #[test]
    fn a_file_is_filled_to_its_bound_and_not_past_it() {
        let data = tempfile::tempdir().unwrap();
        let log = open_with_bound(data.path(), 10).unwrap();
        drop(log.layer());
        let write = |line: &str| log.files.write(line);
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
