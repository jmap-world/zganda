// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the user chose about the frame of a window, which is all of it but the mail, and about
//! the text size and the keys of the whole program.
//!
//! It is what was chosen, not what is on screen: a window too small for all of it shows as much
//! as fits, and the choice stays as it was.

use crate::failure::Notice;

/// The most notices a window holds.
const NOTICES_MOST: usize = 4;

/// The frame of one window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Where the reading pane is.
    pub reading_pane: ReadingPane,
    /// Whether the tree of mailboxes shows.
    pub tree: TreePane,
    /// Whether the details panel shows.
    pub details: Details,
    /// The width of the tree of mailboxes.
    pub tree_width: Span,
    /// The width of the message list, when the reading pane is beside it.
    pub list_width: Span,
    /// The height of the message list, when the reading pane is below it. None is half of what is
    /// there, which only the window can measure.
    pub list_height: Option<Span>,
    /// What failed in this window and belongs to none of its panes, the oldest first.
    pub notices: Vec<Notice>,
}

impl Default for Frame {
    /// The frame a new window starts with.
    fn default() -> Self {
        Self {
            reading_pane: ReadingPane::Beside,
            tree: TreePane::Shown,
            details: Details::Automatic,
            tree_width: TREE_START,
            list_width: LIST_START,
            list_height: Divider::ListBelow.start(),
            notices: Vec::new(),
        }
    }
}

impl Frame {
    /// Adds a notice, unless the window shows it already.
    pub(crate) fn notify(&mut self, notice: Notice) {
        join(&mut self.notices, notice);
    }

    /// Takes a notice away, if the window shows it.
    pub(crate) fn dismiss(&mut self, notice: Notice) {
        self.notices.retain(|&shown| shown != notice);
    }
}

/// Adds `new` at the end, unless it is there already. When the list is full the oldest leaves.
fn join<T: PartialEq>(held: &mut Vec<T>, new: T) {
    if held.contains(&new) {
        return;
    }
    if held.len() >= NOTICES_MOST {
        drop(held.remove(0));
    }
    held.push(new);
}

/// Where the reading pane is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingPane {
    /// Beside the message list.
    Beside,
    /// Below the message list.
    Below,
    /// Nowhere.
    Hidden,
}

/// Whether the tree of mailboxes shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreePane {
    /// It shows.
    Shown,
    /// It does not.
    Hidden,
}

/// Whether the details panel shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Details {
    /// It shows while the window has room for it as a column.
    Automatic,
    /// The user opened it.
    Open,
    /// The user closed it.
    Closed,
}

/// A width or a height, in tenths of the grid unit of the window, which the window measures from
/// the height of its font. It is always within the bounds of the divider that made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Span(u16);

impl Span {
    /// The tenths of the unit.
    #[must_use]
    pub const fn tenths(self) -> u16 {
        self.0
    }
}

/// The width the tree of mailboxes starts with.
const TREE_START: Span = Span(150);

/// The width the message list starts with.
const LIST_START: Span = Span(220);

/// A divider, named after the pane whose size it sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Divider {
    /// Between the tree of mailboxes and the message list. It sets the width of the tree.
    Tree,
    /// Between the message list and the reading pane beside it. It sets the width of the list.
    List,
    /// Between the message list and the reading pane below it. It sets the height of the list.
    ListBelow,
}

impl Divider {
    /// The size of that many tenths of the unit, held within the smallest and the largest this
    /// divider can give its pane.
    #[must_use]
    pub fn clamp(self, tenths: u16) -> Span {
        // The largest sizes of the list only bound the number: the window is narrower than that.
        let (smallest, largest) = match self {
            Self::Tree => (100, 250),
            Self::List => (160, 2_000),
            Self::ListBelow => (80, 2_000),
        };
        Span(tenths.clamp(smallest, largest))
    }

    /// The size the pane starts with. None is half of what is there, which only the window can
    /// measure.
    #[must_use]
    pub const fn start(self) -> Option<Span> {
        match self {
            Self::Tree => Some(TREE_START),
            Self::List => Some(LIST_START),
            Self::ListBelow => None,
        }
    }
}

/// The size of the text of the whole program, which goes up and down by fixed steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct TextSize(u16);

impl Default for TextSize {
    /// The size the system gives.
    fn default() -> Self {
        Self(100)
    }
}

impl TextSize {
    /// Every size, in percent, the smallest first. They are the steps that browsers use.
    const STEPS: [u16; 8] = [80, 90, 100, 110, 125, 150, 175, 200];

    /// The next larger size, or this one if it is the largest.
    #[must_use]
    pub fn larger(self) -> Self {
        Self::STEPS
            .into_iter()
            .find(|&step| step > self.0)
            .map_or(self, Self)
    }

    /// The next smaller size, or this one if it is the smallest.
    #[must_use]
    pub fn smaller(self) -> Self {
        Self::STEPS
            .into_iter()
            .rfind(|&step| step < self.0)
            .map_or(self, Self)
    }

    /// The size in percent of the one the system gives.
    #[must_use]
    pub const fn percent(self) -> u16 {
        self.0
    }
}

/// How the text size is to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zoom {
    /// To the next larger step.
    In,
    /// To the next smaller step.
    Out,
    /// To the size the system gives.
    Reset,
}

/// Whether a key pressed alone, with no modifier, is a shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SingleKeys {
    /// It is not.
    #[default]
    Off,
    /// It is.
    On,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_starts_with_the_sizes_of_its_dividers() {
        assert_eq!(
            Frame::default(),
            Frame {
                reading_pane: ReadingPane::Beside,
                tree: TreePane::Shown,
                details: Details::Automatic,
                tree_width: Divider::Tree.clamp(150),
                list_width: Divider::List.clamp(220),
                list_height: None,
                notices: Vec::new(),
            }
        );
        assert_eq!(Divider::Tree.start().map(Span::tenths), Some(150));
        assert_eq!(Divider::List.start().map(Span::tenths), Some(220));
        assert_eq!(Divider::ListBelow.start(), None, "half of what is there");
    }

    #[test]
    fn a_divider_holds_a_size_within_its_bounds() {
        for (divider, smallest, largest) in [
            (Divider::Tree, 100, 250),
            (Divider::List, 160, 2_000),
            (Divider::ListBelow, 80, 2_000),
        ] {
            for (tenths, held) in [
                (0, smallest),
                (smallest - 1, smallest),
                (smallest, smallest),
                (smallest + 1, smallest + 1),
                (largest - 1, largest - 1),
                (largest, largest),
                (largest + 1, largest),
                (u16::MAX, largest),
            ] {
                assert_eq!(
                    divider.clamp(tenths).tenths(),
                    held,
                    "{divider:?} at {tenths}"
                );
            }
        }
    }

    #[test]
    fn the_text_size_goes_through_every_step_both_ways() {
        let steps = [80, 90, 100, 110, 125, 150, 175, 200];
        let mut size = TextSize::default();
        assert_eq!(size.percent(), 100, "the start");
        while size.smaller() != size {
            size = size.smaller();
        }

        let mut up = vec![size.percent()];
        while size.larger() != size {
            size = size.larger();
            up.push(size.percent());
        }
        assert_eq!(up, steps);

        let mut down = vec![size.percent()];
        while size.smaller() != size {
            size = size.smaller();
            down.push(size.percent());
        }
        down.reverse();
        assert_eq!(down, steps);
    }

    // There are fewer kinds of notice than the bound, so numbers stand for them.
    #[test]
    fn one_more_than_the_most_replaces_the_oldest() {
        let mut held = Vec::new();
        for new in 1..=4_u8 {
            join(&mut held, new);
        }
        assert_eq!(held, [1_u8, 2, 3, 4], "in the order they came");

        join(&mut held, 2_u8);
        assert_eq!(held, [1_u8, 2, 3, 4], "one that is there joins once");

        join(&mut held, 5_u8);
        assert_eq!(held, [2_u8, 3, 4, 5]);
    }
}

#[cfg(test)]
mod props {
    use std::collections::BTreeSet;

    use proptest::prelude::*;
    use proptest::sample::select;

    use super::*;

    proptest! {
        #[test]
        fn holding_a_size_keeps_the_order_and_is_done_once(
            divider in select(vec![Divider::Tree, Divider::List, Divider::ListBelow]),
            one in any::<u16>(),
            other in any::<u16>(),
        ) {
            let held = divider.clamp(one);
            prop_assert_eq!(divider.clamp(held.tenths()), held);
            let (small, large) = (one.min(other), one.max(other));
            prop_assert!(divider.clamp(small).tenths() <= divider.clamp(large).tenths());
        }

        #[test]
        fn a_list_of_notices_is_bounded_and_holds_each_once(
            added in proptest::collection::vec(0..8_u8, 0..20),
        ) {
            let mut held = Vec::new();
            for new in added {
                join(&mut held, new);
                prop_assert!(held.contains(&new));
                prop_assert!(held.len() <= NOTICES_MOST);
                prop_assert_eq!(held.iter().collect::<BTreeSet<_>>().len(), held.len());
            }
        }
    }
}
