// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An operation that gets no reply cannot be asked for one.

use zganda_kit::{Command, Operation, Request, kind};

#[derive(Clone, Debug, PartialEq)]
struct Beep;

impl Operation for Beep {
    type Kind = kind::Notify;
}

struct Effect;

impl From<Request<Beep>> for Effect {
    fn from(_request: Request<Beep>) -> Self {
        Self
    }
}

fn main() {
    let _: Command<Effect, ()> = Command::request(Beep, |_reply: u32| ());
}
