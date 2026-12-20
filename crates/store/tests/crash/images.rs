// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Copies of the store's files, taken after each statement its writer runs.
//!
//! A copy is what a process killed at that moment leaves on the disk. The shared-memory file is
//! not copied: SQLite builds it again from the log, as it does after a restart of the machine,
//! so a copy without it tests the harder recovery.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tempfile::TempDir;
use zganda_store::{Opened, Store, StoreError, TestOptions};

/// The name of the database file in a store's directory.
const FILE_NAME: &str = "zganda.sqlite3";

/// The name of the log beside it.
const LOG_NAME: &str = "zganda.sqlite3-wal";

/// The name of the statement that commits a write transaction.
const COMMIT: &str = "Commit";

/// Which of the store's files an image holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Files {
    /// The database file and its log.
    WithLog,
    /// The database file alone, as a copy taken by a program that does not know of the log.
    MainAlone,
}

/// One copy of the store's files.
#[derive(Debug)]
pub(crate) struct Image {
    /// The directory that holds the copy, which `Store::open` can open.
    pub directory: PathBuf,
    /// The position of the statement after which it was taken, counted from the arming.
    pub number: usize,
    /// The name of that statement.
    pub statement: &'static str,
    /// Whether a `COMMIT` had returned since the arming.
    pub committed: bool,
    /// The length of the log in the copy, in octets; zero where there was none.
    pub log: u64,
}

/// What a camera took between an arming and the disarming.
#[derive(Debug)]
pub(crate) struct Film {
    /// The length of the log when the camera was armed, in octets.
    pub log_at_start: u64,
    /// The images, in the order they were taken.
    pub images: Vec<Image>,
}

/// Takes an image of the store in one directory after each statement, while armed.
///
/// Two images in a row with the same files and the same side of the commit open to the same
/// state, so only the first of them is kept. Most statements change neither file: a read never
/// does, and a write stays in the page cache until the cache is full or the transaction commits.
#[derive(Debug, Clone)]
pub(crate) struct Camera {
    roll: Arc<Mutex<Roll>>,
}

#[derive(Debug)]
struct Roll {
    /// The store's directory.
    source: PathBuf,
    /// Where the images are written.
    images: TempDir,
    /// The files taken, while armed.
    armed: Option<Files>,
    committed: bool,
    /// The number of statements seen since the arming.
    seen: usize,
    log_at_start: u64,
    taken: Vec<Image>,
    /// The bytes of the last image kept, and its side of the commit.
    last: Option<(bool, Vec<u8>, Vec<u8>)>,
    /// The number of images taken by this camera, which names each image's directory.
    count: usize,
}

impl Camera {
    /// A camera on the store in `source`, unarmed.
    ///
    /// # Panics
    ///
    /// When no temporary directory can be made for the images.
    #[must_use]
    pub(crate) fn new(source: &Path) -> Self {
        Self {
            roll: Arc::new(Mutex::new(Roll {
                source: source.to_owned(),
                images: tempfile::tempdir().unwrap(),
                armed: None,
                committed: false,
                seen: 0,
                log_at_start: 0,
                taken: Vec::new(),
                last: None,
                count: 0,
            })),
        }
    }

    /// The function the store calls after each statement its writer runs.
    ///
    /// # Panics
    ///
    /// The function panics when a file cannot be read or copied, or when a panic left the
    /// camera's lock poisoned.
    pub(crate) fn observer(&self) -> Box<dyn FnMut(&'static str) + Send> {
        let roll = Arc::clone(&self.roll);
        Box::new(move |statement| roll.lock().unwrap().after(statement))
    }

    /// Starts taking images of `files`, with no commit seen yet.
    ///
    /// # Panics
    ///
    /// When a panic of the observer left the camera's lock poisoned.
    pub(crate) fn arm(&self, files: Files) {
        let mut roll = self.roll.lock().unwrap();
        roll.log_at_start = length(&roll.source.join(LOG_NAME));
        roll.armed = Some(files);
        roll.committed = false;
        roll.seen = 0;
        roll.last = None;
    }

    /// Stops taking images and returns those taken since the arming.
    ///
    /// # Panics
    ///
    /// When a panic of the observer left the camera's lock poisoned.
    #[must_use]
    pub(crate) fn disarm(&self) -> Film {
        let mut roll = self.roll.lock().unwrap();
        roll.armed = None;
        Film {
            log_at_start: roll.log_at_start,
            images: std::mem::take(&mut roll.taken),
        }
    }
}

impl Roll {
    fn after(&mut self, statement: &'static str) {
        let Some(files) = self.armed else {
            return;
        };
        self.seen = self.seen.checked_add(1).unwrap();
        if statement == COMMIT {
            self.committed = true;
        }
        let main = fs::read(self.source.join(FILE_NAME)).unwrap();
        let log = match files {
            Files::WithLog => read_if_present(&self.source.join(LOG_NAME)),
            Files::MainAlone => Vec::new(),
        };
        let same = self
            .last
            .as_ref()
            .is_some_and(|(committed, last_main, last_log)| {
                *committed == self.committed && *last_main == main && *last_log == log
            });
        if same {
            return;
        }
        self.count = self.count.checked_add(1).unwrap();
        let directory = self
            .images
            .path()
            .join("images")
            .join(format!("{}-{statement}", self.count));
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join(FILE_NAME), &main).unwrap();
        if !log.is_empty() {
            fs::write(directory.join(LOG_NAME), &log).unwrap();
        }
        self.taken.push(Image {
            directory,
            number: self.seen,
            statement,
            committed: self.committed,
            log: u64::try_from(log.len()).unwrap(),
        });
        self.last = Some((self.committed, main, log));
    }
}

/// The bytes of the file at `path`, or none when there is no file.
fn read_if_present(path: &Path) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => panic!("reading {}: {error}", path.display()),
    }
}

/// The length of the file at `path`, or zero when there is no file.
fn length(path: &Path) -> u64 {
    fs::metadata(path).map_or(0, |metadata| metadata.len())
}

/// Opens the copy in `directory` as `Store::open` does, recovering its log the same way.
///
/// The store never waits for the disk: an image is read and thrown away, so closing it need not
/// flush, and each flush costs milliseconds that every other test waits for.
///
/// # Errors
///
/// The store's error when the copy does not open.
pub(crate) fn open_copy(directory: &Path) -> Result<(Store, Opened), StoreError> {
    Store::open_observed(
        directory,
        TestOptions {
            skip_flush: true,
            ..TestOptions::default()
        },
    )
}
