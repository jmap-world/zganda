// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The program with the keyboard on the mailbox tree and the tree's cursor on its third row, away
// from the selected one. The trial of the accessible tree loads it, as it sends no keys.

pragma ComponentBehavior: Bound

import QtQuick
import org.zganda.shell

Main {
    id: program

    // Looks again until the tree shows its rows, then moves once.
    readonly property Timer cursor: Timer {
        interval: 20
        repeat: true
        running: true
        onTriggered: {
            const window = program.windows.objectAt(0) as ClientWindow;
            if (window === null)
                return;
            const tree = program.named(window.contentItem, "mailboxView") as ListView;
            if (tree === null || tree.count < 3)
                return;
            window.requestActivate();
            tree.forceActiveFocus(Qt.TabFocusReason);
            tree.currentIndex = 2;
            stop();
        }
    }

    // The item called `name` at or under `item`, or null.
    function named(item: Item, name: string): Item {
        if (item.objectName === name)
            return item;
        for (let i = 0; i < item.children.length; ++i) {
            const found = program.named(item.children[i], name);
            if (found !== null)
                return found;
        }
        return null;
    }
}
