// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Views of rows.

use core::fmt;

use crate::entity::{Mailbox, Message};
use crate::kind::Listed;

/// The rows of one kind of entity that pass a filter, in an order.
///
/// The traits are written by hand: a derive would ask each of them of `K`, which is only a
/// marker, instead of the filter and the sort that are held.
pub struct ListView<K: Listed> {
    filter: K::Filter,
    sort: K::Sort,
}

impl<K: Listed> ListView<K> {
    /// The view of the rows passing `filter`, ordered by `sort`.
    #[must_use]
    pub const fn new(filter: K::Filter, sort: K::Sort) -> Self {
        Self { filter, sort }
    }

    /// The filter the rows pass.
    #[must_use]
    pub const fn filter(&self) -> &K::Filter {
        &self.filter
    }

    /// The order of the rows.
    #[must_use]
    pub const fn sort(&self) -> &K::Sort {
        &self.sort
    }
}

impl<K: Listed> Clone for ListView<K> {
    fn clone(&self) -> Self {
        Self {
            filter: self.filter.clone(),
            sort: self.sort.clone(),
        }
    }
}

impl<K: Listed> PartialEq for ListView<K> {
    fn eq(&self, other: &Self) -> bool {
        self.filter == other.filter && self.sort == other.sort
    }
}

impl<K: Listed> Eq for ListView<K> {}

impl<K: Listed> fmt::Debug for ListView<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListView")
            .field("filter", &self.filter)
            .field("sort", &self.sort)
            .finish()
    }
}

/// A list of rows of one of the kinds that can be listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListDefinition {
    /// A list of mailboxes.
    Mailboxes(ListView<Mailbox>),
    /// A list of messages.
    Messages(ListView<Message>),
}
