// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The item models QML views read, each a Qt model class written in Rust, and the record and
//! aggregate objects QML binds to.

// The code of each object is a plain module of its own, and its declarations a bridge beside
// it, named for the Qt object it declares.
//
// Each bridge file sits in `src/` beside the module's other bridges, as CXX-Qt builds a QML
// module only from bridge files in one directory: the type registration names each generated
// header by its file name alone.
#[path = "aggregate_object.rs"]
#[expect(
    clippy::shadow_reuse,
    clippy::multiple_inherent_impl,
    clippy::must_use_candidate,
    missing_debug_implementations,
    reason = "these style lints fire in CXX-Qt's expansion of the `changed` signal declaration, \
              not in our code; the file holds declarations only"
)]
pub mod aggregate_object;
#[path = "mailbox_tree_model.rs"]
#[expect(
    clippy::shadow_reuse,
    clippy::multiple_inherent_impl,
    clippy::must_use_candidate,
    missing_debug_implementations,
    reason = "these style lints fire in CXX-Qt's expansion of the `dataChanged` signal \
              declaration, not in our code; the file holds declarations only"
)]
pub mod mailbox_tree_model;
#[path = "message_list_model.rs"]
#[expect(
    clippy::shadow_reuse,
    clippy::multiple_inherent_impl,
    clippy::must_use_candidate,
    missing_debug_implementations,
    reason = "these style lints fire in CXX-Qt's expansion of the `dataChanged` signal \
              declaration, not in our code; the file holds declarations only"
)]
pub mod message_list_model;
#[path = "record_object.rs"]
#[expect(
    clippy::shadow_reuse,
    clippy::multiple_inherent_impl,
    clippy::must_use_candidate,
    missing_debug_implementations,
    reason = "these style lints fire in CXX-Qt's expansion of the `changed` signal declaration, \
              not in our code; the file holds declarations only"
)]
pub mod record_object;

// Plain Rust, which is not built as a bridge and so may sit here.
pub mod aggregate;
pub mod convert;
pub mod mailbox_tree;
pub mod message_list;
pub mod queued;
pub mod record;
pub mod replay;
pub mod roles;
pub mod row;
pub mod shown_tree;
pub mod tree_roles;
