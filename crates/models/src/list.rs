// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The state of a list whose rows are loaded only when shown.
//!
//! The list holds every row's identifier but only some rows' content, in a cache keyed by
//! identifier: a cache keyed by position would be re-keyed by every insertion, removal and move,
//! and could file an answer under the wrong row. A row looked up and not held is shown as a
//! placeholder and asked for; the rows asked for during one turn of the event loop go to the
//! source as one request.
//!
//! Each ask records the row it is at, and every diff moves that row as it moves the rows of the
//! list. So an answer is placed by its ask alone, at a cost that does not grow with the list: a
//! search of a million identifiers for a row that a diff had moved, or removed, would hold the
//! event loop for longer than a frame.

use core::fmt;
use core::num::NonZeroUsize;

use indexmap::IndexMap;
use lru::LruCache;
use zganda_domain::diff::ListDiff;
use zganda_domain::id::Id;

use crate::bracket::{Bracket, bracket, end, index, length};
use crate::ids::Ids;
use crate::port::Request;
#[cfg(doc)]
use crate::port::RequestSink;

/// The most rows a list holds by default: several screens in each direction, so that a short
/// scroll back is served from memory.
///
/// Measured: a scroll of a million rows over eight times this many rows grew resident memory by
/// 152 KiB, so the cache stays within its bound, and the longest loop turn of the scroll was
/// 3.2 ms.
pub const CACHE_ROWS: NonZeroUsize = NonZeroUsize::new(2_048).expect("2,048 is not zero");

/// The most rows a list keeps asked for by default.
///
/// Past it the oldest asks are dropped: after a fast scroll they are the rows that have left the
/// screen, and a row still on show is asked for again when it is next looked up.
///
/// Measured: a first ask that also drops the oldest of a full set costs 10,912 instructions
/// (`lookup_miss`), so a full set adds nothing a frame notices.
pub const ASKED_MOST: NonZeroUsize = NonZeroUsize::new(512).expect("512 is not zero");

/// What a list shows at a row.
#[derive(PartialEq, Eq)]
pub enum Lookup<'a, R> {
    /// The row's content, current as far as the list knows.
    Loaded(&'a R),
    /// The row's content before a change; the new content is asked for, and the old stays on
    /// show meanwhile so that the row does not flicker to a placeholder and back.
    Stale(&'a R),
    /// The row is not held; it is asked for.
    Placeholder,
    /// The list has no such row.
    Outside,
}

/// Written by hand so that it names only the variant and never shows a row's content, which may
/// be private.
impl<R> fmt::Debug for Lookup<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Loaded(_) => "Loaded",
            Self::Stale(_) => "Stale",
            Self::Placeholder => "Placeholder",
            Self::Outside => "Outside",
        })
    }
}

/// A row held in the cache.
struct Cached<R> {
    row: R,
    /// Whether the row changed after it was read.
    stale: bool,
}

/// The rows asked for and not yet answered.
struct Asks<K> {
    /// Each identifier asked for, with the row it was at when asked, oldest ask first.
    rows: IndexMap<Id<K>, usize>,
    /// The most identifiers kept.
    most: NonZeroUsize,
    /// Whether a request has been scheduled since the last was taken.
    scheduled: bool,
}

impl<K> Asks<K> {
    /// Records `id`, now at `row`, as the newest ask, dropping the oldest past the bound. Returns
    /// whether a request must be scheduled: true for the first ask since the last request.
    fn ask(&mut self, id: Id<K>, row: usize) -> bool {
        // Taken out and put back, so that an ask repeated for a row still on show counts as new
        // and is not the next one dropped.
        let _: Option<usize> = self.rows.shift_remove(&id);
        let _: Option<usize> = self.rows.insert(id, row);
        if self.rows.len() > self.most.get() {
            let _: Option<(Id<K>, usize)> = self.rows.shift_remove_index(0);
        }
        !core::mem::replace(&mut self.scheduled, true)
    }

    /// Forgets the ask for `id`, giving the row it is at now.
    fn forget(&mut self, id: Id<K>) -> Option<usize> {
        self.rows.shift_remove(&id)
    }

    /// Moves each ask's row as `diff` moves the rows of the list, so that an answer is placed by
    /// its row alone and never looked for. An ask for a row `diff` removes is forgotten, and a
    /// reset forgets every ask. Costs one step for each ask, so at most the bound.
    fn follow(&mut self, diff: &ListDiff<K>) {
        match diff {
            ListDiff::Inserted(inserted) => {
                let at = index(inserted.at());
                let added = inserted.ids().len().get();
                for row in self.rows.values_mut() {
                    if *row >= at {
                        *row = end(*row, added);
                    }
                }
            }
            ListDiff::Removed(removed) => {
                let start = index(removed.at());
                let count = length(removed.count());
                let after = end(start, count);
                self.rows.retain(|_, row| {
                    if *row < start {
                        return true;
                    }
                    if *row < after {
                        return false;
                    }
                    *row = row
                        .checked_sub(count)
                        .expect("a row after a removed run is at least the run's length");
                    true
                });
            }
            ListDiff::Moved(moved) => {
                let from = index(moved.from());
                let count = length(moved.count());
                let to = index(moved.to());
                for row in self.rows.values_mut() {
                    *row = moved_row(*row, from, count, to);
                }
            }
            ListDiff::Reset(_) => self.rows.clear(),
            ListDiff::Changed(_) => {}
        }
    }
}

/// Where row `row` is after the run of `count` rows at `from` moves so that it starts at `to`, as
/// `zganda_domain::diff::apply` moves it: the run's rows go with it, and the rows it passes over
/// close up behind it.
fn moved_row(row: usize, from: usize, count: usize, to: usize) -> usize {
    let source_end = end(from, count);
    if (from..source_end).contains(&row) {
        return end(to, row.abs_diff(from));
    }
    if from < to && (source_end..end(to, count)).contains(&row) {
        return row
            .checked_sub(count)
            .expect("a row past a run that moves down is at least the run's length");
    }
    if to < from && (to..from).contains(&row) {
        return end(row, count);
    }
    row
}

/// The state of a list shown lazily: its identifiers, a bounded cache of rows by identifier, and
/// the rows asked for.
///
/// Nothing here waits: a row not held is shown as a placeholder and asked for, and the caller
/// sends the request and later passes the answer in.
pub struct ListState<K, R> {
    ids: Ids<K>,
    cache: LruCache<Id<K>, Cached<R>>,
    asks: Asks<K>,
}

impl<K, R> ListState<K, R> {
    /// An empty list with the default bounds, [`CACHE_ROWS`] and [`ASKED_MOST`].
    #[must_use]
    pub fn new() -> Self {
        Self::with_bounds(CACHE_ROWS, ASKED_MOST)
    }

    /// An empty list that holds at most `cache` rows and keeps at most `asked` asks.
    #[must_use]
    pub fn with_bounds(cache: NonZeroUsize, asked: NonZeroUsize) -> Self {
        Self {
            ids: Ids::new(Vec::new()),
            cache: LruCache::new(cache),
            asks: Asks {
                rows: IndexMap::new(),
                most: asked,
                scheduled: false,
            },
        }
    }

    /// How many rows the list has.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.ids.len()
    }

    /// Whether the list has no rows.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// The identifier of each row, in order.
    #[must_use]
    pub const fn ids(&self) -> &[Id<K>] {
        self.ids.as_slice()
    }

    /// The Qt call that brackets `diff` applied to this list.
    ///
    /// # Panics
    ///
    /// When `diff` does not fit the list, as [`bracket`] does.
    #[must_use]
    pub fn bracket(&self, diff: &ListDiff<K>) -> Bracket {
        bracket(self.len(), diff)
    }

    /// Edits the list by `diff`. Every ask's row moves with the rows, so that an answer finds its
    /// row without a search. A removal forgets the removed rows and their asks, and a reset
    /// forgets every row and ask. A change marks the changed rows held as stale and asks for
    /// them again; rows not held are asked for when next looked up.
    ///
    /// Returns whether a request must be scheduled.
    ///
    /// # Panics
    ///
    /// When `diff` does not fit the list: the list and its diffs have parted, which is a bug in
    /// whoever sent the diff.
    #[must_use = "a request may need to be scheduled"]
    pub fn apply(&mut self, diff: &ListDiff<K>) -> bool {
        let mut schedule = false;
        match diff {
            ListDiff::Removed(removed) => {
                let start = index(removed.at());
                let after = end(start, length(removed.count()));
                for id in self.ids.as_slice().get(start..after).unwrap_or_default() {
                    drop(self.cache.pop(id));
                }
            }
            ListDiff::Changed(changed) => {
                let start = index(changed.at());
                let after = end(start, length(changed.count()));
                let rows = self.ids.as_slice().get(start..after).unwrap_or_default();
                for (row, id) in (start..after).zip(rows) {
                    if let Some(cached) = self.cache.peek_mut(id) {
                        cached.stale = true;
                        schedule |= self.asks.ask(*id, row);
                    }
                }
            }
            ListDiff::Reset(_) => self.cache.clear(),
            ListDiff::Inserted(_) | ListDiff::Moved(_) => {}
        }
        self.asks.follow(diff);
        // A run that does not fit was skipped above; this call stops the program for it.
        self.ids.apply(diff);
        schedule
    }

    /// What the list shows at `row`, and whether a request must be scheduled. A row not held, or
    /// held but stale, is asked for; the request is scheduled on the first ask since the last
    /// [`take_request`](Self::take_request).
    #[must_use = "a request may need to be scheduled"]
    pub fn lookup(&mut self, row: usize) -> (Lookup<'_, R>, bool) {
        let Some(id) = self.ids.get(row) else {
            return (Lookup::Outside, false);
        };
        match self.cache.get(&id) {
            Some(cached) if !cached.stale => (Lookup::Loaded(&cached.row), false),
            Some(cached) => (Lookup::Stale(&cached.row), self.asks.ask(id, row)),
            None => (Lookup::Placeholder, self.asks.ask(id, row)),
        }
    }

    /// Every identifier asked for and not answered, oldest first, or `None` when there is none.
    /// The asks stay until answered, so a request the source had no room for travels again with
    /// the next. Nothing else retries it: when [`RequestSink::offer`] refuses the request, the
    /// caller must schedule another take.
    #[must_use = "the request is the only way the rows reach the source"]
    pub fn take_request(&mut self) -> Option<Request<K>> {
        self.asks.scheduled = false;
        (!self.asks.rows.is_empty()).then(|| Request::new(self.asks.rows.keys().copied().collect()))
    }

    /// Holds the rows of an answer and forgets their asks. Each row is placed at the row its ask
    /// now records, which [`apply`](Self::apply) has moved with every diff since the ask, so the
    /// list is never searched. A row no longer asked for and not held, such as one removed or
    /// one whose ask was dropped past the bound, is dropped; it is asked for again when next
    /// looked up.
    ///
    /// A row not asked for but held and not stale is a repeated answer: a request is sent again
    /// while an earlier one is in flight, so the source may answer one row several times. Its
    /// content replaces the held content and it is not reported, since a change between the
    /// answers would have marked it stale and asked for it again.
    ///
    /// Returns the rows whose content arrived, in order, for the view to be told of.
    ///
    /// # Panics
    ///
    /// When an ask's row no longer holds the identifier asked for: the asks have parted from the
    /// list, which is a bug in [`apply`](Self::apply).
    #[must_use = "the view must be told which rows changed"]
    pub fn answer(&mut self, rows: Vec<(Id<K>, R)>) -> Vec<usize> {
        let mut changed: Vec<usize> = Vec::with_capacity(rows.len());
        for (id, row) in rows {
            match self.asks.forget(id) {
                Some(at) => {
                    assert!(
                        self.ids.get(at) == Some(id),
                        "an ask's row moves with every diff, so row {at} holds the identifier asked for",
                    );
                    drop(self.cache.put(id, Cached { row, stale: false }));
                    changed.push(at);
                }
                None => {
                    if let Some(held) = self.cache.peek_mut(&id)
                        && !held.stale
                    {
                        held.row = row;
                    }
                }
            }
        }
        changed.sort_unstable();
        changed.dedup();
        changed
    }

    /// How many rows the cache holds.
    #[must_use]
    pub fn cached_len(&self) -> usize {
        self.cache.len()
    }

    /// How many rows are asked for and not answered.
    #[must_use]
    pub fn asked_len(&self) -> usize {
        self.asks.rows.len()
    }
}

impl<K, R> Default for ListState<K, R> {
    fn default() -> Self {
        Self::new()
    }
}

/// Written by hand so that it asks nothing of `K` or `R` and never shows a row's content, which
/// may be private: it gives only counts.
impl<K, R> fmt::Debug for ListState<K, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListState")
            .field("rows", &self.len())
            .field("cached", &self.cached_len())
            .field("asked", &self.asked_len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use zganda_domain::diff::{Changed, Inserted, Moved, Removed, Reset};
    use zganda_domain::number::{Row, RowCount};

    use super::*;

    fn id(raw: u64) -> Id<()> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    fn row(number: u32) -> Row {
        Row::new(number).expect("a test row is at most the largest")
    }

    fn count(number: u32) -> RowCount {
        RowCount::new(number).expect("a test count is from one to the most")
    }

    /// The identifiers `1..=rows`, so that row `n` shows identifier `n + 1`.
    fn numbered(rows: u64) -> Vec<Id<()>> {
        (1..=rows).map(id).collect()
    }

    fn reset(ids: Vec<Id<()>>) -> ListDiff<()> {
        ListDiff::Reset(Reset::new(ids).expect("a test list is short"))
    }

    fn changed(at: u32) -> ListDiff<()> {
        ListDiff::Changed(Changed::new(row(at), count(1)).expect("a one-row change"))
    }

    fn removed(at: u32) -> ListDiff<()> {
        ListDiff::Removed(Removed::new(row(at), count(1)).expect("a one-row removal"))
    }

    /// A state showing `rows` numbered rows, none of them loaded.
    fn listing(rows: u64) -> ListState<(), &'static str> {
        let mut state = ListState::new();
        assert!(
            !state.apply(&reset(numbered(rows))),
            "a reset asks for nothing"
        );
        state
    }

    /// Looks up `at`, which is not held, as a view drawing it would.
    fn miss(state: &mut ListState<(), &'static str>, at: usize) {
        assert_eq!(
            state.lookup(at).0,
            Lookup::Placeholder,
            "row {at} is not held"
        );
    }

    fn requested(state: &mut ListState<(), &'static str>) -> Vec<Id<()>> {
        state
            .take_request()
            .expect("rows were asked for")
            .ids()
            .to_vec()
    }

    #[test]
    fn a_miss_returns_a_placeholder_and_asks_once() {
        let mut state = listing(3);
        assert_eq!(
            state.lookup(1),
            (Lookup::Placeholder, true),
            "a row not yet loaded shows a placeholder, and the first ask schedules a request",
        );
        assert_eq!(
            state.lookup(1),
            (Lookup::Placeholder, false),
            "the request is already scheduled",
        );
        assert_eq!(state.asked_len(), 1, "the row is asked for once");
        assert_eq!(
            requested(&mut state),
            vec![id(2)],
            "the request names row 1"
        );
    }

    #[test]
    fn misses_in_one_turn_make_one_request() {
        let mut state = listing(3);
        let firsts: Vec<bool> = (0..3).map(|at| state.lookup(at).1).collect();
        assert_eq!(
            firsts,
            vec![true, false, false],
            "only the first miss schedules"
        );
        assert_eq!(
            requested(&mut state),
            numbered(3),
            "one request names every row, oldest first",
        );
        assert_eq!(
            state.asked_len(),
            3,
            "the rows stay asked for until answered"
        );
        assert!(
            state.lookup(0).1,
            "the first miss after a request schedules again"
        );
    }

    #[test]
    fn the_oldest_asks_drop_past_the_bound() {
        let three = NonZeroUsize::new(3).expect("three");
        let mut state: ListState<(), &'static str> = ListState::with_bounds(CACHE_ROWS, three);
        assert!(
            !state.apply(&reset(numbered(4))),
            "a reset asks for nothing"
        );
        for at in 0..4 {
            miss(&mut state, at);
        }
        assert_eq!(state.asked_len(), 3, "the set holds at most its bound");
        assert_eq!(
            requested(&mut state),
            vec![id(2), id(3), id(4)],
            "the first ask is the one dropped",
        );
    }

    #[test]
    fn an_answer_follows_its_row_through_a_move_and_drops_when_removed() {
        let mut state = listing(600);
        miss(&mut state, 10);
        miss(&mut state, 11);
        drop(requested(&mut state));
        assert!(!state.apply(&removed(11)), "a removal asks for nothing");
        let to_500 = Moved::new(row(10), count(1), row(500)).expect("a move down");
        assert!(
            !state.apply(&ListDiff::Moved(to_500)),
            "a move asks for nothing"
        );
        assert_eq!(
            state.asked_len(),
            1,
            "the removed row is no longer asked for"
        );
        assert_eq!(
            state.answer(vec![(id(11), "ten"), (id(12), "eleven")]),
            vec![500],
            "the answer fills the row where its identifier now is, and the removed one is dropped",
        );
        assert_eq!(
            state.lookup(500),
            (Lookup::Loaded(&"ten"), false),
            "row 500 shows the answer"
        );
        assert_eq!(state.cached_len(), 1, "the removed row is not cached");
        assert_eq!(state.asked_len(), 0, "nothing is left asked for");
    }

    #[test]
    fn a_change_keeps_the_old_row_on_show_and_asks_again() {
        let mut state = listing(3);
        miss(&mut state, 1);
        drop(requested(&mut state));
        assert_eq!(state.answer(vec![(id(2), "old")]), vec![1], "row 1 arrives");
        assert!(
            state.apply(&changed(1)),
            "a change of a cached row schedules a request"
        );
        assert_eq!(
            state.lookup(1),
            (Lookup::Stale(&"old"), false),
            "the old content stays on show while the new is asked for",
        );
        assert_eq!(
            requested(&mut state),
            vec![id(2)],
            "the changed row is asked for"
        );
        assert_eq!(
            state.answer(vec![(id(2), "new")]),
            vec![1],
            "row 1 arrives again"
        );
        assert_eq!(
            state.lookup(1),
            (Lookup::Loaded(&"new"), false),
            "the new content shows"
        );
    }

    #[test]
    fn an_answer_before_a_change_is_superseded_and_one_after_is_kept() {
        let mut before = listing(5);
        miss(&mut before, 3);
        drop(requested(&mut before));
        assert_eq!(
            before.answer(vec![(id(4), "read before")]),
            vec![3],
            "row 3 arrives"
        );
        assert!(before.apply(&changed(3)), "the change asks again");
        assert_eq!(
            before.lookup(3),
            (Lookup::Stale(&"read before"), false),
            "an answer read before the change is stale",
        );
        assert_eq!(before.asked_len(), 1, "and its row is asked for again");

        let mut after = listing(5);
        miss(&mut after, 3);
        drop(requested(&mut after));
        assert!(
            !after.apply(&changed(3)),
            "a change of a row not cached asks nothing new",
        );
        assert_eq!(
            after.answer(vec![(id(4), "read after")]),
            vec![3],
            "row 3 arrives"
        );
        assert_eq!(
            after.lookup(3),
            (Lookup::Loaded(&"read after"), false),
            "an answer after the change is current",
        );
        assert_eq!(after.asked_len(), 0, "nothing is left asked for");
    }

    #[test]
    fn a_repeated_answer_replaces_the_held_row_and_reports_nothing() {
        let mut state = listing(3);
        miss(&mut state, 1);
        drop(requested(&mut state));
        assert_eq!(
            state.answer(vec![(id(2), "first")]),
            vec![1],
            "row 1 arrives"
        );
        // Had the repeat been searched for, the search would find row 1 and report it.
        assert!(
            state.answer(vec![(id(2), "again")]).is_empty(),
            "a repeated answer for a held row reports no row",
        );
        assert_eq!(
            state.lookup(1),
            (Lookup::Loaded(&"again"), false),
            "the repeat's content is held"
        );
        assert_eq!(state.asked_len(), 0, "nothing is asked for");
    }

    #[test]
    fn a_lookup_shows_its_variant_and_no_content() {
        let shown: Vec<String> = [
            Lookup::Loaded(&"private"),
            Lookup::Stale(&"private"),
            Lookup::Placeholder,
            Lookup::Outside,
        ]
        .iter()
        .map(|lookup| format!("{lookup:?}"))
        .collect();
        assert_eq!(
            shown,
            ["Loaded", "Stale", "Placeholder", "Outside"],
            "only the variant is shown"
        );
    }

    #[test]
    fn a_reset_empties_the_cache_and_the_asks() {
        let mut state = listing(3);
        miss(&mut state, 0);
        drop(requested(&mut state));
        assert_eq!(state.answer(vec![(id(1), "one")]), vec![0], "row 0 arrives");
        miss(&mut state, 1);
        assert_eq!(
            (state.cached_len(), state.asked_len()),
            (1, 1),
            "one held, one asked"
        );
        assert!(
            !state.apply(&reset(vec![id(7), id(8)])),
            "a reset asks for nothing"
        );
        assert_eq!(
            (state.cached_len(), state.asked_len()),
            (0, 0),
            "both are empty"
        );
        assert_eq!(state.len(), 2, "the new list is in place");
        assert_eq!(state.ids(), [id(7), id(8)], "its rows in order");
        assert!(!state.is_empty(), "a list of two rows is not empty");
        assert!(state.take_request().is_none(), "nothing is left to ask for");
    }

    #[test]
    fn an_answer_for_an_unlisted_row_is_dropped() {
        let mut state = listing(3);
        assert!(
            state.answer(vec![(id(99), "stray")]).is_empty(),
            "no row shows identifier 99",
        );
        miss(&mut state, 0);
        assert!(!state.apply(&removed(0)), "a removal asks for nothing");
        assert!(
            state.answer(vec![(id(1), "gone")]).is_empty(),
            "row 0 has left the list",
        );
        assert_eq!(state.cached_len(), 0, "neither answer is cached");
    }

    fn moved(from: u32, rows: u32, to: u32) -> ListDiff<()> {
        ListDiff::Moved(Moved::new(row(from), count(rows), row(to)).expect("a test move"))
    }

    #[test]
    fn an_answer_after_an_insertion_above_lands_on_the_shifted_row() {
        let mut state = listing(1_000);
        for at in 990..995 {
            miss(&mut state, at);
        }
        drop(requested(&mut state));
        let at_top = Inserted::new(row(0), (id(5_000), vec![id(5_001)]).into())
            .expect("two rows at the top");
        assert!(
            !state.apply(&ListDiff::Inserted(at_top)),
            "an insertion asks for nothing"
        );
        let answer = (991..996).map(|raw| (id(raw), "row")).collect();
        assert_eq!(
            state.answer(answer),
            (992..997).collect::<Vec<usize>>(),
            "each row lands two rows lower, where the insertion put it",
        );
        assert_eq!(state.lookup(992), (Lookup::Loaded(&"row"), false));
        assert_eq!(state.asked_len(), 0, "nothing is left asked for");
    }

    #[test]
    fn an_answer_after_a_removal_above_lands_on_the_shifted_row() {
        let mut state = listing(10);
        miss(&mut state, 8);
        drop(requested(&mut state));
        assert!(!state.apply(&removed(2)), "a removal asks for nothing");
        assert_eq!(state.answer(vec![(id(9), "nine")]), vec![7]);
        assert_eq!(state.lookup(7), (Lookup::Loaded(&"nine"), false));
    }

    #[test]
    fn an_answer_after_a_move_lands_where_the_move_put_its_row() {
        let mut down = listing(20);
        for at in [2, 5, 8] {
            miss(&mut down, at);
        }
        drop(requested(&mut down));
        // Rows 2 and 3 move to start at 6: row 2 goes to 6, row 5, passed over, closes up to 3,
        // and row 8, past both runs, stays.
        assert!(!down.apply(&moved(2, 2, 6)), "a move asks for nothing");
        assert_eq!(
            down.answer(vec![(id(3), "two"), (id(6), "five"), (id(9), "eight")]),
            vec![3, 6, 8],
        );
        assert_eq!(down.lookup(6), (Lookup::Loaded(&"two"), false));
        assert_eq!(down.lookup(3), (Lookup::Loaded(&"five"), false));

        let mut up = listing(20);
        for at in [1, 5, 10] {
            miss(&mut up, at);
        }
        drop(requested(&mut up));
        // Rows 10 and 11 move to start at 4: row 10 goes to 4, row 5, passed over, moves down to
        // 7, and row 1, before both runs, stays.
        assert!(!up.apply(&moved(10, 2, 4)), "a move asks for nothing");
        assert_eq!(
            up.answer(vec![(id(2), "one"), (id(6), "five"), (id(11), "ten")]),
            vec![1, 4, 7],
        );
        assert_eq!(up.lookup(4), (Lookup::Loaded(&"ten"), false));
        assert_eq!(up.lookup(7), (Lookup::Loaded(&"five"), false));
    }

    #[test]
    fn an_answer_for_a_listed_row_not_asked_for_is_dropped_without_a_search() {
        let mut state = listing(100);
        assert_eq!(
            state.answer(vec![(id(50), "fifty")]),
            Vec::<usize>::new(),
            "a row neither asked for nor held is not looked for in the list, so it is not placed",
        );
        assert_eq!(state.cached_len(), 0, "and it is not held");
        miss(&mut state, 49);
    }

    #[test]
    fn a_reset_forgets_every_ask_so_an_answer_after_it_is_dropped() {
        let mut state = listing(10);
        miss(&mut state, 3);
        drop(requested(&mut state));
        assert!(
            !state.apply(&reset(numbered(10))),
            "a reset asks for nothing"
        );
        assert_eq!(state.answer(vec![(id(4), "three")]), Vec::<usize>::new());
        miss(&mut state, 3);
    }

    #[test]
    fn a_row_past_the_end_is_outside_and_asks_nothing() {
        let mut state: ListState<(), &'static str> = ListState::default();
        assert_eq!(state.lookup(0), (Lookup::Outside, false), "an empty list");
        assert!(state.is_empty(), "a new list has no rows");
        assert_eq!(state.asked_len(), 0, "nothing is asked for");
        assert_eq!(
            state.bracket(&reset(numbered(2))),
            Bracket::Reset,
            "a reset brackets as one"
        );
        assert_eq!(
            format!("{state:?}"),
            "ListState { rows: 0, cached: 0, asked: 0 }",
            "the debug form counts, and shows no row",
        );
    }
}
