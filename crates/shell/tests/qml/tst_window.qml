// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The whole path, QML included: a press on the window's button changes both labels, through
// the runtime, the service and the helper's process. The lists are shown beside that page.

import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.zganda.shell

TestCase {
    id: testCase

    name: "Window"
    when: windowShown

    Component {
        id: mainComponent

        Main {}
    }

    function test_a_press_shows_both_answers(): void {
        const window = createTemporaryObject(mainComponent, testCase);
        verify(window !== null, "the window was created");
        const button = findChild(window, "askButton") as Controls.Button;
        const service = findChild(window, "serviceLabel") as Controls.Label;
        const helper = findChild(window, "helperLabel") as Controls.Label;
        verify(button !== null && service !== null && helper !== null, "the page's items were found");
        tryVerify(() => button.visible && button.width > 0, 10000, "the button is shown");
        mouseClick(button);
        tryCompare(service, "text", "Service answered 42", 10000);
        tryCompare(helper, "text", "Helper read 6 bytes", 10000);
    }

    function test_the_lists_are_shown_beside_the_placeholder(): void {
        const window = createTemporaryObject(mainComponent, testCase);
        verify(window !== null, "the window was created");
        const button = findChild(window, "askButton") as Controls.Button;
        verify(button !== null, "the placeholder's button was found");
        // The lists page creates its lists over several turns of the event loop.
        let messages = null;
        tryVerify(() => {
            messages = findChild(window, "messageView") as ListView;
            return messages !== null;
        }, 10000, "the message list was created");
        tryVerify(() => messages.visible && messages.width > 0 && button.visible, 10000, "both pages are shown");
        tryCompare(messages, "count", 1000000, 10000);
        verify(messages.mapToGlobal(0, 0).x > button.mapToGlobal(0, 0).x, "the lists are beside the placeholder");
    }
}
