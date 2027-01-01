// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! On Unix the store's directory and files are made with modes that let only their owner read
//! them.

use std::fs::{DirBuilder, OpenOptions};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};

/// Makes the directories that `builder` creates owner-only, with mode 0700.
pub(super) fn private_directory(builder: &mut DirBuilder) {
    let _: &mut DirBuilder = builder.mode(0o700);
}

/// Makes a file that `options` creates owner-only, with mode 0600.
pub(super) fn private_file(options: &mut OpenOptions) {
    let _: &mut OpenOptions = options.mode(0o600);
}
