// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// The whole thread, QML included (spec §13.2): a press on the window's button changes both
// labels, through the runtime, the service and the helper's process.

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
}
