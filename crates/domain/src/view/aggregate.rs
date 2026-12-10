// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Views of a figure computed over entities.

use super::filter::MessageFilter;

/// A figure computed over entities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AggregateDefinition {
    /// How many messages pass the filter. With a filter that lacks the `Seen` keyword it is the
    /// unread count.
    MessageCount(MessageFilter),
}
