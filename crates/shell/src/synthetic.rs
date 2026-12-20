// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A synthetic source of rows and changes, and the object that holds the four views it feeds.
//!
//! This is a placeholder: it stands where the store's readers will. Its rows are computed from
//! their identifiers and its changes follow a fixed cycle, so that the views can be shown and
//! measured before there is a store to read.

// The bridge file sits in `src/` beside the crate's other bridges, as CXX-Qt builds a QML module
// only from bridge files in one directory.
#[path = "synthetic_views.rs"]
pub mod views;

// Plain Rust, which is not built as a bridge and so may sit here.
pub mod rows;
pub mod source;
