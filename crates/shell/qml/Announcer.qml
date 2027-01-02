// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Has a screen reader say something without moving the focus. Each window has one, and everything of
// ours that is announced goes through it. It draws nothing, and is hidden from assistive technology
// itself.

import QtQuick

Item {
    id: announcer

    // What was announced last, and whether it was to interrupt what was being said.
    property string last: ""
    property bool lastAssertive: false

    // Has `text` said: at once when `assertive`, as a failure is, or else in its turn.
    function announce(text: string, assertive: bool): void {
        announcer.lastAssertive = assertive;
        announcer.last = text;
        announcer.Accessible.announce(text, assertive ? Accessible.Assertive : Accessible.Polite);
    }

    objectName: "announcer"
    Accessible.ignored: true
}
