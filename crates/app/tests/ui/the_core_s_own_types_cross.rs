// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

fn asked<A: zganda_kit::App>() {}

fn main() {
    asked::<zganda_app::Client>();
    let _: zganda_app::Event = zganda_app::Event::Started;
}
