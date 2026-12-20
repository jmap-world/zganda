// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The port a view sends through.

use crate::views::sent::ViewFault;

/// Where a view sends. It is called on the views thread, so it must not wait. A sink whose
/// consumer is gone takes what it is offered and drops it: the view ends when its owner closes
/// it.
///
/// A sink must not own the [`Store`](crate::Store). It is dropped on the views thread, and the last
/// owner of a store waits for that thread to end: the thread would wait for itself.
pub trait Sink<T>: Send {
    /// Takes `item` without waiting.
    ///
    /// # Errors
    ///
    /// Gives `item` back when the sink has no room for it now. The view offers it again later.
    fn offer(&mut self, item: T) -> Result<(), T>;

    /// Told once, and last, that the view ended with `fault`. Nothing is offered after it.
    fn ended(&mut self, fault: ViewFault);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Holds at most `room` items and keeps the fault it was told.
    struct Bounded {
        room: usize,
        held: Vec<u8>,
        fault: Option<ViewFault>,
    }

    impl Sink<u8> for Bounded {
        fn offer(&mut self, item: u8) -> Result<(), u8> {
            if self.held.len() < self.room {
                self.held.push(item);
                Ok(())
            } else {
                Err(item)
            }
        }

        fn ended(&mut self, fault: ViewFault) {
            self.fault = Some(fault);
        }
    }

    #[test]
    fn a_sink_with_no_room_gives_the_item_back_and_is_told_the_end() {
        let mut sink = Bounded {
            room: 1,
            held: Vec::new(),
            fault: None,
        };
        let port: &mut dyn Sink<u8> = &mut sink;
        assert_eq!(port.offer(1), Ok(()), "room for one");
        assert_eq!(port.offer(2), Err(2), "no room: the item comes back");
        port.ended(ViewFault::Store);
        assert_eq!(sink.held, [1], "only the first was taken");
        assert_eq!(sink.fault, Some(ViewFault::Store), "told how it ended");
    }
}
