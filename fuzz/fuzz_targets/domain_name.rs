// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Feeds arbitrary bytes to the reader of a domain name sent by a server. The check itself lives
//! in `zganda_domain::domain_name::fuzz_one`, so that the replay of the corpus checks the same
//! law.

#![no_main]

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| zganda_domain::domain_name::fuzz_one(bytes));
