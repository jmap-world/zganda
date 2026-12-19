// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The counts of a mailbox's messages, and of those that carry each keyword.
//!
//! The statement group that writes or deletes a message keeps the counts: it moves them from
//! what the message was to what it is, so that a count is never worked out from the messages
//! when it is read. A pair of a mailbox and a keyword is counted in a row of its own, and the
//! pair of a mailbox and keyword 0 is the mailbox's own count.

use std::collections::BTreeSet;

use zganda_domain::number::Count;
use zganda_domain::view::{AggregateDefinition, KeywordCondition};

use super::code::id_column;
use crate::db::statement::{CountStatement, Statement};
use crate::db::{Db, Value};
use crate::error::{DatabaseClass, StoreError};

/// The mailboxes a message is filed in and the keywords it carries.
pub(crate) struct Filing {
    /// The columns of the mailboxes.
    pub(crate) mailboxes: BTreeSet<i64>,
    /// The texts of the keywords.
    pub(crate) keywords: BTreeSet<String>,
}

/// Which way a count moves.
#[derive(Clone, Copy)]
enum Step {
    Raise,
    Lower,
}

/// Moves the counts from what a message was to what it is; either may be empty.
///
/// A message's pairs are every mailbox with every keyword, and every mailbox alone. Each pair of
/// `before` that is not in `after` is lowered and each pair of `after` that is not in `before`
/// is raised, so a message that did not change runs no statement, and one keyword gained in
/// `M` mailboxes writes `M` counts.
///
/// # Errors
///
/// `Database` when SQLite fails, with class `Corrupt` when a count to lower has no row, which
/// only a file changed by another program holds.
pub(crate) fn keep(db: &Db, before: &Filing, after: &Filing) -> Result<(), StoreError> {
    move_pairs(db, Step::Lower, before, after)?;
    move_pairs(db, Step::Raise, after, before)
}

/// Moves by `step` the count of each pair of `held` that `other` does not hold.
fn move_pairs(db: &Db, step: Step, held: &Filing, other: &Filing) -> Result<(), StoreError> {
    for &mailbox in &held.mailboxes {
        let also_there = other.mailboxes.contains(&mailbox);
        if !also_there {
            move_mailbox(db, step, mailbox)?;
        }
        for keyword in &held.keywords {
            if !(also_there && other.keywords.contains(keyword)) {
                move_keyword(db, step, mailbox, keyword)?;
            }
        }
    }
    Ok(())
}

/// Moves the count of the messages a mailbox holds.
fn move_mailbox(db: &Db, step: Step, mailbox: i64) -> Result<(), StoreError> {
    let values = [Value::Integer(mailbox)];
    match step {
        Step::Raise => db
            .execute(Statement::Count(CountStatement::RaiseMailboxCount), &values)
            .map(drop),
        Step::Lower => lower(
            db,
            Statement::Count(CountStatement::LowerMailboxCount),
            Statement::Count(CountStatement::DeleteMailboxCount),
            &values,
        ),
    }
}

/// Moves the count of a mailbox's messages that carry `keyword`, which is a text in the
/// keyword table.
fn move_keyword(db: &Db, step: Step, mailbox: i64, keyword: &str) -> Result<(), StoreError> {
    let values = [Value::Integer(mailbox), Value::Text(keyword)];
    match step {
        Step::Raise => {
            let written =
                db.execute(Statement::Count(CountStatement::RaiseKeywordCount), &values)?;
            // The keyword's row was written before the message was given the keyword, so a
            // count that finds no row to name is a bug, not a damaged file.
            let _: usize = Some(written)
                .filter(|rows| *rows > 0)
                .expect("the keyword row exists before its count is raised");
            Ok(())
        }
        Step::Lower => lower(
            db,
            Statement::Count(CountStatement::LowerKeywordCount),
            Statement::Count(CountStatement::DeleteKeywordCount),
            &values,
        ),
    }
}

/// Takes one from a count, or deletes its row when the count is one. A count with no row has no
/// message to lose, so the counts are damaged.
fn lower(
    db: &Db,
    take_one: Statement,
    delete: Statement,
    values: &[Value<'_>],
) -> Result<(), StoreError> {
    if db.execute(take_one, values)? > 0 || db.execute(delete, values)? > 0 {
        return Ok(());
    }
    Err(damaged())
}

/// The error of counts that the messages do not explain.
pub(super) const fn damaged() -> StoreError {
    StoreError::Database {
        class: DatabaseClass::Corrupt,
        code: 0_i32,
    }
}

/// The count `count` asks for: one row, or one row less another for `Lacks`.
///
/// # Errors
///
/// `Database` when SQLite fails, with class `Corrupt` when the rows hold a number no count can
/// be, which only a file changed by another program holds.
pub fn read(db: &Db, count: &AggregateDefinition) -> Result<Count, StoreError> {
    let AggregateDefinition::MessageCount(filter) = count;
    let Some(mailbox) = id_column(filter.mailbox()) else {
        return Ok(Count::new(0));
    };
    let number = match filter.keyword() {
        None => mailbox_count(db, mailbox)?,
        Some(KeywordCondition::Has(keyword)) => keyword_count(db, mailbox, keyword.as_str())?,
        Some(KeywordCondition::Lacks(keyword)) => mailbox_count(db, mailbox)?
            .checked_sub(keyword_count(db, mailbox, keyword.as_str())?)
            .ok_or_else(damaged)?,
    };
    Ok(Count::new(number))
}

/// The messages a mailbox holds.
fn mailbox_count(db: &Db, mailbox: i64) -> Result<u64, StoreError> {
    counted(db.query_row(
        Statement::Count(CountStatement::ReadMailboxCount),
        &[Value::Integer(mailbox)],
        |row| row.integer(0),
    )?)
}

/// The messages of a mailbox that carry the keyword of a text.
fn keyword_count(db: &Db, mailbox: i64, keyword: &str) -> Result<u64, StoreError> {
    counted(db.query_row(
        Statement::Count(CountStatement::ReadKeywordCount),
        &[Value::Integer(mailbox), Value::Text(keyword)],
        |row| row.integer(0),
    )?)
}

/// The number a row held, 0 for no row.
fn counted(found: Option<i64>) -> Result<u64, StoreError> {
    found.map_or(Ok(0), |number| {
        u64::try_from(number).map_err(|_negative| damaged())
    })
}

#[cfg(test)]
mod tests {
    use zganda_domain::keyword::Keyword;
    use zganda_domain::view::MessageFilter;

    use super::*;
    use crate::row::fixture::{database, id, past_sql};

    /// The statements that write or read a count.
    const COUNT_STATEMENTS: [Statement; 8] = [
        Statement::Count(CountStatement::RaiseMailboxCount),
        Statement::Count(CountStatement::LowerMailboxCount),
        Statement::Count(CountStatement::DeleteMailboxCount),
        Statement::Count(CountStatement::RaiseKeywordCount),
        Statement::Count(CountStatement::LowerKeywordCount),
        Statement::Count(CountStatement::DeleteKeywordCount),
        Statement::Count(CountStatement::ReadMailboxCount),
        Statement::Count(CountStatement::ReadKeywordCount),
    ];

    /// A database with the keywords `$seen`, `work` and `$flagged`, numbered 1 to 3.
    fn counted() -> (tempfile::TempDir, Db) {
        let (directory, db) = database();
        db.run_script("INSERT INTO keyword (name) VALUES ('$seen'), ('work'), ('$flagged')")
            .unwrap();
        (directory, db)
    }

    fn filing(mailboxes: &[i64], keywords: &[&str]) -> Filing {
        Filing {
            mailboxes: mailboxes.iter().copied().collect(),
            keywords: keywords.iter().map(|text| (*text).to_owned()).collect(),
        }
    }

    fn nothing() -> Filing {
        filing(&[], &[])
    }

    /// Every row of the counts table: mailbox, keyword and number of messages.
    fn rows(db: &Db) -> Vec<[i64; 3]> {
        db.test_rows("SELECT mailbox, keyword, messages FROM mailbox_count ORDER BY 1, 2")
            .unwrap()
            .into_iter()
            .map(|row| {
                let numbers: Vec<i64> = row
                    .iter()
                    .map(|value| {
                        value
                            .trim_start_matches("Integer(")
                            .trim_end_matches(')')
                            .parse()
                            .unwrap()
                    })
                    .collect();
                [numbers[0], numbers[1], numbers[2]]
            })
            .collect()
    }

    /// The count statements `work` ran.
    fn ran(db: &Db, work: impl FnOnce()) -> Vec<Statement> {
        for statement in COUNT_STATEMENTS {
            let _: crate::db::Counters = db.counters(statement).unwrap();
        }
        work();
        COUNT_STATEMENTS
            .into_iter()
            .filter(|statement| db.counters(*statement).unwrap().vm_steps > 0_i32)
            .collect()
    }

    fn count_of(db: &Db, mailbox: u64, keyword: Option<KeywordCondition>) -> Count {
        read(
            db,
            &AggregateDefinition::MessageCount(MessageFilter::new(id(mailbox), keyword)),
        )
        .unwrap()
    }

    fn has(text: &str) -> KeywordCondition {
        KeywordCondition::Has(Keyword::typed(text).unwrap())
    }

    fn lacks(text: &str) -> KeywordCondition {
        KeywordCondition::Lacks(Keyword::typed(text).unwrap())
    }

    #[test]
    fn a_new_message_raises_each_pair() {
        let (_directory, db) = counted();
        keep(&db, &nothing(), &filing(&[10, 11], &["$seen", "work"])).unwrap();
        assert_eq!(
            rows(&db),
            [
                [10, 0, 1],
                [10, 1, 1],
                [10, 2, 1],
                [11, 0, 1],
                [11, 1, 1],
                [11, 2, 1]
            ]
        );
    }

    #[test]
    fn an_unchanged_message_runs_no_count_statement() {
        let (_directory, db) = counted();
        let same = filing(&[10, 11], &["$seen", "work"]);
        keep(&db, &nothing(), &same).unwrap();
        let ran = ran(&db, || keep(&db, &same, &same).unwrap());
        assert_eq!(ran, Vec::<Statement>::new());
    }

    #[test]
    fn a_lost_keyword_lowers_its_pair_and_no_other() {
        let (_directory, db) = counted();
        let both = filing(&[10], &["$seen", "work"]);
        keep(&db, &nothing(), &both).unwrap();
        keep(&db, &nothing(), &both).unwrap();
        keep(&db, &both, &filing(&[10], &["$seen"])).unwrap();
        assert_eq!(rows(&db), [[10, 0, 2], [10, 1, 2], [10, 2, 1]]);
    }

    #[test]
    fn a_move_lowers_one_mailbox_and_raises_another() {
        let (_directory, db) = counted();
        let in_ten = filing(&[10], &["$seen"]);
        keep(&db, &nothing(), &in_ten).unwrap();
        keep(&db, &nothing(), &in_ten).unwrap();
        keep(&db, &in_ten, &filing(&[11], &["$seen"])).unwrap();
        assert_eq!(rows(&db), [[10, 0, 1], [10, 1, 1], [11, 0, 1], [11, 1, 1]]);
    }

    #[test]
    fn the_last_message_out_deletes_the_rows() {
        let (_directory, db) = counted();
        let tagged = filing(&[10, 12], &["$seen", "$flagged"]);
        keep(&db, &nothing(), &tagged).unwrap();
        keep(&db, &tagged, &nothing()).unwrap();
        assert_eq!(rows(&db), Vec::<[i64; 3]>::new());
    }

    #[test]
    fn lacks_is_the_mailbox_less_the_pair() {
        let (_directory, db) = counted();
        keep(&db, &nothing(), &filing(&[10], &["$seen"])).unwrap();
        keep(&db, &nothing(), &filing(&[10], &["$seen", "work"])).unwrap();
        keep(&db, &nothing(), &filing(&[10], &[])).unwrap();
        assert_eq!(count_of(&db, 10, None), Count::new(3), "the mailbox");
        assert_eq!(count_of(&db, 10, Some(has("$seen"))), Count::new(2), "has");
        assert_eq!(
            count_of(&db, 10, Some(lacks("$seen"))),
            Count::new(1),
            "lacks"
        );
        assert_eq!(
            count_of(&db, 10, Some(lacks("work"))),
            Count::new(2),
            "lacks another"
        );
    }

    #[test]
    fn an_unseen_keyword_counts_nothing() {
        let (_directory, db) = counted();
        keep(&db, &nothing(), &filing(&[10], &["$seen"])).unwrap();
        assert_eq!(count_of(&db, 10, Some(has("never"))), Count::new(0), "has");
        assert_eq!(
            count_of(&db, 10, Some(lacks("never"))),
            Count::new(1),
            "lacks"
        );
        assert_eq!(
            count_of(&db, 11, None),
            Count::new(0),
            "a mailbox with no row"
        );
        assert_eq!(
            count_of(&db, 11, Some(lacks("$seen"))),
            Count::new(0),
            "and no row to lack"
        );
        let past = AggregateDefinition::MessageCount(MessageFilter::new(past_sql(), None));
        assert_eq!(
            read(&db, &past),
            Ok(Count::new(0)),
            "a mailbox SQLite cannot hold"
        );
    }

    #[test]
    #[should_panic(expected = "the keyword row exists before its count is raised")]
    fn raising_the_count_of_a_keyword_with_no_row_is_a_bug() {
        let (_directory, db) = counted();
        let _result = keep(&db, &nothing(), &filing(&[10], &["never"]));
    }

    #[test]
    fn a_missing_row_when_lowering_is_corrupt() {
        let corrupt = Err(StoreError::Database {
            class: DatabaseClass::Corrupt,
            code: 0_i32,
        });
        let (_directory, db) = counted();
        assert_eq!(
            keep(&db, &filing(&[10], &[]), &nothing()),
            corrupt,
            "a mailbox with no row"
        );
        keep(&db, &nothing(), &filing(&[10], &[])).unwrap();
        assert_eq!(
            keep(&db, &filing(&[10], &["work"]), &filing(&[10], &[])),
            corrupt,
            "a keyword with no row"
        );
    }

    #[test]
    fn one_keyword_gained_in_three_mailboxes_raises_three_pairs_and_no_mailbox_row() {
        let (_directory, db) = counted();
        let before = filing(&[10, 11, 12], &[]);
        keep(&db, &nothing(), &before).unwrap();
        keep(&db, &nothing(), &before).unwrap();
        let ran = ran(&db, || {
            keep(&db, &before, &filing(&[10, 11, 12], &["work"])).unwrap();
        });
        assert_eq!(
            ran,
            [Statement::Count(CountStatement::RaiseKeywordCount)],
            "only keyword counts"
        );
        assert_eq!(
            rows(&db),
            [
                [10, 0, 2],
                [10, 2, 1],
                [11, 0, 2],
                [11, 2, 1],
                [12, 0, 2],
                [12, 2, 1]
            ],
            "one new row for each mailbox, the mailbox rows as they were"
        );
    }

    #[test]
    fn a_message_in_eight_mailboxes_with_eight_keywords_stands_in_seventy_two_counts() {
        let (_directory, db) = database();
        let names: Vec<String> = (0_u32..8).map(|number| format!("k{number}")).collect();
        for name in &names {
            let _: usize = db
                .execute(Statement::InsertKeyword, &[Value::Text(name)])
                .unwrap();
        }
        let wide = Filing {
            mailboxes: (1_i64..=8).collect(),
            keywords: names.iter().cloned().collect(),
        };
        keep(&db, &nothing(), &wide).unwrap();
        let held = rows(&db);
        assert_eq!(held.len(), 72, "8 x (8 + 1)");
        assert!(
            held.iter().all(|row| row[2] == 1),
            "each counts the message"
        );
        keep(&db, &wide, &nothing()).unwrap();
        assert_eq!(rows(&db), Vec::<[i64; 3]>::new(), "all gone");
    }
}
