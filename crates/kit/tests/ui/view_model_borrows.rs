// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A view model that borrows does not live long enough to leave the core.

use std::marker::PhantomData;

use zganda_kit::{App, Command, Compare};

#[derive(Clone, Debug, PartialEq)]
struct View<'a>(&'a str);

impl Compare for View<'_> {
    type Change = ();

    fn changes(&self, _newer: &Self) -> Vec<()> {
        Vec::new()
    }
}

struct Program<'a>(PhantomData<&'a ()>);

impl<'a> App for Program<'a> {
    type Event = ();
    type Model = ();
    type ViewModel = View<'a>;
    type Effect = ();

    fn update(&self, _event: (), _model: &mut ()) -> Command<(), ()> {
        Command::none()
    }

    fn view(&self, _model: &()) -> View<'a> {
        View("")
    }
}

fn main() {}
