// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The pure half of the loop.

use crate::command::Command;
use crate::compare::Compare;
use crate::plain::Plain;

/// An application as two functions: one that applies an event, one that shows the model.
pub trait App {
    /// Everything that can happen.
    type Event: Plain;
    /// Session state.
    type Model;
    /// What a shell shows.
    type ViewModel: Compare;
    /// One operation asked for.
    type Effect: Plain;

    /// Applies an event to the model and says what to do next.
    fn update(
        &self,
        event: Self::Event,
        model: &mut Self::Model,
    ) -> Command<Self::Effect, Self::Event>;

    /// What a shell shows for the model.
    fn view(&self, model: &Self::Model) -> Self::ViewModel;
}
