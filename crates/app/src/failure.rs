// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The codes of what can fail, as closed sets. A shell owns the words.

/// Why a request was not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestFailure {
    /// The store could not answer.
    Store,
}

/// Why a view shows nothing new.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewFailure {
    /// The view would hold more rows than a view of its kind may.
    TooManyRows,
    /// The open views that are lists would together hold more rows than is allowed.
    TooManyHeld,
    /// The view was not opened, as the most views are open already.
    TooManyViews,
    /// The store failed while the view was read or kept current.
    Store,
    /// The view was not opened, as the store is closed.
    Closed,
}
