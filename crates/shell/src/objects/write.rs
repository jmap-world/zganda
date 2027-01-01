// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Writing a field so that a signal goes out only for a value that is another.

/// Writes `value` to `field` and returns `true`, unless the field holds an equal value already. The
/// caller emits the property's signal when it returns `true`.
pub(super) fn write_if_differs<T: PartialEq>(field: &mut T, value: T) -> bool {
    let differs = *field != value;
    if differs {
        *field = value;
    }
    differs
}
