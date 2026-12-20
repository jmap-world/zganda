// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The lazy list state driven by the shared list diffs, with rows looked up, requests taken and
//! answers delivered between the diffs, as a view and a source would.

#[cfg(test)]
mod props {
    use std::collections::{BTreeMap, BTreeSet, VecDeque};
    use std::num::NonZeroUsize;

    use proptest::prelude::*;
    use zganda_domain::diff::{ListDiff, Reset, apply};
    use zganda_domain::id::Id;
    use zganda_models::list::{ListState, Lookup};
    use zganda_models::port::Request;
    use zganda_testkit::generators::diff::long_list_and_fitting_diffs;

    /// A row's content as the source gives it: its identifier and how many times it changed, so
    /// that content read before a change differs from content read after it.
    type Content = (Id<()>, u32);

    /// What happens before a diff: rows looked up, each drawn as a number scaled into the list or
    /// one past its end; whether the view takes a request; and whether the source answers the
    /// oldest request it holds.
    type Turn = (Vec<u32>, bool, bool);

    /// More turns than the generator draws diffs, so that every diff has one before it.
    const TURNS: usize = 32;

    /// The longest starting list. Long enough that a run of rows lands away from both ends and
    /// past the small bounds drawn below; short enough that the rows a case looks up and the
    /// runs its diffs change often meet, so that answers race changes. The source and the check
    /// search the list for each row they name, which a longer list would make slow.
    const MOST_ROWS: u32 = 256;

    fn turns() -> impl Strategy<Value = Vec<Turn>> {
        proptest::collection::vec(
            (
                proptest::collection::vec(any::<u32>(), 0..=4),
                any::<bool>(),
                any::<bool>(),
            ),
            TURNS,
        )
    }

    fn index(raw: u32, len: usize) -> usize {
        let wide = usize::try_from(raw).expect("a u32 fits in a usize");
        let past_end = len.checked_add(1).expect("a drawn list's length");
        wide.checked_rem(past_end)
            .expect("one past the end is not zero")
    }

    fn reset(ids: Vec<Id<()>>) -> ListDiff<()> {
        ListDiff::Reset(Reset::new(ids).expect("a short list is at most the most rows"))
    }

    /// The source of rows: the list as it is, and how many times each identifier changed.
    #[derive(Default)]
    struct Source {
        list: Vec<Id<()>>,
        changes: BTreeMap<Id<()>, u32>,
    }

    impl Source {
        fn apply(&mut self, diff: &ListDiff<()>) {
            if let ListDiff::Changed(changed) = diff {
                let at = usize::try_from(changed.at().get()).expect("a short list's row");
                let count = usize::try_from(changed.count().get()).expect("a short list's count");
                let end = at.checked_add(count).expect("a short run");
                for id in &self.list[at..end] {
                    let times = self.changes.entry(*id).or_default();
                    *times = times.checked_add(1).expect("a short run of changes");
                }
            }
            apply(&mut self.list, diff).expect("the generator's diffs fit");
        }

        fn content(&self, id: Id<()>) -> Content {
            (id, self.changes.get(&id).copied().unwrap_or_default())
        }

        /// The rows `request` names that are still listed, as they are now.
        fn answer(&self, request: &Request<()>) -> Vec<(Id<()>, Content)> {
            request
                .ids()
                .iter()
                .filter(|id| self.list.contains(id))
                .map(|id| (*id, self.content(*id)))
                .collect()
        }
    }

    /// A view and a source around one list state.
    struct Run {
        state: ListState<(), Content>,
        source: Source,
        in_flight: VecDeque<Request<()>>,
        /// The identifiers looked up and still listed, by the state's own account: a removal or
        /// a reset forgets them, as it forgets their rows and asks.
        looked: BTreeSet<Id<()>>,
    }

    impl Run {
        fn new(state: ListState<(), Content>, start: Vec<Id<()>>) -> Self {
            let mut run = Self {
                state,
                source: Source::default(),
                in_flight: VecDeque::new(),
                looked: BTreeSet::new(),
            };
            run.diff(&reset(start));
            run
        }

        fn diff(&mut self, diff: &ListDiff<()>) {
            match diff {
                ListDiff::Removed(removed) => {
                    let at = usize::try_from(removed.at().get()).expect("a short list's row");
                    let count =
                        usize::try_from(removed.count().get()).expect("a short list's count");
                    let end = at.checked_add(count).expect("a short run");
                    for id in &self.source.list[at..end] {
                        let _: bool = self.looked.remove(id);
                    }
                }
                ListDiff::Reset(_) => self.looked.clear(),
                ListDiff::Inserted(_) | ListDiff::Moved(_) | ListDiff::Changed(_) => {}
            }
            let _scheduled: bool = self.state.apply(diff);
            self.source.apply(diff);
        }

        fn turn(&mut self, (rows, take, deliver): &Turn) {
            for raw in rows {
                let at = index(*raw, self.state.len());
                let listed = self.source.list.get(at).copied();
                let (lookup, _) = self.state.lookup(at);
                assert_eq!(
                    matches!(lookup, Lookup::Outside),
                    listed.is_none(),
                    "a row is outside exactly when it is past the list's end",
                );
                if let Some(id) = listed {
                    let _: bool = self.looked.insert(id);
                }
            }
            if *take && let Some(request) = self.state.take_request() {
                self.in_flight.push_back(request);
            }
            if *deliver && let Some(request) = self.in_flight.pop_front() {
                drop(self.state.answer(self.source.answer(&request)));
            }
        }

        /// Answers every request in flight, then one more naming every row still asked for.
        fn settle(&mut self) {
            while let Some(request) = self.in_flight.pop_front() {
                drop(self.state.answer(self.source.answer(&request)));
            }
            if let Some(request) = self.state.take_request() {
                drop(self.state.answer(self.source.answer(&request)));
            }
        }
    }

    fn bound() -> impl Strategy<Value = NonZeroUsize> {
        (1_usize..=8).prop_map(|most| NonZeroUsize::new(most).expect("drawn from one up"))
    }

    proptest! {
        #[test]
        fn the_cache_and_the_asks_stay_within_their_bounds(
            (start, diffs) in long_list_and_fitting_diffs(MOST_ROWS),
            turns in turns(),
            cache in bound(),
            asked in bound(),
        ) {
            let mut run = Run::new(ListState::with_bounds(cache, asked), start);
            for (diff, turn) in diffs.iter().zip(&turns) {
                run.turn(turn);
                prop_assert!(run.state.cached_len() <= cache.get(), "cache over its bound");
                prop_assert!(run.state.asked_len() <= asked.get(), "asks over their bound");
                run.diff(diff);
                prop_assert!(run.state.cached_len() <= cache.get(), "cache over its bound");
                prop_assert!(run.state.asked_len() <= asked.get(), "asks over their bound");
            }
        }

        #[test]
        fn every_asked_listed_row_ends_cached_or_asked_once_the_source_answers(
            (start, diffs) in long_list_and_fitting_diffs(MOST_ROWS),
            turns in turns(),
        ) {
            let mut run = Run::new(ListState::new(), start);
            for (diff, turn) in diffs.iter().zip(&turns) {
                run.turn(turn);
                run.diff(diff);
            }
            run.settle();
            prop_assert_eq!(run.state.asked_len(), 0, "every ask is answered");
            let looked: Vec<Id<()>> = run.looked.iter().copied().collect();
            for id in looked {
                let at = run
                    .source
                    .list
                    .iter()
                    .position(|listed| *listed == id)
                    .expect("a looked-up identifier is still listed");
                let content = run.source.content(id);
                let (lookup, _) = run.state.lookup(at);
                prop_assert_eq!(
                    lookup,
                    Lookup::Loaded(&content),
                    "row {} shows its current content",
                    at,
                );
            }
        }
    }
}
