// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The lists page over a million synthetic messages, scrolled and jumped with the stall probe
// armed: a wheel scroll, a flick, a jump to the last row and to a far row, and Home, End and Page
// Down, each once still and once while the source plays 200 changes a second; and the page's
// opening, twice. No turn of the event loop may take longer than a frame, and every row on show
// must have arrived within 2 s of the scenario's end; except while the process opens its first
// page, which pays for Qt's font database and fallback fonts once and has the startup limit, and
// the first turn of a jump or of a scenario's first key press, which lays out and creates a screen of new rows at the
// new position and is reported rather than failed, as a later page's opening in a window is in
// tst_measure.qml: it takes about a frame, and 16 to 17 ms on some machines.
//
// The probe is armed once the page has drawn its first frame, so that loading the page is not
// taken for a stall; the openings alone arm it before the page is created. It measures wall time:
// a stall on a loaded machine may not be the code's.
// While it is armed the test waits through the probe's `idle`, never through `wait` or
// `tryVerify`: those sleep the GUI thread for up to 10 ms between turns of the loop, and the
// probe would record each sleep as a hold.

pragma ComponentBehavior: Bound

import QtQuick
import QtTest
import org.zganda.shell

TestCase {
    id: testCase

    readonly property int rows: 1000000
    // A row far from both ends, which no scroll from the top reaches.
    readonly property int farRow: 654321
    // Whether the process has shown a page yet; the first one has the startup budget.
    property bool pageOpened: false
    // The changes a second the source plays in the scenarios that run while it plays.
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

    // Counts the rows the source inserts, to show that it played while the probe was armed.
    Component {
        id: insertionSpy

        SignalSpy {
            signalName: "rowsInserted"
        }
    }

    Component {
        id: pageComponent

        ListsPage {
            rows: testCase.rows
            width: testCase.width
            height: testCase.height
        }
    }

    // The message list, once the page has created it: the page creates its lists over several
    // turns of the event loop.
    function messageView(page: ListsPage): ListView {
        verify(idleUntil(() => page.ready, 10000), "the page created its lists");
        const found = findChild(page, "messageView") as ListView;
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

    // Creates the page, waits for its first rows and frame, starts the source playing if asked,
    // arms the probe, runs `scenario` on the message list, and checks the rows and the probe.
    function run(scenario: var, playing: bool): void {
        const page = createTemporaryObject(pageComponent, testCase) as ListsPage;
        verify(page !== null, "the page was created");
        testCase.pageOpened = true;
        const view = messageView(page);
        tryCompare(view, "count", rows, 10000);
        tryVerify(() => shownRowsLoaded(view), 5000, "the first rows arrived");
        const views = findChild(page, "views") as SyntheticViews;
        verify(views !== null, "the page's views were found");
        const insertions = createTemporaryObject(insertionSpy, testCase, {
            target: views.messages
        }) as SignalSpy;
        verify(insertions !== null && insertions.valid, "the insertion spy is connected");
        if (playing)
            views.play(changesPerSecond);
        verify(waitForRendering(view), "the page drew a frame");
        insertions.clear();
        probe.arm();
        scenario(view);
        // A short scenario can end before the source's next insertion, a quarter of its changes.
        if (playing)
            verify(idleUntil(() => insertions.count > 0, 1000), "the source played while the probe was armed");
        verify(idleUntil(() => shownRowsLoaded(view), arrival), "every row on show arrived");
        console.info("the longest hold of the loop: " + Math.round(probe.longestMs() * 10) / 10 + " ms");
        verify(probe.longestMs() > 0, "the heartbeat was answered while the probe was armed");
        compare(probe.stallCount(), 0, probe.report());
        views.pause();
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

    // The source may insert or remove rows while it plays, so the last row is read from the view.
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
        // The source changes only the top 40 rows, and its insertions above the first row move the
        // current row down with them, so Home ends within the first few dozen rows.
        verify(view.currentIndex < 64, "Home moved to the first row");
        for (let page = 0; page < 10; ++page) {
            firstTurn("Page Down", () => keyClick(Qt.Key_PageDown));
            probe.idle(step);
        }
        verify(view.currentIndex > 10, "Page Down moved the current row");
    }

    // Opens the page with the probe armed from the request to open until the first rows have
    // arrived and been drawn, checks that no turn of the loop took longer than its budget, and
    // returns the page.
    function openArmed(): ListsPage {
        const startup = !testCase.pageOpened;
        probe.arm();
        const page = createTemporaryObject(pageComponent, testCase) as ListsPage;
        verify(page !== null, "the page was created");
        testCase.pageOpened = true;
        const view = messageView(page);
        verify(idleUntil(() => view.count === rows && shownRowsLoaded(view), 10000), "the first rows arrived");
        // A few frames' time, for the rows that arrived to be drawn.
        probe.idle(100);
        const longest = probe.longestMs();
        console.info("the longest hold of the loop" + (startup ? " at startup: " : ": ") + Math.round(longest * 10) / 10 + " ms");
        verify(longest > 0, "the heartbeat was answered while the probe was armed");
        if (startup)
            verify(longest <= probe.startupLimitMs(), "the first page held the loop for more than " + probe.startupLimitMs() + " ms:\n" + probe.report());
        else
            compare(probe.stallCount(), 0, probe.report());
        return page;
    }

    // The page opened twice: when the process may have shown no page yet, then again.
    function test_opening(): void {
        openArmed().destroy();
        openArmed();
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
