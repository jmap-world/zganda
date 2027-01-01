// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An effect that holds a channel's sender cannot be compared.

use std::sync::mpsc;

use zganda_kit::{App, Command, Compare};

#[derive(Clone, Debug)]
struct Effect(mpsc::Sender<u8>);

#[derive(Clone, Debug, PartialEq)]
struct View;

impl Compare for View {
    type Change = ();

    fn changes(&self, _newer: &Self) -> Vec<()> {
        Vec::new()
    }
}

struct Program;

impl App for Program {
    type Event = ();
    type Model = ();
    type ViewModel = View;
    type Effect = Effect;

    fn update(&self, _event: Self::Event, _model: &mut ()) -> Command<Self::Effect, Self::Event> {
        Command::none()
    }

    fn view(&self, _model: &()) -> Self::ViewModel {
        View
    }
}

fn main() {}
