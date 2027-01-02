// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The window over a store of a million messages, scrolled and jumped with the stall probe armed: a
// wheel scroll, a flick, a jump to the last row and to a far row, and Home, End and Page Down, each
// once still and once while the store takes 200 changes a second; switches between a mailbox of 100
// messages and the million; and the opening of the program's first window and then of a second one.
// No turn of the event loop may take longer than a frame, and every row on show must have arrived
// within 2 s of the scenario's end; except while a window opens, when each turn has the opening
// limit, while the window switches mailboxes, when each has the switch limit, and the first turn of a jump or of a scenario's first key press, which lays out and
// creates a screen of new rows at the new position and is reported rather than failed: it takes
// about a frame, and 16 to 17 ms on some machines.
//
// The store is kept under target/ and filled by the first run that needs it. Each test opens it
// with a program of its own, which is stopped when the test ends.
//
// The probe is armed once the window has drawn its first frame, so that opening it is not taken for
// a stall; the first window's opening arms it before the program's objects are created, and the
// second's before the window is asked for. It measures wall time: a stall on a loaded machine may
// not be the code's. While it is armed the test waits through the probe's `idle`, never through
// `wait` or `tryVerify`: those sleep the GUI thread for up to 10 ms between turns of the loop, and
// the probe would record each sleep as a hold.

pragma ComponentBehavior: Bound

import QtQuick
import QtTest
import org.zganda.shell

TestCase {
    id: testCase

    readonly property int rows: 1000000
    // The messages of the second mailbox.
    readonly property int besideRows: 100
    // A row far from both ends, which no scroll from the top reaches.
    readonly property int farRow: 654321
    // The changes a second the store takes in the scenarios that run while it plays.
    readonly property int changesPerSecond: 200
    // How long the rows on show may take to arrive once a scenario ends.
    readonly property int arrival: 2000
    // A pause between two steps of a scenario, about a frame, in which the event loop runs.
    readonly property int step: 16
    // How long a check waits between two looks while the probe is armed.
    readonly property int poll: 10

    name: "Million"
    when: windowShown
    width: 960
    height: 640
    // A TestCase is hidden unless told otherwise, and so would be the pages created in it.
    visible: true

    ZgandaStallProbe {
        id: probe
    }

    TestSession {
        id: session
    }

    // Counts the rows the list inserts, to show that the store changed while the probe was armed.
    Component {
        id: insertionSpy

        SignalSpy {
            signalName: "rowsInserted"
        }
    }

    Component {
        id: programComponent

        Main {}
    }

    // The store is closed before the next test opens it.
    function cleanup(): void {
        session.stop();
    }

    function createProgram(): Main {
        const program = createTemporaryObject(programComponent, testCase) as Main;
        verify(program !== null, "the program was created");
        return program;
    }

    // Whether the window is there and its panes, which are created over several turns of the event
    // loop, are too.
    function isReady(window: ClientWindow): bool {
        return window !== null && (findChild(window, "panes") as Loader).status === Loader.Ready;
    }

    // The program's first window, once the core has opened it and its panes are created.
    function windowOf(program: Main): ClientWindow {
        verify(idleUntil(() => program.windows.count === 1, 10000), "the program opened a window");
        verify(idleUntil(() => isReady(program.windows.objectAt(0) as ClientWindow), 10000), "the window and its panes were created");
        return program.windows.objectAt(0) as ClientWindow;
    }

    function messageView(window: ClientWindow): ListView {
        const found = findChild(window, "messageView") as ListView;
        verify(found !== null, "the message list was found");
        return found;
    }

    // Whether every row the view shows, even in part, has been created and shows a message.
    function shownRowsLoaded(view: ListView): bool {
        const first = view.indexAt(0, view.contentY);
        const last = view.indexAt(0, view.contentY + view.height - 1);
        if (first < 0 || last < first)
            return false;
        for (let row = first; row <= last; ++row) {
            const item = view.itemAtIndex(row) as MessageDelegate;
            if (item === null || !item.loaded)
                return false;
        }
        return true;
    }

    // Turns the event loop until `condition` holds or `timeout` milliseconds have passed, and
    // returns whether it holds.
    function idleUntil(condition: var, timeout: int): bool {
        const until = Date.now() + timeout;
        while (!condition()) {
            if (Date.now() >= until)
                return false;
            probe.idle(poll);
        }
        return true;
    }

    // Opens a window on the store, waits for its first rows and frame, starts the changes if
    // asked, arms the probe, runs `scenario` on the message list, and checks that the rows
    // arrived and that the probe was answered. The caller checks the longest hold.
    function hold(scenario: var, playing: bool): void {
        session.startMillion();
        const window = windowOf(createProgram());
        const view = messageView(window);
        tryCompare(view, "count", rows, 10000);
        tryVerify(() => shownRowsLoaded(view), 5000, "the first rows arrived");
        window.requestActivate();
        tryCompare(window, "active", true, 10000);
        const insertions = createTemporaryObject(insertionSpy, testCase, {
            target: window.windowObject.messages
        }) as SignalSpy;
        verify(insertions !== null && insertions.valid, "the insertion spy is connected");
        if (playing)
            session.play(changesPerSecond);
        window.update();
        verify(waitForRendering(view), "the window drew a frame");
        insertions.clear();
        probe.arm();
        scenario(view);
        // A short scenario can end before the next insertion, one change in four.
        if (playing)
            verify(idleUntil(() => insertions.count > 0, 1000), "the store changed while the probe was armed");
        verify(idleUntil(() => shownRowsLoaded(view), arrival), "every row on show arrived");
        console.info("the longest hold of the loop: " + Math.round(probe.longestMs() * 10) / 10 + " ms");
        verify(probe.longestMs() > 0, "the heartbeat was answered while the probe was armed");
    }

    // Runs `scenario` as `hold` does and checks that no turn of the loop was a stall.
    function run(scenario: var, playing: bool): void {
        hold(scenario, playing);
        compare(probe.stallCount(), 0, probe.report());
        session.pause();
    }

    // Forty steps of a mouse wheel downwards, each a notch, a frame apart.
    function wheelScroll(view: ListView): void {
        const start = view.contentY;
        for (let notch = 0; notch < 40; ++notch) {
            mouseWheel(view, view.width / 2, view.height / 2, 0, -120);
            probe.idle(step);
        }
        verify(view.contentY > start, "the wheel scrolled the list");
    }

    // Three flicks downwards at the view's fastest, each left to come to rest.
    function flickDown(view: ListView): void {
        const start = view.contentY;
        for (let flick = 0; flick < 3; ++flick) {
            view.flick(0, -view.maximumFlickVelocity);
            verify(idleUntil(() => !view.moving, 10000), "flick " + flick + " came to rest");
        }
        verify(view.contentY > start, "the flicks scrolled the list");
    }

    // Ten switches to the mailbox of 100 messages, each followed by one back to the million.
    function switchToAMillion(view: ListView): void {
        const window = view.Window.window as ClientWindow;
        for (let round = 0; round < 10; ++round) {
            window.windowObject.selectMailbox(1);
            verify(idleUntil(() => view.count === besideRows && shownRowsLoaded(view), arrival), "the 100 rows show");
            probe.idle(step);
            window.windowObject.selectMailbox(0);
            verify(idleUntil(() => view.count === rows && shownRowsLoaded(view), arrival), "the million rows show");
            probe.idle(step);
        }
    }

    // Runs `action` on the armed probe, then one turn of the loop, reports how long the action and
    // that turn held the loop without failing on it, and arms the probe again, so that every later
    // turn is held to the stall limit.
    function firstTurn(what: string, action: var): void {
        action();
        probe.idle(1);
        const held = Math.round(probe.longestMs() * 10) / 10;
        const over = probe.stallCount() > 0 ? ", more than a frame; recorded, not failed" : "";
        console.info("the first turn of " + what + " held the loop " + held + " ms" + over);
        probe.arm();
    }

    // Rows may be added and removed while the store takes changes, so the last row is read from
    // the view.
    function jumpToTheLastRow(view: ListView): void {
        firstTurn("the jump to the last row", () => view.positionViewAtIndex(view.count - 1, ListView.End));
        probe.idle(step);
        verify(view.indexAt(0, view.contentY + view.height - 1) >= view.count - 2, "the last row is on show");
    }

    function jumpToAFarRow(view: ListView): void {
        firstTurn("the jump to a far row", () => view.positionViewAtIndex(farRow, ListView.Center));
        probe.idle(step);
        verify(view.itemAtIndex(farRow) !== null, "the far row is on show");
    }

    // End, Home, then Page Down ten times, a frame apart.
    function homeEndAndPageDown(view: ListView): void {
        view.forceActiveFocus();
        view.currentIndex = 0;
        firstTurn("End", () => keyClick(Qt.Key_End));
        probe.idle(step);
        verify(view.currentIndex > rows - 1000, "End moved to the last row");
        firstTurn("Home", () => keyClick(Qt.Key_Home));
        probe.idle(step);
        // A message added above the first row moves the current row down with it, and each is
        // removed again, so Home ends within the first few dozen rows.
        verify(view.currentIndex < 64, "Home moved to the first row");
        for (let page = 0; page < 10; ++page) {
            firstTurn("Page Down", () => keyClick(Qt.Key_PageDown));
            probe.idle(step);
        }
        verify(view.currentIndex > 10, "Page Down moved the current row");
    }

    // Checks that no turn of the loop since the probe was armed took longer than a window's
    // opening may, `which` naming the window.
    function checkOpening(which: string): void {
        const longest = probe.longestMs();
        console.info("the longest hold of the loop as the " + which + " window opened: " + Math.round(longest * 10) / 10 + " ms");
        verify(longest > 0, "the heartbeat was answered while the probe was armed");
        verify(longest <= probe.openingLimitMs(), "the " + which + " window held the loop for more than " + probe.openingLimitMs() + " ms:\n" + probe.report());
    }

    // Opens the program's first window with the probe armed from the program's objects being
    // created until the first rows have arrived and been drawn, checks the turns of the loop, and
    // returns the program. The store is opened and the core started before, as the program does
    // before it loads any QML.
    function openFirstWindow(): Main {
        session.startMillion();
        probe.arm();
        const program = createProgram();
        const view = messageView(windowOf(program));
        verify(idleUntil(() => view.count === rows && shownRowsLoaded(view), 10000), "the first rows arrived");
        // A few frames' time, for the rows that arrived to be drawn.
        probe.idle(100);
        checkOpening("first");
        return program;
    }

    // Opens a second window of `program`, as a user does, with the probe armed from the request
    // until its first rows have arrived and it has drawn a frame of them, and checks the turns of
    // the loop.
    function openSecondWindow(program: Main): void {
        probe.arm();
        session.requestWindow();
        verify(idleUntil(() => program.windows.count === 2 && isReady(program.windows.objectAt(1) as ClientWindow), 10000), "the second window and its panes were created");
        const window = program.windows.objectAt(1) as ClientWindow;
        const view = messageView(window);
        verify(idleUntil(() => view.count === rows && shownRowsLoaded(view), 10000), "its first rows arrived");
        let frames = 0;
        window.frameSwapped.connect(() => ++frames);
        window.update();
        verify(idleUntil(() => frames > 0, 1000), "the second window drew a frame");
        probe.idle(100);
        checkOpening("second");
    }

    // The process's first window, then a second window of the same program.
    function test_opening(): void {
        openSecondWindow(openFirstWindow());
    }

    function test_switch_to_a_million(): void {
        hold(switchToAMillion, false);
        verify(probe.longestMs() <= probe.switchLimitMs(), "a switch held the loop for more than " + probe.switchLimitMs() + " ms:\n" + probe.report());
    }

    function test_wheel_scroll(): void {
        run(wheelScroll, false);
    }

    function test_flick(): void {
        run(flickDown, false);
    }

    function test_jump_to_the_last_row(): void {
        run(jumpToTheLastRow, false);
    }

    function test_jump_to_a_far_row(): void {
        run(jumpToAFarRow, false);
    }

    function test_home_end_and_page_down(): void {
        run(homeEndAndPageDown, false);
    }

    function test_wheel_scroll_while_playing(): void {
        run(wheelScroll, true);
    }

    function test_flick_while_playing(): void {
        run(flickDown, true);
    }

    function test_jump_to_the_last_row_while_playing(): void {
        run(jumpToTheLastRow, true);
    }

    function test_jump_to_a_far_row_while_playing(): void {
        run(jumpToAFarRow, true);
    }

    function test_home_end_and_page_down_while_playing(): void {
        run(homeEndAndPageDown, true);
    }
}
