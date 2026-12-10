// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

use zganda_domain::diff::{ListDiff, Moved};
use zganda_domain::number::{Row, RowCount};

fn main() {
    let row = Row::new(0).expect("zero is a row");
    let count = RowCount::new(1).expect("one is a count");
    let _diff: ListDiff<()> = ListDiff::Moved(Moved {
        from: row,
        count,
        to: row,
    });
}
