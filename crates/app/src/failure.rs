// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The codes of what can fail, as closed sets. A shell owns the words.
//!
//! Each code has a name, which is shown beside the words and written to the log. A name is written
//! out here, not derived from the variant, so that renaming a variant changes no name.

/// Why a request was not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestFailure {
    /// The store could not answer.
    Store,
}

impl RequestFailure {
    /// The name of the code.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Store => "DataUnreadable",
        }
    }
}

/// Why a view shows nothing new.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewFailure {
    /// The view would hold more rows than a view of its kind may.
    TooManyRows,
    /// The open views that are lists would together hold more rows than is allowed.
    TooManyHeld,
    /// The view was not opened, as the most views are open already.
    TooManyViews,
    /// The store failed while the view was read or kept current.
    Store,
    /// The view was not opened, as the store is closed.
    Closed,
}

impl ViewFailure {
    /// The name of the code.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::TooManyRows => "TooManyRows",
            Self::TooManyHeld => "TooManyHeld",
            Self::TooManyViews => "TooManyViews",
            Self::Store => "ListUnreadable",
            Self::Closed => "Closing",
        }
    }

    /// Whether asking for the view again can mend the fault.
    #[must_use]
    pub const fn mendable(self) -> bool {
        match self {
            Self::Store | Self::TooManyViews | Self::TooManyHeld => true,
            Self::TooManyRows | Self::Closed => false,
        }
    }
}

/// Why the program could not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartFailure {
    /// The data could not be read.
    Data,
    /// Another instance has the data open.
    AlreadyRunning,
    /// The data was written by a newer version of the program.
    TooNew,
    /// The data found is not data this program can use.
    NotUsable,
    /// The system names no directory for the user's data.
    NoDataDirectory,
    /// The system started no further thread.
    Thread,
}

impl StartFailure {
    /// The name of the code.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Data => "DataUnreadable",
            Self::AlreadyRunning => "AlreadyRunning",
            Self::TooNew => "DataTooNew",
            Self::NotUsable => "DataNotUsable",
            Self::NoDataDirectory => "NoDataDirectory",
            Self::Thread => "NoThread",
        }
    }
}

/// Something that failed and leaves the program running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// The folder of the log files could not be opened.
    LogFolderNotOpened,
}

impl Notice {
    /// The name of the code.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::LogFolderNotOpened => "OpenRefused",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An array of rows, one for each variant of an enum: the variant and the value given for it.
    /// The `match` over the rows builds only while every variant of the enum has one.
    macro_rules! rows {
        ($code:ident: $($variant:ident => $value:expr),+ $(,)?) => {{
            let rows = [$(($code::$variant, $value)),+];
            for &(code, _) in &rows {
                match code {
                    $($code::$variant => {})+
                }
            }
            rows
        }};
    }

    fn view_names() -> [(ViewFailure, &'static str); 5] {
        rows!(ViewFailure:
            Store => "ListUnreadable",
            TooManyViews => "TooManyViews",
            TooManyHeld => "TooManyHeld",
            TooManyRows => "TooManyRows",
            Closed => "Closing",
        )
    }

    fn request_names() -> [(RequestFailure, &'static str); 1] {
        rows!(RequestFailure: Store => "DataUnreadable")
    }

    fn start_names() -> [(StartFailure, &'static str); 6] {
        rows!(StartFailure:
            Data => "DataUnreadable",
            AlreadyRunning => "AlreadyRunning",
            TooNew => "DataTooNew",
            NotUsable => "DataNotUsable",
            NoDataDirectory => "NoDataDirectory",
            Thread => "NoThread",
        )
    }

    fn notice_names() -> [(Notice, &'static str); 1] {
        rows!(Notice: LogFolderNotOpened => "OpenRefused")
    }

    /// The name of every code, one for each. A request the store could not answer is the same
    /// code as data that could not be read at start-up, so its name is listed once.
    fn names() -> Vec<&'static str> {
        view_names()
            .iter()
            .map(|&(code, _)| code.name())
            .chain(start_names().iter().map(|&(code, _)| code.name()))
            .chain(notice_names().iter().map(|&(code, _)| code.name()))
            .collect()
    }

    #[test]
    fn each_code_has_the_name_fixed_for_it() {
        for (code, name) in view_names() {
            assert_eq!(code.name(), name, "{code:?}");
        }
        for (code, name) in request_names() {
            assert_eq!(code.name(), name, "{code:?}");
        }
        for (code, name) in start_names() {
            assert_eq!(code.name(), name, "{code:?}");
        }
        for (code, name) in notice_names() {
            assert_eq!(code.name(), name, "{code:?}");
        }
    }

    #[test]
    fn no_two_codes_share_a_name() {
        assert_eq!(
            RequestFailure::Store.name(),
            StartFailure::Data.name(),
            "one code for data that cannot be read"
        );
        let names = names();
        for (index, name) in names.iter().enumerate() {
            assert!(
                !names.iter().skip(index + 1).any(|other| other == name),
                "two codes are named {name}"
            );
        }
    }

    #[test]
    fn a_name_is_ascii_without_spaces() {
        for name in names() {
            assert!(!name.is_empty(), "a name is not empty");
            assert!(
                name.chars().all(|character| character.is_ascii_graphic()),
                "{name:?}"
            );
        }
    }

    #[test]
    fn only_a_fault_asking_again_can_mend_is_mendable() {
        let table = rows!(ViewFailure:
            Store => true,
            TooManyViews => true,
            TooManyHeld => true,
            TooManyRows => false,
            Closed => false,
        );
        for (code, mendable) in table {
            assert_eq!(code.mendable(), mendable, "{code:?}");
        }
    }
}
