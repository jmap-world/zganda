// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The item models QML views read, each a Qt model class written in Rust, and the record and
//! aggregate objects QML binds to.

// Each bridge file sits in `src/` beside the module's other bridges, as CXX-Qt builds a QML
// module only from bridge files in one directory: the type registration names each generated
// header by its file name alone.
#[path = "aggregate.rs"]
pub mod aggregate;
#[path = "mailbox_tree.rs"]
pub mod mailbox_tree;
#[path = "message_list.rs"]
pub mod message_list;
#[path = "record.rs"]
pub mod record;

// Plain Rust that the bridges share, which is not built as a bridge and so may sit here.
pub mod queued;
pub mod replay;
pub mod roles;
pub mod shown_tree;
pub mod tree_roles;
