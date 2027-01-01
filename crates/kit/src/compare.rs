// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Telling what differs between two view models.

use crate::plain::Plain;

/// A view model that tells what differs between two of its values.
pub trait Compare: Plain {
    /// One thing that differs, with its new value.
    type Change: Plain;

    /// What differs in `newer`, in the order the view model declares its fields.
    fn changes(&self, newer: &Self) -> Vec<Self::Change>;
}
