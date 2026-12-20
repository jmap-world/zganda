// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Delivery driven on one thread by a drawn sequence of sends and drains, against a model that
//! counts the drains queued, as the GUI thread's event loop would hold them.

#[cfg(test)]
mod props {
    use core::cell::Cell;

    use proptest::prelude::*;
    use zganda_models::delivery::{Deliverer, Drained, Inbox, delivery};

    /// One step: the reader offers the next item; the GUI thread runs the drain it has queued,
    /// taking at most the drawn number of items; or it runs that drain while the reader offers
    /// an item for each one taken, as a reader on another thread may.
    #[derive(Debug, Clone, Copy)]
    enum Step {
        Send,
        Drain(usize),
        DrainWhileSending(usize),
    }

    fn steps() -> impl Strategy<Value = Vec<Step>> {
        proptest::collection::vec(
            prop_oneof![
                Just(Step::Send),
                (1_usize..=4).prop_map(Step::Drain),
                (1_usize..=4).prop_map(Step::DrainWhileSending),
            ],
            0..=64,
        )
    }

    /// The GUI thread's side: the inbox, the items it took, and the drains queued for it.
    struct Gui {
        inbox: Inbox<u32>,
        received: Vec<u32>,
        queued: Cell<u32>,
    }

    /// The reader's side: its end of the channel, the items the channel accepted, and the next
    /// item to offer.
    struct Reader {
        deliverer: Deliverer<u32>,
        accepted: Vec<u32>,
        next: u32,
    }

    impl Reader {
        /// Offers the next item, counting a queued drain when the send asks for one.
        fn offer(&mut self, queued: &Cell<u32>) {
            if self.deliverer.try_send(self.next, || queue(queued)).is_ok() {
                self.accepted.push(self.next);
            }
            self.next = self.next.checked_add(1).expect("few steps");
        }
    }

    fn queue(queued: &Cell<u32>) {
        queued.set(queued.get().checked_add(1).expect("few drains"));
    }

    impl Gui {
        /// Runs the queued drain, if there is one, as the event loop would; with `reader`, the
        /// reader offers an item for each one the drain takes.
        fn run(&mut self, most: usize, mut reader: Option<&mut Reader>) {
            if self.queued.get() == 0 {
                return;
            }
            self.queued
                .set(self.queued.get().checked_sub(1).expect("a drain is queued"));
            let Self {
                inbox,
                received,
                queued,
            } = self;
            let outcome = inbox.drain(most, |item| {
                received.push(item);
                if let Some(sending) = reader.as_deref_mut() {
                    sending.offer(queued);
                }
            });
            match outcome {
                Drained::More => queue(queued),
                Drained::Empty => {}
            }
        }
    }

    proptest! {
        #[test]
        fn every_item_arrives_once_in_order_with_at_most_one_drain_queued(
            bound in 1_usize..=4,
            steps in steps(),
        ) {
            let (deliverer, inbox) = delivery::<u32>(bound);
            let mut gui = Gui { inbox, received: Vec::new(), queued: Cell::new(0) };
            let mut reader = Reader { deliverer, accepted: Vec::new(), next: 0 };
            for step in steps {
                match step {
                    Step::Send => reader.offer(&gui.queued),
                    Step::Drain(most) => gui.run(most, None),
                    Step::DrainWhileSending(most) => gui.run(most, Some(&mut reader)),
                }
                prop_assert!(gui.queued.get() <= 1, "more than one drain queued");
                prop_assert!(
                    reader.accepted.starts_with(&gui.received),
                    "the items received are not the first ones accepted, in order",
                );
            }
            while gui.queued.get() > 0 {
                gui.run(1, None);
                prop_assert!(gui.queued.get() <= 1, "more than one drain queued");
            }
            prop_assert_eq!(gui.received, reader.accepted, "an accepted item did not arrive");
        }
    }
}
