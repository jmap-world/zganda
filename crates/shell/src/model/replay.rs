// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Replays one change to a model's state between the Qt calls that bracket it.
//!
//! Qt and the model tester call `rowCount` and `data` from inside `beginInsertRows`,
//! `endInsertRows` and their relatives, and `data` borrows the state. So no borrow of the state
//! may be held across a Qt call: [`replay`] reads the bracket under a shared borrow and drops it,
//! makes the first call, changes the state under a mutable borrow and drops it, then makes the
//! last call.

use core::cell::RefCell;
use core::fmt;
use core::pin::Pin;

use zganda_domain::diff::ListDiff;
use zganda_models::bracket::Bracket;
use zganda_models::list::ListState;

/// One of the two Qt calls around a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// The call before the change: `beginInsertRows` and its relatives. A change of content has
    /// none, as Qt is told of it after.
    Begin(Bracket),
    /// The call after the change: `endInsertRows` and its relatives, or `dataChanged`.
    End(Bracket),
}

/// How [`replay`] reaches one kind of model: its state, and its Qt calls.
///
/// The Qt calls are a function of the model's own, so that a model keeps them private: `replay`
/// is then the one caller, and it makes them in matched pairs.
pub struct Replayer<M, S> {
    /// The model's state, which only the model's own thread touches.
    pub state: fn(&M) -> &RefCell<S>,
    /// Makes the Qt call `signal` names. Returns `false` only for a `Begin` of a move that Qt
    /// refuses, after which no `End` follows.
    pub signal: fn(Pin<&mut M>, Signal) -> bool,
}

/// Written by hand, as the derived form would ask `M` and `S` for `Debug`.
impl<M, S> fmt::Debug for Replayer<M, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Replayer").finish_non_exhaustive()
    }
}

/// Changes the state of `model` by `apply`, between the Qt calls of the bracket `bracket` reads
/// from the state before the change. Returns what `apply` returns.
///
/// # Panics
///
/// When Qt refuses a move, which a bracket made from a diff that fits never asks for: the model
/// and its views would part.
pub fn replay<M, S, T>(
    mut model: Pin<&mut M>,
    replayer: &Replayer<M, S>,
    bracket: impl FnOnce(&S) -> Bracket,
    apply: impl FnOnce(&mut S) -> T,
) -> T {
    let chosen = bracket(&(replayer.state)(&model).borrow());
    assert!(
        (replayer.signal)(model.as_mut(), Signal::Begin(chosen)),
        "Qt refused the move {chosen:?}, which fits the list",
    );
    let applied = apply(&mut (replayer.state)(&model).borrow_mut());
    let _: bool = (replayer.signal)(model, Signal::End(chosen));
    applied
}

/// The runs of adjacent rows in `rows`, which are in rising order, as each run's first and last
/// row: one `dataChanged` for each run tells the views of every row in it.
#[must_use]
pub fn runs(rows: &[usize]) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    for &row in rows {
        match found.last_mut() {
            Some((_, last)) if last.checked_add(1) == Some(row) => *last = row,
            Some(_) | None => found.push((row, row)),
        }
    }
    found
}

/// Replays `diff` into a model whose state is a [`ListState`]. Returns whether the list asked
/// for rows, so that the caller schedules a request.
///
/// # Panics
///
/// When `diff` does not fit the list, as [`ListState::bracket`] does: the list and its diffs have
/// parted, and nothing the model shows can be trusted.
#[must_use = "a request may need to be scheduled"]
pub fn replay_list<M, K, R>(
    model: Pin<&mut M>,
    replayer: &Replayer<M, ListState<K, R>>,
    diff: &ListDiff<K>,
) -> bool {
    replay(
        model,
        replayer,
        |state| state.bracket(diff),
        |state| state.apply(diff),
    )
}
