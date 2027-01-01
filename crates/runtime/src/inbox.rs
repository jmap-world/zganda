// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The inbox of the core's thread: the one channel everything reaches the core through.
//!
//! No sender waits, and no sender takes a lock that another thread may hold, so the GUI thread may
//! send. The receiver therefore never blocks inside the channel: a receiver that does registers
//! with the channel's waker, and each send then takes the waker's lock. It parks instead, and each
//! sender unparks it.
//!
//! The channel has no bound of its own. What each sender puts in it is bounded by what the sender
//! is: a shell by the speed of its user, a performer by the requests that are pending, and a view
//! by its one end.

use zganda_app::Event;
use zganda_kit::Reply;

use crate::sync::mpsc;
use crate::sync::thread::{self, Thread};

/// What the core's thread takes, one at a time, in the order it was put.
#[derive(Debug, PartialEq)]
pub(crate) enum Item {
    /// Something that happened.
    Event(Event),
    /// A performer's reply.
    Reply(Reply),
    /// The word to stop. Nothing behind it is handled.
    Stop,
}

/// An inbox, as the end that makes its senders and the end that takes.
pub(crate) fn open() -> (Unwoken, Receiver) {
    let (items, received) = mpsc::channel();
    (Unwoken { items }, Receiver { items: received })
}

/// The sending end before the thread it wakes is known. It cannot send, so that no item is put
/// that wakes nobody.
#[derive(Debug, Clone)]
pub(crate) struct Unwoken {
    items: mpsc::Sender<Item>,
}

impl Unwoken {
    /// A sender that wakes `core`, the thread that takes.
    pub(crate) fn waking(&self, core: Thread) -> Sender {
        Sender {
            items: self.items.clone(),
            core: Wakes(core),
        }
    }
}

/// Puts items in the inbox.
#[derive(Debug, Clone)]
pub(crate) struct Sender {
    // Fields are dropped in this order: the thread is woken once this end of the channel is gone,
    // so that a parked receiver sees that the last sender went.
    items: mpsc::Sender<Item>,
    core: Wakes,
}

impl Sender {
    /// Puts `item` in the inbox and wakes the thread that takes, without waiting. The item is
    /// dropped when the receiver is gone.
    pub(crate) fn send(&self, item: Item) {
        if self.items.send(item).is_ok() {
            self.core.0.unpark();
        }
    }
}

/// The thread a sender wakes, which it also wakes when it is dropped.
#[derive(Debug, Clone)]
struct Wakes(Thread);

impl Drop for Wakes {
    fn drop(&mut self) {
        self.0.unpark();
    }
}

/// The taking end.
#[derive(Debug)]
pub(crate) struct Receiver {
    items: mpsc::Receiver<Item>,
}

impl Receiver {
    /// The next item, or none once every sender is gone and nothing is left. It parks the calling
    /// thread while there is no item, so only the thread the senders wake may call it.
    pub(crate) fn take(&self) -> Option<Item> {
        loop {
            match self.items.try_recv() {
                Ok(item) => return Some(item),
                // An item put after the look above has set the thread's token, and `park` returns
                // at once. It may also return for no reason, so the inbox is looked at again.
                Err(mpsc::TryRecvError::Empty) => thread::park(),
                Err(mpsc::TryRecvError::Disconnected) => return None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHEDULES: usize = 500;

    /// The inbox of the calling thread.
    fn of_this_thread() -> (Sender, Receiver) {
        let (unwoken, receiver) = open();
        (unwoken.waking(thread::current()), receiver)
    }

    #[test]
    fn items_arrive_in_the_order_sent() {
        shuttle::check_random(
            || {
                let (sender, receiver) = of_this_thread();
                let other = thread::spawn(move || {
                    sender.send(Item::Event(Event::Started));
                    sender.send(Item::Event(Event::WindowRequested));
                    sender.send(Item::Stop);
                });
                assert_eq!(receiver.take(), Some(Item::Event(Event::Started)));
                assert_eq!(receiver.take(), Some(Item::Event(Event::WindowRequested)));
                assert_eq!(receiver.take(), Some(Item::Stop));
                other.join().unwrap();
            },
            SCHEDULES,
        );
    }

    /// The sender outlives the wait, so the send alone can end it.
    #[test]
    fn a_parked_receiver_is_woken_by_a_send() {
        shuttle::check_random(
            || {
                let (unwoken, receiver) = open();
                let taker = thread::spawn(move || receiver.take());
                let sender = unwoken.waking(taker.thread().clone());
                sender.send(Item::Stop);
                assert_eq!(taker.join().unwrap(), Some(Item::Stop));
                drop(sender);
            },
            SCHEDULES,
        );
    }

    #[test]
    fn take_gives_none_once_every_sender_is_gone() {
        shuttle::check_random(
            || {
                let (unwoken, receiver) = open();
                let taker = thread::spawn(move || receiver.take());
                let sender = unwoken.waking(taker.thread().clone());
                drop(unwoken);
                drop(sender.clone());
                drop(sender);
                assert_eq!(taker.join().unwrap(), None);
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_send_to_a_receiver_that_is_gone_is_dropped() {
        shuttle::check_random(
            || {
                let (sender, receiver) = of_this_thread();
                let other = thread::spawn(move || drop(receiver));
                sender.send(Item::Stop);
                other.join().unwrap();
                sender.send(Item::Stop);
            },
            SCHEDULES,
        );
    }
}
