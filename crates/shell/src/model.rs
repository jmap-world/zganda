// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The item models QML views read: each a Qt model class written in Rust.

// Each bridge file sits in `src/` beside the module's other bridges, as CXX-Qt builds a QML
// module only from bridge files in one directory: the type registration names each generated
// header by its file name alone.
#[path = "message_list.rs"]
pub mod message_list;

// Plain Rust that the bridges share, which is not built as a bridge and so may sit here.
pub mod replay;
pub mod roles;
