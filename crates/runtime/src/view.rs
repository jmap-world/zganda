// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What an open view sends to a shell, and where it sends it.
//!
//! The types are the store's, handed on under this crate's name, so that a shell does not depend
//! on the store.

use zganda_domain::entity::Message;

pub use zganda_store::{EagerSent, Fetched, ListSent, RecordSent, RowFault};

/// The messages whose rows a shell asks for at once.
pub type RowIds = zganda_store::IdList<Message>;

/// Where one view's items go in a shell.
///
/// It is called on a thread of the store, so it must not wait. An outlet whose consumer is gone
/// takes what it is offered and drops it: the view ends when the core closes it. An outlet must
/// not own the [`Runtime`](crate::Runtime), whose end waits for the thread that drops the outlet.
/// An outlet may be offered items after its shell was dropped, until the store closes.
pub trait Outlet<T>: Send {
    /// Takes `item` without waiting.
    ///
    /// # Errors
    ///
    /// Gives `item` back when there is no room for it now. The view offers it again later.
    fn offer(&mut self, item: T) -> Result<(), T>;
}

/// An outlet that takes everything and keeps nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct Discard;

impl<T> Outlet<T> for Discard {
    fn offer(&mut self, _item: T) -> Result<(), T> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_discard_takes_everything() {
        let mut discard = Discard;
        let outlet: &mut dyn Outlet<u8> = &mut discard;
        assert_eq!(outlet.offer(1), Ok(()));
        assert_eq!(outlet.offer(2), Ok(()));
    }
}
