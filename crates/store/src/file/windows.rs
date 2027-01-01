// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! On Windows the store sets no access list of its own: what it creates inherits the list of the
//! directory above. Under the user's local application data, that list admits the user, the
//! system and administrators.

use std::fs::{DirBuilder, OpenOptions};

/// Leaves `builder` as it is: a new directory inherits its access list.
pub(super) const fn private_directory(_builder: &mut DirBuilder) {}

/// Leaves `options` as they are: a new file inherits its access list.
pub(super) const fn private_file(_options: &mut OpenOptions) {}
