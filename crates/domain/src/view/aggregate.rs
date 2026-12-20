// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Views of a figure computed over entities.

use super::filter::MessageFilter;

/// A figure computed over entities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AggregateDefinition {
    /// How many messages pass the filter. With a filter that lacks the `Seen` keyword it is the
    /// unread count.
    MessageCount(MessageFilter),
}
