// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Delivery driven on one thread by a drawn sequence of sends and drains, against a model that
//! counts the drains queued, as the GUI thread's event loop would hold them.

#[cfg(test)]
mod props {
    use core::cell::Cell;

    use proptest::prelude::*;
    use zganda_models::delivery::{Drained, Inbox, delivery};

    /// One step: the reader offers the next item, or the GUI thread runs the drain it has queued,
    /// taking at most the drawn number of items.
    #[derive(Debug, Clone, Copy)]
    enum Step {
        Send,
        Drain(usize),
    }

    fn steps() -> impl Strategy<Value = Vec<Step>> {
        proptest::collection::vec(
            prop_oneof![Just(Step::Send), (1_usize..=4).prop_map(Step::Drain)],
            0..=64,
        )
    }

    /// The GUI thread's side: the inbox, the items it took, and the drains queued for it.
    struct Gui {
        inbox: Inbox<u32>,
        received: Vec<u32>,
        queued: Cell<u32>,
    }

    impl Gui {
        fn queue(&self) {
            self.queued
                .set(self.queued.get().checked_add(1).expect("few drains"));
        }

        /// Runs the queued drain, if there is one, as the event loop would.
        fn run(&mut self, most: usize) {
            if self.queued.get() == 0 {
                return;
            }
            self.queued
                .set(self.queued.get().checked_sub(1).expect("a drain is queued"));
            let received = &mut self.received;
            match self.inbox.drain(most, |item| received.push(item)) {
                Drained::More => self.queue(),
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
            let mut accepted: Vec<u32> = Vec::new();
            let mut next: u32 = 0;
            for step in steps {
                match step {
                    Step::Send => {
                        if deliverer.try_send(next, || gui.queue()).is_ok() {
                            accepted.push(next);
                        }
                        next = next.checked_add(1).expect("few steps");
                    }
                    Step::Drain(most) => gui.run(most),
                }
                prop_assert!(gui.queued.get() <= 1, "more than one drain queued");
                prop_assert!(
                    accepted.starts_with(&gui.received),
                    "the items received are not the first ones accepted, in order",
                );
            }
            while gui.queued.get() > 0 {
                gui.run(1);
                prop_assert!(gui.queued.get() <= 1, "more than one drain queued");
            }
            prop_assert_eq!(gui.received, accepted, "an accepted item did not arrive");
        }
    }
}
