// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Feeds arbitrary bytes to the reader of a keyword sent by a server. The check itself lives in
//! `zganda_domain::keyword::fuzz_one`, so that the replay of the corpus checks the same law.

#![no_main]

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| zganda_domain::keyword::fuzz_one(bytes));
