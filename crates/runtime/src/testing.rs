// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a test needs beside a runtime: the store's types that open, fill and close a store before
//! the runtime starts, and those that a [`Handle`](crate::Handle)'s testing methods take and give.
//!
//! A front end's tests reach the store through here, so that no front end depends on the store.
//! No shipped program is built with this module.

use zganda_store::Views;
pub use zganda_store::{
    AssignList, Batch, Committed, LAYOUT_NUMBER, Operation, Seq, Stalled, Store, StoreError,
    Synced, Writer, bounds,
};

/// What a handle's testing methods reach a real store through.
#[derive(Clone)]
pub(crate) struct Hooks {
    /// Commits while the runtime runs.
    pub(crate) writer: Writer,
    /// The runtime's own views, to hold and to wait for.
    pub(crate) views: Views,
}
