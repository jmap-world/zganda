// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The directory that holds the program's data.

use std::path::PathBuf;

use crate::StartError;

/// The name of the program's directory under the system's data directory.
const DIRECTORY_NAME: &str = "zganda";

/// The directory of the program's data: `zganda` under the user's local data directory, which is
/// the local application data, not the roaming one, on Windows. Nothing is created.
///
/// # Errors
///
/// [`StartError::NoDataDirectory`] when the system names no data directory for the user.
pub fn data_directory() -> Result<PathBuf, StartError> {
    under(dirs::data_local_dir())
}

/// The program's directory under `base`, kept apart from the question to the system so that both
/// answers can be tested.
fn under(base: Option<PathBuf>) -> Result<PathBuf, StartError> {
    base.map(|data| data.join(DIRECTORY_NAME))
        .ok_or(StartError::NoDataDirectory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_directory_is_zganda_under_the_base() {
        assert_eq!(
            under(Some("/base".into())).unwrap(),
            PathBuf::from("/base/zganda")
        );
    }

    #[test]
    fn no_base_is_the_typed_error() {
        let error = under(None).unwrap_err();
        assert!(matches!(error, StartError::NoDataDirectory), "{error:?}");
        assert_eq!(error.to_string(), "no data directory could be found");
    }

    /// Only the path is computed: nothing is created or opened.
    #[test]
    fn the_system_names_a_data_directory() {
        let directory = data_directory().unwrap();
        assert!(
            directory.is_absolute() && directory.ends_with(DIRECTORY_NAME),
            "{}",
            directory.display()
        );
    }
}
