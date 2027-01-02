// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The scenarios the live views are measured on: that each runs, that a time reaches the last
//! item a sink takes and not only the return of the call, and that a scenario that writes leaves
//! the store as it found it.

#[cfg(test)]
mod tests {
    use std::fmt::Debug;
    use std::path::Path;
    use std::time::Duration;

    use tempfile::TempDir;
    use zganda_domain::view::Direction;
    use zganda_mailgen::Mix;
    use zganda_store::{Store, TestOptions};
    use zganda_testkit::generators::batch::write_empty_store;
    use zganda_testkit::store_load::{Filing, load};
    use zganda_testkit::view_scenarios::{
        Listing, Record, Shape, Test, Timed, Warmth, Which, absorb_arrival, absorb_destroy,
        absorb_flag, absorb_flag_filtered, absorb_flag_first_write, absorb_flag_paced,
        absorb_with_lists, count_open, counts_absorb, elsewhere_batch, mailboxes_open,
        mailboxes_rename, open, open_paced, overflow_batch, overflow_batch_alone, overflow_behind,
        overflow_behind_alone, overflow_block, overflow_block_alone, place_batch, record_absorb,
        record_open, rows_while_opening, stored, tag_rare, writer_beside_snapshots,
    };

    /// The messages of the store the scenarios run on. A scenario lists the whole mailbox and
    /// opens a store of its own, so a thousand keep each test well inside the fast group's limit.
    const MESSAGES: u64 = 1_000;

    /// The fewest messages of which two are given the rare keyword: the 501st and the 1,501st.
    const TWO_RARE: u64 = 1_501;

    /// The messages changed behind a held views thread: more than the diffs one commit may send a
    /// list, so that the list falls behind.
    const BEHIND: usize = 400;

    /// A store of `messages` messages in one mailbox, closed.
    fn one_mailbox(messages: u64) -> TempDir {
        let directory = tempfile::tempdir().unwrap();
        write_empty_store(directory.path());
        let options = TestOptions {
            skip_flush: true,
            ..TestOptions::default()
        };
        let store = Store::open_observed(directory.path(), options).unwrap().0;
        let _report = load(
            &store,
            directory.path(),
            1,
            &Mix::default(),
            Filing::OneMailbox,
            messages,
        )
        .unwrap();
        store.close().unwrap();
        tag_rare(directory.path());
        directory
    }

    /// What a run of a scenario that writes must leave the same: the work it owed, not its time.
    fn work(timed: Timed) -> (usize, usize) {
        (timed.offers, timed.listed)
    }

    /// A scenario that ran took some time to the last item it owed.
    fn ran(timed: Timed) {
        assert!(timed.to_last > Duration::ZERO, "a scenario takes time");
    }

    #[test]
    fn every_scenario_of_one_open_list_runs_once() {
        let directory = one_mailbox(MESSAGES);
        let path: &Path = directory.path();
        let plain = Shape::PLAIN;
        let descending = Shape {
            test: Test::Lacks(Which::Common),
            direction: Direction::Descending,
        };
        for shape in [plain, Shape::SPARSE, descending] {
            let cold = open(path, shape, Warmth::Cold);
            assert!(cold.offers > 0, "a first state arrives");
            ran(open(path, shape, Warmth::Warm));
        }
        for listing in [Listing::Plain, Listing::Sparse] {
            ran(absorb_flag(path, listing));
            ran(absorb_flag_filtered(path, listing));
            ran(absorb_arrival(path, listing));
            ran(absorb_destroy(path, listing));
            ran(place_batch(path, listing, 64, 16));
            ran(place_batch(path, listing, 64, 256));
        }
    }

    #[test]
    fn every_overflow_scenario_runs_once() {
        let directory = one_mailbox(MESSAGES);
        let path: &Path = directory.path();
        ran(overflow_batch(path, 512));
        ran(overflow_behind(path, BEHIND));
        ran(overflow_block(path, 100));
    }

    #[test]
    fn every_overflow_scenario_that_owes_nothing_runs_once() {
        let directory = one_mailbox(MESSAGES);
        let path: &Path = directory.path();
        let elsewhere = elsewhere_batch(path, 512);
        assert_eq!(elsewhere.offers, 0, "a list owed nothing is sent nothing");
        for owing_nothing in [
            overflow_batch_alone(path, 512),
            overflow_behind_alone(path, BEHIND),
            overflow_block_alone(path, 100),
        ] {
            assert_eq!(
                owing_nothing.offers, 0,
                "no list is open to be sent anything"
            );
        }
    }

    #[test]
    fn every_scenario_of_writes_beside_lists_runs_once() {
        let directory = one_mailbox(MESSAGES);
        let path: &Path = directory.path();
        ran(absorb_with_lists(path, 4));
        let beside = writer_beside_snapshots(path, 20);
        assert_eq!(
            beside.with_views.samples, 20,
            "the commits with a list open"
        );
        assert_eq!(beside.alone.samples, 40, "the commits before and after");
        ran(absorb_flag_first_write(path));
    }

    #[test]
    fn every_scenario_of_counts_records_and_mailboxes_runs_once() {
        let directory = one_mailbox(TWO_RARE);
        let path: &Path = directory.path();
        ran(rows_while_opening(path, 64));
        ran(count_open(path));
        ran(counts_absorb(path, 100));
        for record in [Record::Message, Record::Mailbox] {
            ran(record_open(path, record));
            ran(record_absorb(path, record));
        }
        let sparse = open(path, Shape::SPARSE, Warmth::Warm);
        assert_eq!(
            sparse.listed, 2,
            "every thousandth message has the rare keyword"
        );
        let opened = mailboxes_open(path, 300);
        assert_eq!(opened.listed, 300, "every mailbox is listed");
        ran(mailboxes_rename(path, 300));
    }

    /// How long the slow sinks pause before they take an item: many times what it takes to queue
    /// a request, on a busy machine too.
    const PAUSE: Duration = Duration::from_millis(150);

    #[test]
    fn a_slow_sink_lengthens_the_time_to_the_first_state() {
        let directory = one_mailbox(MESSAGES);
        let opening = open_paced(directory.path(), Shape::PLAIN, Warmth::Cold, PAUSE);
        assert!(
            opening.to_last >= PAUSE,
            "the whole first state is not here before the sink took it: {:?}",
            opening.to_last
        );
        assert!(
            opening.to_return < PAUSE,
            "the call returns once the request is queued, long before: {:?}",
            opening.to_return
        );
    }

    #[test]
    fn a_slow_sink_lengthens_the_time_to_the_last_diff() {
        let directory = one_mailbox(MESSAGES);
        let absorbing = absorb_flag_paced(directory.path(), Listing::Plain, PAUSE);
        assert!(
            absorbing.to_last >= PAUSE,
            "the diff is not here before the sink took it: {:?}",
            absorbing.to_last
        );
    }

    /// Runs `scenarios` twice over one store: each run must owe the same work and leave the
    /// messages as they were.
    fn measures_the_same_work_twice<W: PartialEq + Debug>(scenarios: impl Fn(&Path) -> W) {
        let directory = one_mailbox(MESSAGES);
        let path = directory.path();
        let before = stored(path);
        let first = scenarios(path);
        assert_eq!(
            stored(path),
            before,
            "the messages are as they were after one run"
        );
        assert_eq!(
            first,
            scenarios(path),
            "the same items were owed both times"
        );
        assert_eq!(stored(path), before, "and the messages are as they were");
    }

    #[test]
    fn a_change_of_one_message_run_twice_measures_the_same_work() {
        measures_the_same_work_twice(|path| {
            (
                work(absorb_flag(path, Listing::Sparse)),
                work(absorb_arrival(path, Listing::Plain)),
                work(absorb_destroy(path, Listing::Sparse)),
            )
        });
    }

    #[test]
    fn many_changes_run_twice_measure_the_same_work() {
        measures_the_same_work_twice(|path| {
            (
                work(overflow_block(path, 50)),
                work(overflow_behind(path, 300)),
                work(counts_absorb(path, 10)),
            )
        });
    }
}
