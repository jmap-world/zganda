// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a view sends, converted to what a model takes: nothing is added, dropped or reordered.

use libtest_mimic::Trial;
use zganda_domain::diff::{Changed, ListDiff, Presence, RecordDiff, Reset};
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::kind::Kind;
use zganda_domain::number::{Row, RowCount};
use zganda_models::port::{Arrival, RecordArrival};
use zganda_runtime::view::{EagerSent, ListSent, RecordSent, RowFault};
use zganda_shell::model::convert::{eager_diff, list_arrival, record_arrival};
use zganda_testkit::generators::entity::{mailbox, message};

use super::message_list::{draw, runner};

/// The trials of the conversions.
pub fn trials() -> Vec<Trial> {
    vec![
        super::trial(
            "convert::a_list_s_diff_and_rows_pass_unchanged",
            a_list_s_diff_and_rows_pass_unchanged,
        ),
        super::trial(
            "convert::an_eager_diff_keeps_its_rows",
            an_eager_diff_keeps_its_rows,
        ),
        super::trial(
            "convert::a_record_is_present_absent_or_damaged",
            a_record_is_present_absent_or_damaged,
        ),
    ]
}

fn id<K>(raw: u64) -> Id<K> {
    Id::from_raw(raw).expect("a test identifier is not zero")
}

const fn fault(kind: Kind, raw: u64) -> RowFault {
    RowFault { kind, id: raw }
}

fn changed<K>() -> ListDiff<K> {
    ListDiff::Changed(
        Changed::new(
            Row::new(1).expect("a row"),
            RowCount::new(2).expect("a count"),
        )
        .expect("a short run"),
    )
}

fn a_list_s_diff_and_rows_pass_unchanged() {
    let Arrival::Diff(diff) = list_arrival(ListSent::Diff(changed())) else {
        unreachable!("a diff stays a diff");
    };
    assert_eq!(
        format!("{diff:?}"),
        format!("{:?}", changed::<Message>()),
        "the same change"
    );
    let read = draw(&mut runner(0), &message());
    let damaged = fault(Kind::Message, 7);
    let Arrival::Rows(rows) = list_arrival(ListSent::Rows(vec![
        (id(9), Ok(read.clone())),
        (id(7), Err(damaged)),
    ])) else {
        unreachable!("rows stay rows");
    };
    let ids: Vec<Id<Message>> = rows.iter().map(|(row, _)| *row).collect();
    assert_eq!(ids, [id(9), id(7)], "the identifiers, in order");
    assert!(
        rows.iter()
            .map(|(_, row)| &row.0)
            .eq([&Ok(read), &Err(damaged)]),
        "each row as it was, a fault as a fault"
    );
}

fn an_eager_diff_keeps_its_rows() {
    let read = draw(&mut runner(0), &mailbox());
    let damaged = fault(Kind::Mailbox, 3);
    let ids: Vec<Id<Mailbox>> = vec![id(5), id(3)];
    let converted = eager_diff(EagerSent {
        diff: ListDiff::Reset(Reset::new(ids.clone()).expect("two rows")),
        rows: vec![(id(5), Ok(read.clone())), (id(3), Err(damaged))],
    });
    let ListDiff::Reset(reset) = &converted.diff else {
        unreachable!("a reset stays a reset");
    };
    assert!(reset.ids().iter().eq(ids.iter()), "the reset's identifiers");
    let kept: Vec<Id<Mailbox>> = converted.rows.iter().map(|(row, _)| *row).collect();
    assert_eq!(kept, ids, "the rows' identifiers, in order");
    assert!(
        converted
            .rows
            .iter()
            .map(|(_, row)| &row.0)
            .eq([&Ok(read), &Err(damaged)]),
        "each row as it was"
    );
}

fn a_record_is_present_absent_or_damaged() {
    let read = draw(&mut runner(0), &message());
    let damaged = fault(Kind::Message, 2);
    let arrival = |entity| {
        record_arrival(RecordSent {
            diff: RecordDiff::Reset(Presence::Present),
            entity,
        })
    };
    assert!(
        matches!(
            arrival(Some(Ok(read.clone()))),
            RecordArrival::Present(row) if row.0 == Ok(read)
        ),
        "an entity is present"
    );
    assert!(
        matches!(
            arrival(Some(Err(damaged))),
            RecordArrival::Present(row) if row.0 == Err(damaged)
        ),
        "a fault is present"
    );
    assert!(
        matches!(arrival(None), RecordArrival::Absent),
        "no entity is absent"
    );
}
