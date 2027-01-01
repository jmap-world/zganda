// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A value of whatever type is asked, so that only the field's privacy is left to refuse.
fn any<T>() -> T {
    loop {}
}

fn main() {
    let _ = zganda_app::Event::Replied(zganda_app::Replied(any()));
}
