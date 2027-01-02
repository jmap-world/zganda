// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Creates the store's directory and files, private to their owner as far as the platform's
//! module makes them, and locks the directory for one store.
//!
//! SQLite would create the file itself with a mode the process's umask decides, and gives its
//! log and shared-memory files the mode of the database file. So the store creates the file
//! first, empty, and SQLite never creates it: an empty file is a new database to SQLite. Who
//! may read a directory or file is set at creation only; a change the user made later is left
//! as it is.

use std::fs::{DirBuilder, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use crate::error::StoreError;

#[cfg(unix)]
#[path = "file/unix.rs"]
mod platform;
#[cfg(windows)]
#[path = "file/windows.rs"]
mod platform;

/// The name of the database file in the store's directory. SQLite adds its log and
/// shared-memory files beside it under this name with `-wal` and `-shm` added.
pub(crate) const FILE_NAME: &str = "zganda.sqlite3";

/// The name of the file whose lock says that a store has the directory open. It holds nothing.
///
/// It is not the database file, whose locks are SQLite's own.
const LOCK_NAME: &str = "zganda.lock";

/// The lock of a store's directory, held for as long as the value lives.
///
/// The system lets it go when the process ends, however it ends, so a file that is left behind
/// locks nothing. The file is never deleted: a store that had opened it just before would then
/// lock a file that no longer has a name, and the next store would lock a new one.
pub(crate) struct DirectoryLock {
    _file: File,
}

impl DirectoryLock {
    /// Locks `directory` for one store. The directory is made when it is missing, and the lock's
    /// file in it, as private as `platform` makes them; nothing else is touched.
    ///
    /// # Errors
    ///
    /// [`StoreError::AlreadyOpen`] when another store holds the lock, in this process or in
    /// another; a database error of code 0 when the file system refuses the file or the lock.
    pub(crate) fn take(directory: &Path) -> Result<Self, StoreError> {
        create_private_directory(directory)?;
        let mut options = OpenOptions::new();
        platform::private_file(&mut options);
        let file = options
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join(LOCK_NAME))
            .map_err(|error| StoreError::of_io(&error))?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(StoreError::AlreadyOpen),
            Err(TryLockError::Error(error)) => Err(StoreError::of_io(&error)),
        }
    }
}

/// Creates `directory`, and any directory above it that is missing, as private as the store's own:
/// on Unix only its owner can read it. One that exists is left as it is.
///
/// # Errors
///
/// A database error of code 0 when the file system refuses a directory.
pub fn create_private_directory(directory: &Path) -> Result<(), StoreError> {
    let mut builder = DirBuilder::new();
    platform::private_directory(&mut builder);
    builder
        .recursive(true)
        .create(directory)
        .map_err(|error| StoreError::of_io(&error))
}

/// Creates `directory`, and any directory above it that is missing, and the empty database file
/// in it, all as private as `platform` makes them. A directory or file that exists is left as it
/// is. Returns the database file's path.
pub(crate) fn create_private(directory: &Path) -> Result<PathBuf, StoreError> {
    create_private_directory(directory)?;
    let path = directory.join(FILE_NAME);
    // `create_new` fails when anything exists at the path, so a file made by another process
    // in the meantime is never truncated.
    let mut options = OpenOptions::new();
    platform::private_file(&mut options);
    match options.write(true).create_new(true).open(&path) {
        Ok(_) => Ok(path),
        // Whatever is there is opened by SQLite, which reports what it is not.
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(path),
        Err(error) => Err(StoreError::of_io(&error)),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;
    use crate::error::DatabaseClass;

    /// The names in `directory`, sorted.
    fn names(directory: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_lock_makes_the_directory_and_one_empty_private_file() {
        let temporary = tempfile::tempdir().unwrap();
        let directory = temporary.path().join("a/b");
        let lock = DirectoryLock::take(&directory).unwrap();
        assert_eq!(
            DirectoryLock::take(&directory).map(drop),
            Err(StoreError::AlreadyOpen),
            "one lock at a time"
        );
        assert_eq!(names(&directory), [LOCK_NAME], "nothing else is made");
        let made = fs::metadata(directory.join(LOCK_NAME)).unwrap();
        assert_eq!(made.permissions().mode() & 0o777, 0o600, "the file's mode");
        assert_eq!(made.len(), 0, "the file holds nothing");
        let around = fs::metadata(&directory).unwrap();
        assert_eq!(
            around.permissions().mode() & 0o777,
            0o700,
            "the directory's"
        );

        drop(lock);
        assert_eq!(names(&directory), [LOCK_NAME], "the file stays");
        assert!(
            DirectoryLock::take(&directory).is_ok(),
            "a file left behind locks nothing"
        );
    }

    #[test]
    fn a_lock_that_cannot_be_made_is_a_failure_of_the_file_system() {
        let temporary = tempfile::tempdir().unwrap();
        fs::create_dir_all(temporary.path().join(LOCK_NAME)).unwrap();
        assert_eq!(
            DirectoryLock::take(temporary.path()).map(drop),
            Err(StoreError::Database {
                class: DatabaseClass::Io,
                code: 0_i32
            }),
            "a directory is in the file's place"
        );
    }
}
