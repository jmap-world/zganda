// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The whole path, QML included: what a store holds is shown by the program's windows, through the
// runtime and the objects the QML is bound to.

import QtQuick
import QtTest
import org.zganda.shell

TestCase {
    id: testCase

    name: "Window"
    when: windowShown

    Component {
        id: sessionComponent

        TestSession {}
    }

    Component {
        id: programComponent

        Main {}
    }

    // The first window of a process may warn about the fonts and icon themes it loads once. This one
    // does, so that the tests fail on any warning of their own.
    function initTestCase(): void {
        const session = sessionComponent.createObject(testCase) as TestSession;
        session.start(1, 1);
        const program = programComponent.createObject(testCase) as Main;
        tryCompare(program.windows, "count", 1, 10000);
        verify(waitForRendering((program.windows.objectAt(0) as ClientWindow).contentItem, 10000), "the window is drawn");
        program.destroy();
        session.destroy();
        wait(0);
    }

    function init(): void {
        failOnWarning(/.*/);
    }

    // The session is created first, so that the program finds it, and goes after the program.
    function createSession(): TestSession {
        const session = createTemporaryObject(sessionComponent, testCase) as TestSession;
        verify(session !== null, "the session was created");
        return session;
    }

    function createProgram(): Main {
        const program = createTemporaryObject(programComponent, testCase) as Main;
        verify(program !== null, "the program was created");
        return program;
    }

    function test_a_ready_store_shows_one_window_with_its_lists(): void {
        createSession().start(20, 500);
        const program = createProgram();
        tryCompare(program.windows, "count", 1, 10000);
        const window = program.windows.objectAt(0) as ClientWindow;
        verify(window !== null, "the row's window was created");
        tryCompare(window, "visible", true, 10000);
        tryCompare(program.startWindow, "visible", false, 10000);
        const mailboxes = findChild(window, "mailboxView") as ListView;
        const messages = findChild(window, "messageView") as ListView;
        verify(mailboxes !== null && messages !== null, "the window has both lists");
        tryCompare(mailboxes, "count", 20, 10000);
        // The inbox holds every second message.
        tryCompare(messages, "count", 250, 10000);
        tryVerify(() => {
            const row = messages.itemAtIndex(0) as MessageDelegate;
            return row !== null && row.loaded && row.subject !== "";
        }, 10000, "the first row shows its message");
    }

    function test_an_empty_store_says_no_account(): void {
        createSession().startEmpty();
        const program = createProgram();
        tryVerify(() => program.root.phase === ZgandaRoot.NoAccount, 10000, "start-up ends");
        tryCompare(program.startWindow, "visible", true, 10000);
        const message = findChild(program.startWindow, "phaseMessage");
        verify(message !== null, "the window has its message");
        compare(message["text"], "No account");
        compare(message["explanation"], "zganda has no account yet.");
        compare(program.windows.count, 0, "no window of mail exists");
    }

    function test_a_second_window_appears_and_one_closes(): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        tryCompare(program.windows, "count", 1, 10000);
        session.requestWindow();
        tryCompare(program.windows, "count", 2, 10000);
        const first = program.windows.objectAt(0) as ClientWindow;
        const second = program.windows.objectAt(1) as ClientWindow;
        verify(first !== null && second !== null, "each row has a window");
        first.close();
        tryCompare(program.windows, "count", 1, 10000);
        compare(program.windows.objectAt(0), second, "the other window stays");
        verify(second.visible, "the other window is shown");
        // Time for the window and its object to be deleted, which must go without a warning.
        wait(100);
    }
}
