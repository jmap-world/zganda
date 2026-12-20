// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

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
