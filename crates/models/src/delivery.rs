// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Delivery of items from another thread to the GUI thread, a few at a time.
//!
//! The sending thread puts each item in a channel and, only when no drain is queued already, asks
//! the GUI thread to run one. The drain takes a slice of items and queues itself again when more
//! may wait, so a burst of items costs one queued call and never holds the event loop for long.
//!
//! [`delivery`] gives a bounded channel, for a reader that must slow down when the GUI thread falls
//! behind. [`unbounded`] gives a channel whose sender never waits, for a sender whose own work is
//! limited by something else, and so cannot make this one grow without end.

use core::fmt;
use core::sync::atomic::{AtomicBool, Ordering};
use core::time::Duration;
use std::sync::Arc;
use std::sync::mpsc::{
    Receiver, Sender, SyncSender, TryRecvError, TrySendError, channel, sync_channel,
};

/// The most items in flight to one model. A full channel makes the reader thread wait, so a GUI
/// thread that falls behind slows the reader instead of growing a queue without end.
pub const DELIVERY_BOUND: usize = 256;

/// The most items one drain replays before it gives input and painting their turn.
///
/// Measured: a slice of inserts and removals at the top of a million rows, the costliest place
/// for a diff, replays in 6.1 ms (`drain_slice_of_64_diffs`), which leaves most of a 16 ms frame
/// for input and painting.
pub const DRAIN_SLICE: usize = 64;

/// How long a sender waits on a full channel before it tries again. Short, since one drain frees
/// up to [`DRAIN_SLICE`] places within a frame, and long enough that the waiting thread does not
/// keep a core busy.
const FULL_WAIT: Duration = Duration::from_millis(1);

/// What a drain leaves to its caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "a drain that took a full slice must be queued again"]
pub enum Drained {
    /// The drain took a full slice and more items may wait: the caller queues it again.
    More,
    /// Nothing is left for the caller to do: the inbox was empty, or a send queued a drain
    /// already.
    Empty,
}

/// A bounded channel of capacity `bound` from a reader thread to the GUI thread, and the flag
/// that tells whether a drain is queued.
///
/// # Panics
///
/// When `bound` is 0: a channel without room hands each item over in a meeting of both threads,
/// which takes a lock on every receive.
#[must_use]
pub fn delivery<T: Send>(bound: usize) -> (Deliverer<T>, Inbox<T>) {
    assert!(bound > 0, "a delivery channel holds at least one item");
    let (sender, receiver) = sync_channel(bound);
    let queued = Arc::new(AtomicBool::new(false));
    (
        Deliverer {
            sender,
            queued: Arc::clone(&queued),
        },
        Inbox { receiver, queued },
    )
}

/// A channel without a bound to the GUI thread, and the flag that tells whether a drain is queued.
///
/// The channel grows for as long as nothing drains it, so it is only for a sender whose own work is
/// limited by something else, and so cannot make this one grow without end.
///
/// Neither end takes a lock that the other may hold. In the pinned toolchain's standard library,
/// this is the channel of `library/std/src/sync/mpmc/list.rs`: `send` reserves a slot with atomics,
/// writes the item and calls `receivers.notify()`, and `try_recv` reserves and reads a slot with
/// atomics. `SyncWaker::notify` (`mpmc/waker.rs`) first loads its atomic `is_empty` and takes its
/// mutex only when a receiver is registered. A receiver registers only when it blocks in `recv`,
/// and [`Inbox::drain`] only calls `try_recv`. A `try_recv` that meets a send halfway spins until
/// the sender has finished writing.
#[must_use]
pub fn unbounded<T: Send>() -> (Unbounded<T>, Inbox<T>) {
    let (sender, receiver) = channel();
    let queued = Arc::new(AtomicBool::new(false));
    (
        Unbounded {
            sender,
            queued: Arc::clone(&queued),
        },
        Inbox { receiver, queued },
    )
}

/// The reader thread's end. It is not `Clone`: one reader keeps the items of one model in order.
pub struct Deliverer<T> {
    sender: SyncSender<T>,
    queued: Arc<AtomicBool>,
}

impl<T> Deliverer<T> {
    /// Puts `item` in the channel, waiting while it is full, and calls `wake` when no drain was
    /// queued, so that the caller queues one. Returns quietly when the inbox is gone.
    ///
    /// It polls with [`try_send`](SyncSender::try_send) and sleeps between tries instead of
    /// blocking in the channel: a sender blocked in the channel registers with the channel's
    /// waker, and then every receive on the GUI thread takes the waker's lock, which this thread
    /// may hold. See [`Inbox::drain`].
    pub fn send(&self, mut item: T, wake: impl FnOnce()) {
        loop {
            match self.sender.try_send(item) {
                Ok(()) => {
                    raise(&self.queued, wake);
                    return;
                }
                Err(TrySendError::Full(back)) => {
                    item = back;
                    std::thread::sleep(FULL_WAIT);
                }
                Err(TrySendError::Disconnected(_)) => return,
            }
        }
    }

    /// Puts `item` in the channel without waiting, and calls `wake` when no drain was queued.
    /// Returns quietly when the inbox is gone.
    ///
    /// # Errors
    ///
    /// Gives `item` back when the channel is full.
    pub fn try_send(&self, item: T, wake: impl FnOnce()) -> Result<(), T> {
        match self.sender.try_send(item) {
            Ok(()) => {
                raise(&self.queued, wake);
                Ok(())
            }
            Err(TrySendError::Full(back)) => Err(back),
            Err(TrySendError::Disconnected(_)) => Ok(()),
        }
    }
}

/// Written by hand, so that it asks nothing of `T` and shows no item, which may be private.
impl<T> fmt::Debug for Deliverer<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Deliverer").finish_non_exhaustive()
    }
}

/// The sending end of a channel without a bound. It is not `Clone`: one sender keeps the items in
/// order.
pub struct Unbounded<T> {
    sender: Sender<T>,
    queued: Arc<AtomicBool>,
}

impl<T> Unbounded<T> {
    /// Puts `item` in the channel, never waiting, and calls `wake` when no drain was queued, so
    /// that the caller queues one. Returns quietly when the inbox is gone.
    pub fn send(&self, item: T, wake: impl FnOnce()) {
        if self.sender.send(item).is_ok() {
            raise(&self.queued, wake);
        }
    }
}

/// Written by hand, so that it asks nothing of `T` and shows no item, which may be private.
impl<T> fmt::Debug for Unbounded<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Unbounded").finish_non_exhaustive()
    }
}

/// Sets the flag after the item is in the channel, so that a drain which finds the flag set finds
/// the item too, and calls `wake` only for the send that set it.
fn raise(queued: &AtomicBool, wake: impl FnOnce()) {
    if !queued.swap(true, Ordering::AcqRel) {
        wake();
    }
}

/// The GUI thread's end.
pub struct Inbox<T> {
    receiver: Receiver<T>,
    queued: Arc<AtomicBool>,
}

impl<T> Inbox<T> {
    /// Passes at most `most` items, oldest first, to `each`, never waiting.
    ///
    /// It clears the flag before it takes any item, so that an item sent after the last one taken
    /// sets the flag again and queues a new drain. When it took `most`, more may wait: it sets
    /// the flag and returns [`Drained::More`], unless a send set it first and queued a drain
    /// already, in which case it returns [`Drained::Empty`] so that one drain stays queued.
    ///
    /// The GUI thread takes no lock that the sending thread may hold; [`unbounded`] says why for
    /// its channel. For the bounded one, in the pinned toolchain's standard library, `try_recv`
    /// (`library/std/src/sync/mpmc/array.rs`) reserves a slot in `start_recv` without a lock; on
    /// success `read` wakes a waiting sender through `senders.notify()`. `SyncWaker::notify`
    /// (`mpmc/waker.rs`) first loads its atomic `is_empty` and takes its mutex only when a sender
    /// is registered. A sender registers only when it blocks in `send` on a full channel, and
    /// [`Deliverer::send`] never does, so the load finds no sender and no lock is taken.
    pub fn drain(&self, most: usize, mut each: impl FnMut(T)) -> Drained {
        let _: bool = self.queued.swap(false, Ordering::AcqRel);
        for _ in 0..most {
            match self.receiver.try_recv() {
                Ok(item) => each(item),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return Drained::Empty,
            }
        }
        if self.queued.swap(true, Ordering::AcqRel) {
            Drained::Empty
        } else {
            Drained::More
        }
    }
}

/// Written by hand, so that it asks nothing of `T` and shows no item, which may be private.
impl<T> fmt::Debug for Inbox<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Inbox").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;

    use super::*;

    fn count(wakes: &Cell<u32>) -> impl FnOnce() + '_ {
        || wakes.set(wakes.get().checked_add(1).expect("a test counts few wakes"))
    }

    fn drained(inbox: &Inbox<u32>, most: usize) -> (Vec<u32>, Drained) {
        let mut items = Vec::new();
        let outcome = inbox.drain(most, |item| items.push(item));
        (items, outcome)
    }

    #[test]
    fn a_second_send_queues_no_second_drain() {
        let (deliverer, inbox) = delivery::<u32>(DELIVERY_BOUND);
        let wakes = Cell::new(0);
        deliverer.send(1, count(&wakes));
        deliverer.send(2, count(&wakes));
        assert_eq!(
            wakes.get(),
            1,
            "the second send finds a drain queued already"
        );
        assert_eq!(
            drained(&inbox, 4),
            (vec![1, 2], Drained::Empty),
            "both in order"
        );
        deliverer.send(3, count(&wakes));
        assert_eq!(wakes.get(), 2, "a send after the drain queues a new one");
    }

    #[test]
    fn a_drain_of_a_full_slice_asks_to_run_again() {
        let (deliverer, inbox) = delivery::<u32>(4);
        let wakes = Cell::new(0);
        for item in 1..=3 {
            assert!(
                deliverer.try_send(item, count(&wakes)).is_ok(),
                "room for three"
            );
        }
        assert_eq!(
            drained(&inbox, 2),
            (vec![1, 2], Drained::More),
            "a full slice"
        );
        let refused = deliverer.try_send(4, count(&wakes));
        assert_eq!(refused, Ok(()), "room again");
        assert_eq!(
            wakes.get(),
            1,
            "the drain that asked to run again is the one queued"
        );
        assert_eq!(
            drained(&inbox, 2),
            (vec![3, 4], Drained::More),
            "a full slice again"
        );
        assert_eq!(
            drained(&inbox, 2),
            (Vec::new(), Drained::Empty),
            "nothing left"
        );
    }

    #[test]
    fn a_send_during_a_full_drain_queues_one_drain_not_two() {
        let (deliverer, inbox) = delivery::<u32>(4);
        let wakes = Cell::new(0);
        for item in 1..=2 {
            assert_eq!(
                deliverer.try_send(item, count(&wakes)),
                Ok(()),
                "room for two"
            );
        }
        assert_eq!(wakes.get(), 1, "the first item queued the drain");
        let during = Cell::new(0);
        let mut taken = Vec::new();
        let outcome = inbox.drain(2, |item| {
            taken.push(item);
            let sent = item.checked_add(10).expect("a small test item");
            assert_eq!(
                deliverer.try_send(sent, count(&during)),
                Ok(()),
                "room for more"
            );
        });
        assert_eq!(taken, vec![1, 2], "the drain took its full slice");
        assert_eq!(
            during.get(),
            1,
            "the first send during the drain queued a new drain"
        );
        assert_eq!(
            outcome,
            Drained::Empty,
            "a drain is queued already, so the full slice queues no second one",
        );
        assert_eq!(
            drained(&inbox, 4),
            (vec![11, 12], Drained::Empty),
            "the queued drain takes the items sent during the last",
        );
    }

    #[test]
    fn both_ends_debug_forms_show_no_item() {
        let (deliverer, inbox) = delivery::<&str>(1);
        deliverer.send("private subject", || {});
        assert_eq!(
            format!("{deliverer:?}"),
            "Deliverer { .. }",
            "names the end only"
        );
        assert_eq!(format!("{inbox:?}"), "Inbox { .. }", "names the end only");
    }

    #[test]
    fn a_full_inbox_refuses_and_a_gone_inbox_is_quiet() {
        let (deliverer, inbox) = delivery::<u32>(1);
        let wakes = Cell::new(0);
        assert_eq!(deliverer.try_send(1, count(&wakes)), Ok(()), "room for one");
        assert_eq!(
            deliverer.try_send(2, count(&wakes)),
            Err(2),
            "full: the item comes back"
        );
        drop(inbox);
        assert_eq!(
            deliverer.try_send(3, count(&wakes)),
            Ok(()),
            "a gone inbox is quiet"
        );
        deliverer.send(4, count(&wakes));
        assert_eq!(wakes.get(), 1, "only the first item queued a drain");
    }

    #[test]
    fn an_unbounded_send_never_waits() {
        let (sender, inbox) = unbounded::<u32>();
        let wakes = Cell::new(0);
        for item in 0..10_000 {
            sender.send(item, count(&wakes));
        }
        assert_eq!(
            drained(&inbox, usize::MAX),
            ((0..10_000).collect(), Drained::Empty),
            "every item, in order",
        );
    }

    #[test]
    fn an_unbounded_send_wakes_once_until_drained() {
        let (sender, inbox) = unbounded::<u32>();
        let wakes = Cell::new(0);
        for item in 1..=3 {
            sender.send(item, count(&wakes));
        }
        assert_eq!(wakes.get(), 1, "the later sends find a drain queued");
        assert_eq!(
            drained(&inbox, 4),
            (vec![1, 2, 3], Drained::Empty),
            "all in order",
        );
        sender.send(4, count(&wakes));
        assert_eq!(wakes.get(), 2, "a send after the drain queues a new one");
    }

    #[test]
    fn an_unbounded_send_to_a_dropped_inbox_is_quiet() {
        let (sender, inbox) = unbounded::<u32>();
        let wakes = Cell::new(0);
        drop(inbox);
        sender.send(1, count(&wakes));
        assert_eq!(wakes.get(), 0, "nothing was put, so no drain is wanted");
        assert_eq!(
            format!("{sender:?}"),
            "Unbounded { .. }",
            "names the end only"
        );
    }

    #[test]
    fn a_send_on_a_full_inbox_returns_once_a_drain_takes_an_item() {
        let (deliverer, inbox) = delivery::<u32>(1);
        let wakes = Cell::new(0);
        deliverer.send(1, count(&wakes));
        // The test, not the crate, starts the thread: the sender must run apart from the drain
        // for its wait on the full inbox to end.
        std::thread::scope(|scope| {
            let sending = scope.spawn(move || deliverer.send(2, || {}));
            let mut taken = Vec::new();
            while taken.len() < 2 {
                assert_eq!(
                    inbox.drain(DRAIN_SLICE, |item| taken.push(item)),
                    Drained::Empty,
                    "a channel of one holds less than a slice",
                );
                std::thread::yield_now();
            }
            sending
                .join()
                .expect("the sender returns once there is room");
            assert_eq!(taken, vec![1, 2], "both items, in order");
        });
    }
}
