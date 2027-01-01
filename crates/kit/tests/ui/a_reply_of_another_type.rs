// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A request is answered only with its operation's output.

use zganda_kit::{Operation, Reply, Request, kind};

#[derive(Clone, Debug, PartialEq)]
struct Count;

impl Operation for Count {
    type Kind = kind::Request<u32>;
}

fn answer(request: &Request<Count>) -> Reply {
    request.resolve("text")
}

fn main() {
    let _: fn(&Request<Count>) -> Reply = answer;
}
