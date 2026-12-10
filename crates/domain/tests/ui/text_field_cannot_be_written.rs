// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

use zganda_domain::text::MailboxName;

fn main() {
    let Ok(mut name) = MailboxName::typed("x") else {
        return;
    };
    name.0 = Box::from("");
}
