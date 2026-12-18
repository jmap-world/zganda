// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The mail domain's entities and values. Each module holds one concern and its types are
//! reached through the module's path.

#![forbid(unsafe_code)]

pub mod address;
pub mod change;
pub mod command;
pub mod cursor;
pub mod diff;
pub mod domain_name;
pub mod entity;
pub mod error;
pub mod id;
pub mod keyword;
pub mod kind;
pub mod mailbox_right;
pub mod mailbox_role;
pub mod number;
pub mod parsed;
pub mod private;
pub mod problems;
pub mod server_ref;
pub mod service;
pub mod spoof;
pub mod text;
pub mod time;
pub mod view;
