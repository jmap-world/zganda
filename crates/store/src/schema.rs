// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The schema a new database is made from, and the numbers that mark a file as the store's.

/// The statements that make every table and index of a new database.
///
/// A new file stores this text, and opening a file compares the stored text with it, so a file
/// made from another layout is refused rather than read wrongly.
pub(crate) const SCHEMA: &str = include_str!("schema.sql");

/// The number of the layout `SCHEMA` makes, which a new file stores as its `user_version`.
pub(crate) const SCHEMA_NUMBER: u32 = 1;

/// The application id the store writes into every file it makes: the four ASCII letters
/// `zgnd`. A SQLite file with another id belongs to another program and is refused.
pub(crate) const APPLICATION_ID: i32 = 0x7A67_6E64;
