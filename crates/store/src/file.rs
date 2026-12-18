// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Creates the database's directory and file with modes that let only their owner read them.
//!
//! SQLite would create the file itself with a mode the process's umask decides, and gives its
//! log and shared-memory files the mode of the database file. So the store creates the file
//! first, empty and with mode 0600, and SQLite never creates it: an empty file is a new
//! database to SQLite. Modes are set at creation only; a mode the user changed later is left
//! as it is.

use std::fs::{DirBuilder, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};

use crate::error::StoreError;

/// The name of the database file in the store's directory. SQLite adds its log and
/// shared-memory files beside it under this name with `-wal` and `-shm` added.
pub(crate) const FILE_NAME: &str = "zganda.sqlite3";

/// Creates `directory`, and any directory above it that is missing, with mode 0700, and the
/// empty database file in it with mode 0600. A directory or file that exists is left as it is.
/// Returns the database file's path.
pub(crate) fn create_private(directory: &Path) -> Result<PathBuf, StoreError> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(directory)
        .map_err(|error| StoreError::of_io(&error))?;
    let path = directory.join(FILE_NAME);
    // `create_new` fails when anything exists at the path, so a file made by another process
    // in the meantime is never truncated.
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
    {
        Ok(_) => Ok(path),
        // Whatever is there is opened by SQLite, which reports what it is not.
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(path),
        Err(error) => Err(StoreError::of_io(&error)),
    }
}
