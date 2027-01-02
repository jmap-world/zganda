// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The rows a list view holds: which messages or mailboxes it lists, which of some candidates are
//! in it, and which of two messages comes first in it.
//!
//! A message list is ordered by the key of `message_mailbox`: the received time, then the
//! message's identifier, so two messages received in the same nanosecond have one order. The
//! statements that list and the statements that compare both read that key, and so SQLite is the
//! one authority on the order.

use std::collections::BTreeSet;

use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::view::{
    Direction, KeywordCondition, ListView, MailboxSort, MessageSort, MessageSortKey,
};

use super::code::{id_column, id_of};
use super::count::damaged;
use crate::db::statement::Statement;
use crate::db::{Db, Value};
use crate::error::StoreError;

/// What a message list asks of a message's keywords.
#[derive(Clone, Copy)]
enum Test {
    /// Nothing.
    Any,
    /// The message carries the keyword.
    Has,
    /// The message does not carry the keyword.
    Lacks,
}

/// A message list's keyword test with the number of its keyword, 0 for a keyword that no
/// message ever carried.
#[derive(Clone, Copy)]
struct Condition {
    test: Test,
    keyword: i64,
}

impl Condition {
    /// The condition `view` asks for.
    fn of(db: &Db, view: &ListView<Message>) -> Result<Self, StoreError> {
        Ok(match view.filter().keyword() {
            None => Self {
                test: Test::Any,
                keyword: 0,
            },
            Some(KeywordCondition::Has(keyword)) => Self {
                test: Test::Has,
                keyword: keyword_number(db, keyword.as_str())?,
            },
            Some(KeywordCondition::Lacks(keyword)) => Self {
                test: Test::Lacks,
                keyword: keyword_number(db, keyword.as_str())?,
            },
        })
    }

    /// The values a statement takes up to the last, which `last` is: the mailbox, the keyword when
    /// there is a test, and `last`.
    fn values(self, mailbox: i64, last: Value<'_>) -> Vec<Value<'_>> {
        match self.test {
            Test::Any => vec![Value::Integer(mailbox), last],
            Test::Has | Test::Lacks => {
                vec![Value::Integer(mailbox), Value::Integer(self.keyword), last]
            }
        }
    }
}

/// The number of the keyword of a text, 0 when none was ever given.
fn keyword_number(db: &Db, text: &str) -> Result<i64, StoreError> {
    let found = db.query_row(Statement::KeywordId, &[Value::Text(text)], |row| {
        row.integer(0)
    })?;
    Ok(found.unwrap_or(0))
}

/// The way a message list runs.
const fn direction(sort: MessageSort) -> Direction {
    match sort.by() {
        MessageSortKey::ReceivedAt => sort.direction(),
    }
}

/// The statement that lists a message list.
const fn listing(test: Test, direction: Direction) -> Statement {
    match (test, direction) {
        (Test::Any, Direction::Ascending) => Statement::ListMessagesAscending,
        (Test::Any, Direction::Descending) => Statement::ListMessagesDescending,
        (Test::Has, Direction::Ascending) => Statement::ListMessagesHavingAscending,
        (Test::Has, Direction::Descending) => Statement::ListMessagesHavingDescending,
        (Test::Lacks, Direction::Ascending) => Statement::ListMessagesLackingAscending,
        (Test::Lacks, Direction::Descending) => Statement::ListMessagesLackingDescending,
    }
}

/// The statement that picks the candidates that are in a message list.
const fn matching_statement(test: Test, direction: Direction) -> Statement {
    match (test, direction) {
        (Test::Any, Direction::Ascending) => Statement::MatchingMessagesAscending,
        (Test::Any, Direction::Descending) => Statement::MatchingMessagesDescending,
        (Test::Has, Direction::Ascending) => Statement::MatchingMessagesHavingAscending,
        (Test::Has, Direction::Descending) => Statement::MatchingMessagesHavingDescending,
        (Test::Lacks, Direction::Ascending) => Statement::MatchingMessagesLackingAscending,
        (Test::Lacks, Direction::Descending) => Statement::MatchingMessagesLackingDescending,
    }
}

/// The bound a statement takes for at most `most` rows and one more.
fn limit(most: usize) -> i64 {
    i64::try_from(most.saturating_add(1)).unwrap_or(i64::MAX)
}

/// Reads the identifiers in column 0 of the rows `statement` returns.
fn identifiers<K>(
    db: &Db,
    statement: Statement,
    values: &[Value<'_>],
) -> Result<Vec<Id<K>>, StoreError> {
    let mut ids = Vec::new();
    db.query_each(statement, values, |row| {
        ids.push(id_of(row.integer(0)?).ok_or_else(damaged)?);
        Ok(())
    })?;
    // The vector grew by doubling and may hold twice the room it needs, which an open view keeps
    // for as long as it holds the list.
    ids.shrink_to_fit();
    Ok(ids)
}

/// The messages of `view`, in its order: at most `most`, and one more when the list is longer,
/// so that a caller learns that it is too long without the whole list being read.
///
/// # Errors
///
/// A database error.
pub(crate) fn messages(
    db: &Db,
    view: &ListView<Message>,
    most: usize,
) -> Result<Vec<Id<Message>>, StoreError> {
    let Some(mailbox) = id_column(view.filter().mailbox()) else {
        return Ok(Vec::new());
    };
    let condition = Condition::of(db, view)?;
    let statement = listing(condition.test, direction(*view.sort()));
    identifiers(
        db,
        statement,
        &condition.values(mailbox, Value::Integer(limit(most))),
    )
}

/// The messages among `candidates` that are in `view` now, in its order. A candidate named twice
/// is given once.
///
/// # Errors
///
/// A database error.
pub(crate) fn matching(
    db: &Db,
    view: &ListView<Message>,
    candidates: &[Id<Message>],
) -> Result<Vec<Id<Message>>, StoreError> {
    // An identifier SQLite cannot hold names no row, and the statement finds a candidate once for
    // each time it is named.
    let numbers: Vec<String> = candidates
        .iter()
        .filter_map(|&candidate| id_column(candidate))
        .collect::<BTreeSet<i64>>()
        .iter()
        .map(i64::to_string)
        .collect();
    let Some(mailbox) = id_column(view.filter().mailbox()).filter(|_| !numbers.is_empty()) else {
        return Ok(Vec::new());
    };
    let condition = Condition::of(db, view)?;
    let list = format!("[{}]", numbers.join(","));
    let statement = matching_statement(condition.test, direction(*view.sort()));
    identifiers(
        db,
        statement,
        &condition.values(mailbox, Value::Text(&list)),
    )
}

/// Whether `a` comes before `b` in `view`, or none when either is not in the view's mailbox.
/// The keyword test is not asked: the order is that of the mailbox's key, which any subset of
/// its messages keeps.
///
/// # Errors
///
/// A database error.
pub(crate) fn precedes(
    db: &Db,
    view: &ListView<Message>,
    a: Id<Message>,
    b: Id<Message>,
) -> Result<Option<bool>, StoreError> {
    let (Some(mailbox), Some(first), Some(second)) = (
        id_column(view.filter().mailbox()),
        id_column(a),
        id_column(b),
    ) else {
        return Ok(None);
    };
    let statement = match direction(*view.sort()) {
        Direction::Ascending => Statement::MessagePrecedesAscending,
        Direction::Descending => Statement::MessagePrecedesDescending,
    };
    db.query_row(
        statement,
        &[
            Value::Integer(mailbox),
            Value::Integer(first),
            Value::Integer(second),
        ],
        |row| Ok(row.integer(0)? != 0),
    )
}

/// The mailboxes of `view`, in its order: at most `most`, and one more when the list is longer.
///
/// # Errors
///
/// A database error.
pub(crate) fn mailboxes(
    db: &Db,
    view: &ListView<Mailbox>,
    most: usize,
) -> Result<Vec<Id<Mailbox>>, StoreError> {
    let Some(account) = id_column(view.filter().account()) else {
        return Ok(Vec::new());
    };
    match *view.sort() {
        MailboxSort::ServerOrderThenName => identifiers(
            db,
            Statement::ListMailboxes,
            &[Value::Integer(account), Value::Integer(limit(most))],
        ),
    }
}

#[cfg(test)]
mod tests {
    use zganda_domain::keyword::Keyword;
    use zganda_domain::view::{MailboxFilter, MessageFilter};

    use super::*;
    use crate::row::fixture::{database, id};

    /// A database whose message rows are left out, so that a test files messages at will.
    pub(super) fn bare() -> (tempfile::TempDir, Db) {
        let (directory, db) = database();
        db.run_script("PRAGMA foreign_keys = OFF").unwrap();
        (directory, db)
    }

    /// Files message `message` in mailbox `mailbox`, received at `seconds` and `nanos`.
    pub(super) fn file(db: &Db, mailbox: u64, message: u64, seconds: i64, nanos: i64) {
        let values = [
            Value::Integer(i64::try_from(mailbox).unwrap()),
            Value::Integer(seconds),
            Value::Integer(nanos),
            Value::Integer(i64::try_from(message).unwrap()),
            Value::Integer(1),
        ];
        let _: usize = db
            .execute(Statement::InsertMessageMailbox, &values)
            .unwrap();
    }

    /// Gives message `message` the keyword `text`.
    pub(super) fn tag(db: &Db, message: u64, text: &str) {
        let _: usize = db
            .execute(Statement::InsertKeyword, &[Value::Text(text)])
            .unwrap();
        let _: usize = db
            .execute(
                Statement::InsertMessageKeyword,
                &[
                    Value::Integer(i64::try_from(message).unwrap()),
                    Value::Text(text),
                ],
            )
            .unwrap();
    }

    pub(super) fn view(
        mailbox: u64,
        keyword: Option<KeywordCondition>,
        direction: Direction,
    ) -> ListView<Message> {
        ListView::new(
            MessageFilter::new(id(mailbox), keyword),
            MessageSort::new(MessageSortKey::ReceivedAt, direction),
        )
    }

    fn has(text: &str) -> KeywordCondition {
        KeywordCondition::Has(Keyword::typed(text).unwrap())
    }

    fn lacks(text: &str) -> KeywordCondition {
        KeywordCondition::Lacks(Keyword::typed(text).unwrap())
    }

    fn raw(ids: &[Id<Message>]) -> Vec<u64> {
        ids.iter().map(|each| each.get().get()).collect()
    }

    fn ids(raws: &[u64]) -> Vec<Id<Message>> {
        raws.iter().map(|&each| id(each)).collect()
    }

    /// Messages 5 to 9 in mailbox 10: 7 and 5 share a nanosecond, 9 is the oldest, 8 the newest.
    /// Message 6 is in mailbox 11 only.
    fn five(db: &Db) {
        file(db, 10, 7, 100, 5);
        file(db, 10, 5, 100, 5);
        file(db, 10, 9, 99, 999_999_999);
        file(db, 10, 8, 101, 0);
        file(db, 10, 6, 100, 6);
        file(db, 11, 6, 1, 0);
    }

    #[test]
    fn a_list_is_in_key_order_both_ways() {
        let (_directory, db) = bare();
        five(&db);
        let up = messages(&db, &view(10, None, Direction::Ascending), 100).unwrap();
        assert_eq!(raw(&up), vec![9, 5, 7, 6, 8], "by time, ties by identifier");
        let mut down = messages(&db, &view(10, None, Direction::Descending), 100).unwrap();
        down.reverse();
        assert_eq!(down, up, "the descending list is the exact reverse");
        assert_eq!(
            raw(&messages(&db, &view(12, None, Direction::Ascending), 100).unwrap()),
            Vec::<u64>::new(),
            "an empty mailbox"
        );
    }

    #[test]
    fn having_and_lacking_split_the_mailbox() {
        let (_directory, db) = bare();
        five(&db);
        tag(&db, 5, "$seen");
        tag(&db, 8, "$seen");
        tag(&db, 8, "work");
        for direction in [Direction::Ascending, Direction::Descending] {
            let all = messages(&db, &view(10, None, direction), 100).unwrap();
            let having = messages(&db, &view(10, Some(has("$seen")), direction), 100).unwrap();
            let lacking = messages(&db, &view(10, Some(lacks("$seen")), direction), 100).unwrap();
            let by_rank = |ids: &[Id<Message>]| -> Vec<usize> {
                ids.iter()
                    .map(|each| all.iter().position(|other| other == each).unwrap())
                    .collect()
            };
            assert_eq!(having.len(), 2, "two carry it");
            assert_eq!(lacking.len(), 3, "three do not");
            let mut together = by_rank(&having);
            together.extend(by_rank(&lacking));
            together.sort_unstable();
            assert_eq!(
                together,
                vec![0, 1, 2, 3, 4],
                "no message in both or neither"
            );
            assert!(by_rank(&having).is_sorted(), "each part keeps the order");
            assert!(by_rank(&lacking).is_sorted(), "each part keeps the order");
        }
    }

    #[test]
    fn an_unseen_keyword_has_nobody_and_lacks_nobody() {
        let (_directory, db) = bare();
        five(&db);
        assert_eq!(
            messages(
                &db,
                &view(10, Some(has("never")), Direction::Ascending),
                100
            )
            .unwrap(),
            vec![],
            "nobody has a keyword that was never given"
        );
        assert_eq!(
            raw(&messages(
                &db,
                &view(10, Some(lacks("never")), Direction::Ascending),
                100
            )
            .unwrap()),
            vec![9, 5, 7, 6, 8],
            "everybody lacks it, so no message is left out"
        );
        let all = ids(&[5, 6, 7, 8, 9]);
        assert_eq!(
            matching(
                &db,
                &view(10, Some(has("never")), Direction::Ascending),
                &all
            )
            .unwrap(),
            vec![],
            "none of the candidates has it"
        );
        assert_eq!(
            raw(&matching(
                &db,
                &view(10, Some(lacks("never")), Direction::Ascending),
                &all
            )
            .unwrap()),
            vec![9, 5, 7, 6, 8],
            "all of them lack it"
        );
    }

    #[test]
    fn matching_gives_only_candidates_in_the_view_in_its_order() {
        let (_directory, db) = bare();
        five(&db);
        tag(&db, 5, "$seen");
        tag(&db, 6, "$seen");
        // 6 is in the mailbox, 77 in none, and 5 is named twice.
        let candidates = ids(&[8, 5, 77, 6, 5, 9]);
        let up = view(10, None, Direction::Ascending);
        assert_eq!(
            raw(&matching(&db, &up, &candidates).unwrap()),
            vec![9, 5, 6, 8],
            "the candidates in the mailbox, once each, oldest first"
        );
        assert_eq!(
            raw(&matching(&db, &view(10, None, Direction::Descending), &candidates).unwrap()),
            vec![8, 6, 5, 9],
            "newest first"
        );
        assert_eq!(
            raw(&matching(
                &db,
                &view(10, Some(has("$seen")), Direction::Ascending),
                &candidates
            )
            .unwrap()),
            vec![5, 6],
            "those that carry the keyword"
        );
        assert_eq!(
            raw(&matching(
                &db,
                &view(10, Some(lacks("$seen")), Direction::Descending),
                &candidates
            )
            .unwrap()),
            vec![8, 9],
            "those that do not"
        );
        assert_eq!(matching(&db, &up, &[]).unwrap(), vec![], "no candidate");
    }

    /// Account 1's mailboxes, whose identifiers run against both the sort order and the names,
    /// and one of account 2. The collation puts "apple", "éclair" and "Zebra" in that order, and
    /// binary comparison puts them in another one ("Zebra", "apple", "éclair"); two mailboxes are
    /// named "Zebra".
    fn display_mailboxes(db: &Db) {
        db.run_script(
            "INSERT INTO mailbox (id, account, name, sort_order, rights, subscription) VALUES
                 (5, 1, 'a', 1, 0, 1), (70, 1, 'éclair', 0, 0, 1), (80, 1, 'Zebra', 0, 0, 1),
                 (85, 1, 'Zebra', 0, 0, 1), (90, 1, 'apple', 0, 0, 1), (100, 1, 'zz', -3, 0, 1),
                 (50, 2, 'a', -9, 0, 1)",
        )
        .unwrap();
    }

    #[test]
    fn mailboxes_are_in_display_order_then_identifier() {
        let (_directory, db) = bare();
        display_mailboxes(&db);
        let view = ListView::new(MailboxFilter::new(id(1)), MailboxSort::ServerOrderThenName);
        let listed = mailboxes(&db, &view, 100).unwrap();
        assert_eq!(
            listed
                .iter()
                .map(|each| each.get().get())
                .collect::<Vec<_>>(),
            vec![100, 90, 70, 80, 85, 5],
            "by sort order, then name in the collation, then identifier; another account's \
             mailbox is not listed"
        );
    }

    #[test]
    fn a_mailbox_list_reads_one_past_its_bound_and_no_more() {
        let (_directory, db) = bare();
        display_mailboxes(&db);
        let view = ListView::new(MailboxFilter::new(id(1)), MailboxSort::ServerOrderThenName);
        let lengths: Vec<usize> = [0, 2, 5, 6, 100]
            .into_iter()
            .map(|most| mailboxes(&db, &view, most).unwrap().len())
            .collect();
        assert_eq!(
            lengths,
            vec![1, 3, 6, 6, 6],
            "one more than the bound, or all of them"
        );
    }

    #[test]
    fn a_listing_reads_one_past_its_bound_and_no_more() {
        let (_directory, db) = bare();
        for message in 1..=10 {
            file(&db, 10, message, i64::try_from(message).unwrap(), 0);
            file(&db, 11, message, i64::try_from(message).unwrap(), 0);
        }
        let list = view(10, None, Direction::Ascending);
        assert_eq!(messages(&db, &list, 4).unwrap().len(), 5, "one more than 4");
        assert_eq!(
            messages(&db, &list, 10).unwrap().len(),
            10,
            "all of them, no more"
        );
        assert_eq!(
            messages(&db, &list, 0).unwrap().len(),
            1,
            "one more than none"
        );
        let lacking = view(10, Some(lacks("none")), Direction::Descending);
        assert_eq!(
            messages(&db, &lacking, 4).unwrap().len(),
            5,
            "also with a test"
        );
    }
}

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use proptest::test_runner::{Config, TestRunner, contextualize_config};

    use zganda_domain::keyword::Keyword;

    use super::tests::{bare, file, tag, view};
    use super::*;
    use crate::row::fixture::id;

    /// The cases the property runs in the fast group, which the environment replaces. A case
    /// compares every pair of up to twelve messages twice, each with a statement of its own.
    const CASES: u32 = 128;

    // One database serves every case, which empties the mailbox first: making a database costs
    // more than a case does. The question about candidates is held to the listing as well: asked
    // of every message in any order, it must give the listing, for each direction and each
    // keyword test.
    #[test]
    fn listing_and_comparing_agree() {
        let (_directory, db) = bare();
        let shapes =
            proptest::collection::vec((0_i64..3, 0_i64..3, any::<bool>(), any::<u8>()), 0..12);
        TestRunner::new(contextualize_config(Config::with_cases(CASES)))
            .run(&shapes, |keys| {
                db.run_script("DELETE FROM message_mailbox; DELETE FROM message_keyword")
                    .unwrap();
                let mut asked: Vec<(u8, Id<Message>)> = Vec::new();
                for (index, (seconds, nanos, seen, order)) in keys.iter().enumerate() {
                    let message = u64::try_from(index).unwrap().saturating_add(1);
                    file(&db, 10, message, *seconds, *nanos);
                    if *seen {
                        tag(&db, message, "$seen");
                    }
                    asked.push((*order, id(message)));
                }
                asked.sort_unstable();
                let candidates: Vec<Id<Message>> = asked.iter().map(|(_, each)| *each).collect();
                let seen = || Keyword::typed("$seen").unwrap();
                for direction in [Direction::Ascending, Direction::Descending] {
                    let list = view(10, None, direction);
                    let listed = messages(&db, &list, 100).unwrap();
                    prop_assert_eq!(listed.len(), keys.len(), "every message is listed");
                    for (i, x) in listed.iter().enumerate() {
                        for (j, y) in listed.iter().enumerate() {
                            prop_assert_eq!(
                                precedes(&db, &list, *x, *y).unwrap(),
                                Some(i < j),
                                "the pair {} and {} in {:?}",
                                i,
                                j,
                                direction
                            );
                        }
                    }
                    for test in [
                        None,
                        Some(KeywordCondition::Has(seen())),
                        Some(KeywordCondition::Lacks(seen())),
                    ] {
                        let tested = view(10, test.clone(), direction);
                        prop_assert_eq!(
                            matching(&db, &tested, &candidates).unwrap(),
                            messages(&db, &tested, 100).unwrap(),
                            "every message asked about gives the listing: {:?} {:?}",
                            direction,
                            test
                        );
                    }
                }
                Ok(())
            })
            .unwrap();
    }
}
