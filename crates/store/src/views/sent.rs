// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a view sends, and why a view ends or is not opened.
//!
//! These types mirror what the models' ports take, which the store may not name. The `Debug` of
//! each type that carries entities is written by hand: it shows a diff, a number of rows and
//! whether an entity is there, never an entity's content, which may be private.

use core::fmt;

use zganda_domain::diff::{ListDiff, RecordDiff};
use zganda_domain::id::Id;
use zganda_domain::kind::Kind;

use crate::error::DatabaseClass;

/// A row: the entity, or the fault of the one row that could not be read.
pub type Fetched<K> = Result<K, RowFault>;

/// A stored row that is not a valid entity. The view goes on without it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowFault {
    /// The kind of entity the row holds.
    pub kind: Kind,
    /// The entity's identifier.
    pub id: u64,
}

/// What a lazy list sends, in one ordered stream.
pub enum ListSent<K> {
    /// A change to the list's rows.
    Diff(ListDiff<K>),
    /// Rows that were asked for, each with the identifier it was asked for under.
    Rows(Vec<(Id<K>, Fetched<K>)>),
}

/// Written by hand so that it asks nothing of `K` and shows rows by their number only.
impl<K> fmt::Debug for ListSent<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Diff(diff) => f.debug_tuple("Diff").field(diff).finish(),
            Self::Rows(rows) => f.debug_struct("Rows").field("count", &rows.len()).finish(),
        }
    }
}

/// What an eager list sends: a diff with the row of every identifier it inserts, changes or
/// resets to.
pub struct EagerSent<K> {
    /// The change to the list's identifiers.
    pub diff: ListDiff<K>,
    /// The row of each identifier the diff inserts, changes or resets to.
    pub rows: Vec<(Id<K>, Fetched<K>)>,
}

/// Written by hand so that it asks nothing of `K` and shows rows by their number only.
impl<K> fmt::Debug for EagerSent<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EagerSent")
            .field("diff", &self.diff)
            .field("rows", &self.rows.len())
            .finish()
    }
}

/// What a record sends: the diff, and the entity when it is present.
pub struct RecordSent<K> {
    /// The change to the record.
    pub diff: RecordDiff,
    /// The entity as it now is, or `None` when it is absent.
    pub entity: Option<Fetched<K>>,
}

/// What a record's entity shows of itself in `Debug`: whether it is there, and no content.
struct Entity(Option<bool>);

impl fmt::Debug for Entity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            Some(true) => "Present",
            Some(false) => "Unreadable",
            None => "Absent",
        })
    }
}

/// Written by hand so that it asks nothing of `K` and shows no content.
impl<K> fmt::Debug for RecordSent<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let entity = Entity(self.entity.as_ref().map(Result::is_ok));
        f.debug_struct("RecordSent")
            .field("diff", &self.diff)
            .field("entity", &entity)
            .finish()
    }
}

/// Why the views thread ended a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewFault {
    /// The view would hold more rows than its kind may.
    TooManyRows {
        /// The most rows a view of its kind holds.
        most: usize,
    },
    /// The open lists together would hold more identifiers than they may.
    TooManyHeld {
        /// The most identifiers the open lists hold together.
        most: usize,
    },
    /// SQLite or the file system failed while the view was read or kept current.
    Database {
        /// What kind of failure the result code names.
        class: DatabaseClass,
        /// SQLite's extended result code, or 0 when the failure did not come from SQLite.
        code: i32,
    },
    /// A store error that is not the database's, which no read of a view is expected to give: a
    /// damaged key is reported as a database of class `Corrupt`, and the other errors belong to
    /// opening a file, to a batch or to reading one stored entity.
    Store,
}

/// Why a view was not opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum OpenError {
    /// A view is open under that identifier already.
    #[error("a view is already open under that identifier")]
    AlreadyOpen,
    /// The most views are open.
    #[error("the most views are open")]
    TooManyViews,
    /// The store was closed, or its views thread has ended.
    #[error("the store is closed")]
    Closed,
}

#[cfg(test)]
mod tests {
    use zganda_domain::diff::{Presence, Reset};

    use super::*;

    /// Stands for an entity whose own `Debug` shows its content, as a derived one does.
    struct Subjected {
        subject: &'static str,
    }

    impl fmt::Debug for Subjected {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.subject)
        }
    }

    const SUBJECT: &str = "the known subject";

    fn id(raw: u64) -> Id<Subjected> {
        Id::from_raw(raw).expect("a test identifier is not zero")
    }

    fn row() -> Subjected {
        Subjected { subject: SUBJECT }
    }

    #[test]
    fn debug_of_what_a_view_sends_shows_no_content() {
        let rows = ListSent::Rows(vec![
            (id(1), Ok(row())),
            (
                id(2),
                Err(RowFault {
                    kind: Kind::Message,
                    id: 2,
                }),
            ),
        ]);
        let eager = EagerSent {
            diff: ListDiff::Reset(Reset::new(vec![id(1)]).expect("a short list")),
            rows: vec![(id(1), Ok(row()))],
        };
        let record = RecordSent {
            diff: RecordDiff::Reset(Presence::Present),
            entity: Some(Ok(row())),
        };
        let shown = [
            format!("{rows:?}"),
            format!("{eager:?}"),
            format!("{record:?}"),
        ];
        for text in &shown {
            assert!(!text.contains("subject"), "shows no content: {text}");
            assert!(!text.contains(SUBJECT), "shows no content: {text}");
        }
        assert_eq!(shown[0], "Rows { count: 2 }", "rows by their number");
        assert!(shown[1].contains("rows: 1"), "the count: {}", shown[1]);
        assert!(shown[1].contains("Reset"), "the diff: {}", shown[1]);
        assert_eq!(
            shown[2], "RecordSent { diff: Reset(Present), entity: Present }",
            "an entity that is there"
        );
        let absent = RecordSent::<Subjected> {
            diff: RecordDiff::Changed,
            entity: None,
        };
        assert_eq!(
            format!("{absent:?}"),
            "RecordSent { diff: Changed, entity: Absent }",
            "no entity"
        );
        let unreadable = RecordSent::<Subjected> {
            diff: RecordDiff::Changed,
            entity: Some(Err(RowFault {
                kind: Kind::Message,
                id: 7,
            })),
        };
        assert_eq!(
            format!("{unreadable:?}"),
            "RecordSent { diff: Changed, entity: Unreadable }",
            "an entity that could not be read"
        );
        let diff = ListSent::<Subjected>::Diff(ListDiff::Reset(
            Reset::new(vec![id(1)]).expect("a short list"),
        ));
        assert!(format!("{diff:?}").starts_with("Diff("), "a diff as itself");
    }

    #[test]
    fn a_message_of_an_open_error_quotes_nothing() {
        for error in [
            OpenError::AlreadyOpen,
            OpenError::TooManyViews,
            OpenError::Closed,
        ] {
            let text = error.to_string();
            assert!(!text.is_empty(), "{error:?} has a message");
            assert!(
                !text
                    .chars()
                    .any(|c| c.is_ascii_digit() || c == '"' || c == '\''),
                "{error:?} shows no number or quote: {text}"
            );
        }
    }
}
