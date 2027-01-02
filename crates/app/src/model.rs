// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Session state, which holds identifiers and never a row.

use std::collections::BTreeMap;
use std::num::NonZeroU64;

use zganda_domain::entity::{Account, Mailbox};
use zganda_domain::id::Id;
use zganda_domain::view::ViewDefinition;

use crate::failure::RequestFailure;
use crate::frame::{SingleKeys, TextSize};
use crate::view_model::WindowView;
use crate::window::WindowId;

/// The state of one run of the program.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    pub(crate) startup: Startup,
    pub(crate) text_size: TextSize,
    pub(crate) single_keys: SingleKeys,
    // A window holds just what a shell shows of it.
    pub(crate) windows: BTreeMap<WindowId, WindowView>,
    // How many identifiers have been given out, so that none is used twice: the store refuses a
    // view identifier that is still taken, and a late event must not reach a newer window.
    windows_made: u64,
    views_made: u64,
}

/// Where start-up is. The account and the inbox exist only once they are known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Startup {
    /// Nothing has been asked.
    #[default]
    NotStarted,
    /// The accounts are asked for.
    AskingAccounts,
    /// The inbox of this account is asked for.
    AskingInbox(Id<Account>),
    /// Windows can be opened.
    Ready {
        /// The account on show.
        account: Id<Account>,
        /// Its inbox, if it has one.
        inbox: Option<Id<Mailbox>>,
    },
    /// The store holds no account.
    NoAccount,
    /// A request of the start-up failed.
    Failed(RequestFailure),
}

impl Model {
    /// An identifier no window of this run has had.
    pub(crate) const fn new_window(&mut self) -> WindowId {
        let number = NonZeroU64::MIN
            .checked_add(self.windows_made)
            .expect("fewer than 2^64 windows are made in one run");
        self.windows_made = number.get();
        WindowId::new(number)
    }

    /// An identifier no view of this run has had.
    pub(crate) fn new_view(&mut self) -> Id<ViewDefinition> {
        self.views_made = self
            .views_made
            .checked_add(1)
            .expect("fewer than 2^64 views are made in one run");
        Id::from_raw(self.views_made).expect("a counter raised from zero is never zero")
    }
}
