// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use zganda_domain::text::MailboxName;

fn main() {
    let Ok(mut name) = MailboxName::typed("x") else {
        return;
    };
    name.0 = Box::from("");
}
