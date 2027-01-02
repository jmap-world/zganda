// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Measures the window's lists in a real window over stores on disk and writes what it measured to a
// JSON record: frame times while the message list scrolls by wheel and by flick and across jumps;
// resident memory with 0, 100,000 and 1,000,000 rows, once the window shows and after scrolling, a
// screen at a time, over several times as many rows as the message list caches; the list with the
// styled delegate, with its background replaced by a plain Rectangle, and with a bare Item; a
// capture of the end of a million rows with the window's own delegate, whose row edges are checked
// against `index * height` and whose dates are checked to lie within the list; the time from a
// selection to the change that shows it; switches between a list of 100 rows and one of a million;
// and the time rows take to arrive in one window while a list of a million rows opens in another.
//
// These tests measure; they check only that each scenario did what it says, that no turn of the
// event loop took longer than the startup limit while the first window the process shows opened,
// which pays for Qt's font database and fallback fonts once, and that no turn took longer than a
// frame while a list switched to a million rows. Every later opening that is measured is of a
// second window of a program already running, as a user opens one, and one whose opening held the
// loop for longer than a frame is reported and marked over budget in the record. They run with
// `just measure-lists`, on the platform's own window system, and never in the slow group.
//
// Frame times are swap times from the window's `frameSwapped`, which the probe stamps on the thread
// that shows each frame; every interval between two frames of a scenario counts, so each scenario
// is continuous motion. While a scenario runs the test waits through the probe's `idle`, never
// through `wait` or `tryVerify`, which sleep the GUI thread for up to 10 ms between turns of the
// loop and so would show as long frames; `idle` pauses it for at most 1 ms. The record marks each
// scenario that includes waiting for rows to arrive from the store.
//
// A wheel scroll ends only when the list has stopped moving. The desktop style's ScrollView scrolls
// by wheel through Kirigami's WheelHandler, which animates `contentY` for up to
// `Kirigami.Units.longDuration` after the last notch, and the ListView does not count that as
// moving; a scenario that started sooner would have its jump or flick undone by that animation. Two
// checks keep that defect in sight: each moves the list while the animation runs and expects to
// fail, so that once Kirigami stops the animation, the check passes and the test reports it.
//
// Qt Quick Test runs the functions in the order of their names. The numbers in the names put the
// memory scenarios first, before other windows have grown the program's heap.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Window
import QtTest
import org.kde.kirigami as Kirigami
import org.zganda.shell

TestCase {
    id: testCase

    readonly property int million: 1000000
    // A row far from both ends, which no scroll from the top reaches.
    readonly property int farRow: 654321
    // Why a move of the list during a wheel scroll is undone, which the checks of it expect.
    readonly property string wheelDefect: "Kirigami's WheelHandler starts its smooth-scroll animation of contentY with KeepWhenStopped and does not stop it when something else moves the view, so the animation carries the list back to where the wheel was taking it"
    // A pause between two steps of a scenario, about a frame, in which the event loop runs.
    readonly property int step: 16
    // How long a check waits between two looks.
    readonly property int poll: 10
    // How long the rows on show may take to arrive.
    readonly property int arrival: 5000
    // How many times the message list's cache the memory scenarios scroll over, a screen at a
    // time: enough for the cache and the rows asked for to fill and be reused several times.
    readonly property int passCaches: 8
    // How long the list must keep still to count as settled: several frames.
    readonly property int stillness: 50
    // Whether the process has shown a window yet; the first one has the startup budget.
    property bool windowOpened: false
    // The height of the window's message rows, as its message pane has it: two lines of text,
    // rounded up to a multiple of 16 px. The delegates below take it.
    readonly property int rowHeight: Math.ceil(Kirigami.Units.gridUnit * 3 / 16) * 16
    // The width of the list under test, which the delegates below take.
    property real rowWidth: 0

    name: "Measure"
    when: windowShown
    width: 960
    height: 640
    // A TestCase is hidden unless told otherwise.
    visible: true

    ZgandaMeasureProbe {
        id: probe
    }

    TestSession {
        id: session
    }

    Component {
        id: programComponent

        Main {}
    }

    // The window's own delegate, counted.
    Component {
        id: styledDelegate

        MessageDelegate {
            width: testCase.rowWidth
            height: testCase.rowHeight
            Component.onCompleted: probe.delegateCreated()
            ListView.onReused: probe.delegateReused()
        }
    }

    // The window's own delegate with the desktop style's background replaced by a plain
    // rectangle, counted.
    Component {
        id: plainDelegate

        MessageDelegate {
            id: plainRow

            width: testCase.rowWidth
            height: testCase.rowHeight
            background: Rectangle {
                color: plainRow.highlighted ? Kirigami.Theme.highlightColor : Kirigami.Theme.backgroundColor
            }
            Component.onCompleted: probe.delegateCreated()
            ListView.onReused: probe.delegateReused()
        }
    }

    // A delegate that draws nothing and reads only its row number, counted.
    Component {
        id: bareDelegate

        Item {
            required property int index

            width: testCase.rowWidth
            height: testCase.rowHeight
            Component.onCompleted: probe.delegateCreated()
            ListView.onReused: probe.delegateReused()
        }
    }

    // The renderer's name, from the window's graphics API.
    function rendererName(): string {
        switch (testCase.GraphicsInfo.api) {
        case GraphicsInfo.Software:
            return "software";
        case GraphicsInfo.OpenGL:
            return "opengl";
        case GraphicsInfo.Direct3D11:
            return "direct3d11";
        case GraphicsInfo.Direct3D12:
            return "direct3d12";
        case GraphicsInfo.Vulkan:
            return "vulkan";
        case GraphicsInfo.Metal:
            return "metal";
        case GraphicsInfo.Null:
            return "null";
        default:
            return "unknown (" + testCase.GraphicsInfo.api + ")";
        }
    }

    // The store is closed before the next test opens it.
    function cleanup(): void {
        session.stop();
    }

    function cleanupTestCase(): void {
        probe.describe(rendererName(), Screen.devicePixelRatio);
        const dir = probe.outputDir();
        verify(dir !== "", "the output directory exists");
        const path = dir + "/lists.json";
        verify(probe.write(path), "the record was written to " + path);
        console.info("the record: " + path);
    }

    function createProgram(): Main {
        const program = createTemporaryObject(programComponent, testCase) as Main;
        verify(program !== null, "the program was created");
        testCase.windowOpened = true;
        return program;
    }

    // Whether the window is there and its panes, which are created over several turns of the event
    // loop, are too.
    function isReady(window: ClientWindow): bool {
        return window !== null && (findChild(window, "panes") as Loader).status === Loader.Ready;
    }

    // The window at the row `row` of the program's windows, once the core has opened it and its
    // panes are created.
    function windowOf(program: Main, row: int): ClientWindow {
        verify(idleUntil(() => program.windows.count > row, 10000), "the program opened a window");
        verify(idleUntil(() => isReady(program.windows.objectAt(row) as ClientWindow), 10000), "the window and its panes were created");
        return program.windows.objectAt(row) as ClientWindow;
    }

    function messageView(window: ClientWindow): ListView {
        const found = findChild(window, "messageView") as ListView;
        verify(found !== null, "the message list was found");
        return found;
    }

    // Whether every row the view shows, even in part, has been created and, with a message
    // delegate, shows a message.
    function shownRowsLoaded(view: ListView): bool {
        if (view.count === 0)
            return true;
        const first = view.indexAt(0, view.contentY);
        const last = view.indexAt(0, view.contentY + view.height - 1);
        if (first < 0 || last < first)
            return false;
        for (let row = first; row <= last; ++row) {
            const item = view.itemAtIndex(row);
            if (item === null)
                return false;
            const message = item as MessageDelegate;
            if (message !== null && !message.loaded)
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

    // Turns the event loop until the list's position has not changed for `stillness`
    // milliseconds, or `timeout` milliseconds have passed, and returns whether it settled.
    function idleUntilSettled(view: ListView, timeout: int): bool {
        const until = Date.now() + timeout;
        let position = view.contentY;
        let stillSince = Date.now();
        while (Date.now() - stillSince < stillness) {
            if (Date.now() >= until)
                return false;
            probe.idle(poll);
            if (view.contentY !== position || view.moving) {
                position = view.contentY;
                stillSince = Date.now();
            }
        }
        return true;
    }

    // Runs `scenario` as the scenario `name`; `waits` says whether it includes waiting for rows.
    // Every scenario changes what the window shows, so a scenario that showed no frame means the
    // window was not drawn at all: Qt draws a window only while the system shows it, and a
    // minimised or fully covered window gets no frames, no animation and no polish, which leaves
    // its record empty.
    function measure(name: string, waits: bool, scenario: var): void {
        measureWithBudget(name, waits, false, scenario);
    }

    // Runs `scenario` as `measure` does; `startup` says whether its budget is the startup limit.
    function measureWithBudget(name: string, waits: bool, startup: bool, scenario: var): void {
        probe.beginScenario(name, waits, startup);
        scenario();
        const frames = probe.endScenario();
        verify(frames > 0, "the window drew no frame during \"" + name + "\": it is probably hidden or covered; keep it on screen while measuring");
    }

    // Measures as the scenario `name` the opening of a window on a store whose inbox holds `rows`
    // messages, with `delegate` on its list, and returns the list. The process's first window is its
    // program's first. Every later one is a second window of a program that already runs, as a user
    // opens one: its program's first window is settled before the measurement starts.
    function measureWindow(name: string, rows: int, delegate: var): ListView {
        let view = null;
        if (!testCase.windowOpened) {
            measureOpening(name, () => {
                view = openWindow(rows, delegate);
            });
            return view;
        }
        const program = createProgram();
        const first = messageView(windowOf(program, 0));
        verify(idleUntil(() => first.count === rows && shownRowsLoaded(first), arrival), "the first window shows its rows");
        probe.idle(100);
        measureOpening(name, () => {
            session.requestWindow();
            view = showWindow(rows, delegate, windowOf(program, 1));
        });
        return view;
    }

    // Runs `scenario`, which opens a window, as the scenario `name`. The first window the process
    // shows fails when a turn of the event loop took longer than the startup limit; a later window
    // whose turn took longer than the stall limit is reported, and the record marks it over budget.
    function measureOpening(name: string, scenario: var): void {
        const startup = !testCase.windowOpened;
        measureWithBudget(name, true, startup, scenario);
        const longest = probe.lastLongestTurnMs();
        const over = "the longest turn of the loop in \"" + name + "\" took " + Math.round(longest * 10) / 10 + " ms, more than its budget of " + probe.lastBudgetMs() + " ms";
        // Windowed openings at high pixel ratios exceed the frame budget, and are recorded.
        if (startup)
            verify(longest <= probe.lastBudgetMs(), over);
        else if (longest > probe.lastBudgetMs())
            console.info(over + "; recorded as over budget");
    }

    // Whether `window`, which the probe is attached to, draws a frame when asked to, within a
    // second.
    function windowDraws(window: ClientWindow): bool {
        const before = probe.framesShown();
        window.requestUpdate();
        return idleUntil(() => probe.framesShown() > before, 1000);
    }

    // Whether the date of every row on show lies within the list's width, and each row is as
    // wide as the list.
    function datesWithinTheList(view: ListView): void {
        const first = view.indexAt(0, view.contentY);
        const last = view.indexAt(0, view.contentY + view.height - 1);
        verify(first >= 0 && last >= first, "rows are on show");
        for (let row = first; row <= last; ++row) {
            const item = view.itemAtIndex(row);
            compare(item.width, view.width, "row " + row + " is as wide as the list");
            const date = findChild(item, "dateLabel") as Text;
            verify(date !== null, "row " + row + " has a date");
            // The row's layouts place the date when they are polished, before the next frame; until
            // then a row that has just loaded keeps the layout it had as a placeholder. Only these
            // two are waited for: other items of the window may ask to be polished again at any
            // time.
            const line = date.parent as Item;
            verify(waitForPolish(line, 5000) && waitForPolish(line.parent as Item, 5000), "row " + row + " was laid out");
            const left = date.mapToItem(view, 0, 0).x;
            verify(left >= 0 && left + date.width <= view.width, "the date of row " + row + " lies within the list (" + left + " to " + (left + date.width) + " of " + view.width + ")");
        }
    }

    // Starts the session on a store whose inbox holds `rows` messages.
    function startOn(rows: int): void {
        if (rows === million)
            session.startMillion();
        else
            session.startInbox(300, rows);
    }

    // Starts a program on the session's store and shows its window as `showWindow` does.
    function openWindow(rows: int, delegate: var): ListView {
        return showWindow(rows, delegate, windowOf(createProgram(), 0));
    }

    // Puts `delegate` on the message list of `window`, or leaves its own when `delegate` is null,
    // on a store whose inbox holds `rows` messages; attaches the probe to the window, and waits for
    // its first rows and frame.
    function showWindow(rows: int, delegate: var, window: ClientWindow): ListView {
        probe.attach(window);
        window.requestActivate();
        const view = messageView(window);
        // A binding, not a copy: the list narrows once its scroll bar shows.
        testCase.rowWidth = Qt.binding(() => view.width);
        if (delegate !== null)
            view.delegate = delegate as Component;
        verify(idleUntil(() => view.count === rows, 10000), "the list holds " + rows + " rows");
        verify(idleUntil(() => shownRowsLoaded(view), arrival), "the first rows arrived");
        verify(windowDraws(window), "the window draws frames: one that is hidden or covered draws nothing; keep it on screen while measuring");
        // `waitForRendering` waits for a frame that a real window does not draw while nothing in
        // it changes, so the loop runs a few frames' time for the rows that arrived to be drawn.
        probe.idle(100);
        return view;
    }

    // `notches` steps of a mouse wheel downwards, each a notch, a frame apart, returning while
    // the wheel's animation still runs.
    function wheelNotches(view: ListView, notches: int): void {
        for (let notch = 0; notch < notches; ++notch) {
            mouseWheel(view, view.width / 2, view.height / 2, 0, -120);
            probe.idle(step);
        }
    }

    // Forty steps of a mouse wheel downwards, each a notch, a frame apart.
    function wheelScroll(view: ListView): void {
        const start = view.contentY;
        wheelNotches(view, 40);
        verify(idleUntilSettled(view, 10000), "the wheel scroll came to rest");
        verify(view.contentY > start, "the wheel scrolled the list");
    }

    // Three flicks downwards at the view's fastest, each left to come to rest, and each carrying
    // the list more than a screen.
    function flickDown(view: ListView): void {
        const start = view.contentY;
        for (let flick = 0; flick < 3; ++flick) {
            const from = view.contentY;
            view.flick(0, -view.maximumFlickVelocity);
            // In a real window the flick starts moving on the next frame, not at once.
            verify(idleUntil(() => view.moving, 1000), "flick " + flick + " started");
            verify(idleUntil(() => !view.moving, 10000), "flick " + flick + " came to rest");
            verify(view.contentY > from + view.height, "flick " + flick + " carried the list more than a screen");
        }
        verify(view.contentY > start, "the flicks scrolled the list");
    }

    // A jump to the last row, to a far row and back to the first, each left until its rows show.
    function jumps(view: ListView): void {
        const targets = [[view.count - 1, ListView.End], [farRow, ListView.Center], [0, ListView.Beginning]];
        for (const [row, mode] of targets) {
            view.positionViewAtIndex(row, mode);
            verify(idleUntil(() => shownRowsLoaded(view), arrival), "the rows at " + row + " arrived");
            verify(view.itemAtIndex(row) !== null, "row " + row + " is on show");
        }
    }

    // Scrolls down a screen at a time, each screen left until its rows show, until
    // `passCaches` times the cache's rows have been on show, and notes how many were.
    function pass(view: ListView): void {
        const target = passCaches * probe.cacheRows();
        verify(target > 4 * probe.askedMost(), "the pass covers several times the rows asked for at once");
        const first = view.indexAt(0, view.contentY);
        let last = first;
        while (last - first + 1 < target && last < view.count - 1) {
            view.contentY = Math.min(view.contentY + view.height, view.contentHeight - view.height);
            verify(idleUntil(() => shownRowsLoaded(view), arrival), "the rows below " + last + " arrived");
            last = view.indexAt(0, view.contentY + view.height - 1);
        }
        probe.rowsTouched(last - first + 1);
        verify(last - first + 1 >= target, "the pass brought " + target + " rows on show");
    }

    // The resident memory once a window of `rows` messages shows, then after scrolling over many
    // times the cache's rows. With no rows the figure holds one window. With more it holds two, each
    // with its own list, since the window measured is the program's second.
    function memory(rows: int): void {
        startOn(rows);
        const view = measureWindow("memory, " + rows + " rows: the window shown", rows, styledDelegate);
        // A list of no rows has nothing to scroll over.
        if (rows > 0)
            measure("memory, " + rows + " rows: after scrolling over " + passCaches + " caches of rows", true, () => pass(view));
        verify(probe.residentKib() > 0, "the resident memory was read");
    }

    function test_01_memory_0_rows(): void {
        memory(0);
    }

    function test_02_memory_100000_rows(): void {
        memory(100000);
    }

    function test_03_memory_1000000_rows(): void {
        memory(million);
    }

    function test_04_scrolls_and_jumps(): void {
        startOn(million);
        const view = openWindow(million, styledDelegate);
        measure("wheel scroll", false, () => wheelScroll(view));
        measure("flick", false, () => flickDown(view));
        measure("jumps", true, () => jumps(view));
        verify(probe.countData() > 0, "the list's data was read");
        verify(probe.countDelegates() > 0, "delegates were created");
    }

    // Opening, scrolling and flicking the list with `delegate`, measured as `kind`.
    function delegateCost(kind: string, delegate: Component): void {
        startOn(million);
        const view = measureWindow(kind + " delegate: opening", million, delegate);
        measure(kind + " delegate: wheel scroll", false, () => wheelScroll(view));
        measure(kind + " delegate: flick", false, () => flickDown(view));
    }

    function test_05_styled_delegate(): void {
        delegateCost("styled", styledDelegate);
    }

    function test_06_plain_background_delegate(): void {
        delegateCost("plain background", plainDelegate);
    }

    function test_07_bare_delegate(): void {
        const reusedBefore = probe.countReuses();
        delegateCost("bare", bareDelegate);
        verify(probe.countReuses() > reusedBefore, "the list reused bare delegates");
    }

    // End pressed while a wheel scroll is still animating: the list should rest on the last row.
    function test_08_end_after_a_wheel_scroll(): void {
        startOn(million);
        const view = openWindow(million, null);
        verify(idleUntil(() => (view.Window.window as ClientWindow).active, 10000), "the window takes keys");
        view.forceActiveFocus();
        wheelNotches(view, 5);
        keyClick(Qt.Key_End);
        verify(idleUntilSettled(view, 10000), "the list came to rest");
        expectFail("", wheelDefect);
        verify(view.indexAt(0, view.contentY + view.height - 1) === view.count - 1, "End after a wheel scroll lands on the last row");
    }

    // A flick while a wheel scroll is still animating: the flick should carry the list more than
    // a screen, as it does from rest.
    function test_09_flick_after_a_wheel_scroll(): void {
        startOn(million);
        const view = openWindow(million, null);
        wheelNotches(view, 5);
        const from = view.contentY;
        view.flick(0, -view.maximumFlickVelocity);
        verify(idleUntilSettled(view, 10000), "the list came to rest");
        expectFail("", wheelDefect);
        verify(view.contentY > from + view.height, "a flick after a wheel scroll moves the list more than a screen (from " + from + " to " + view.contentY + ")");
    }

    // The end of a million rows with the window's own delegate, captured at the current scale
    // factor; each row on show placed at `index * height` in the list and in the window, and its
    // date within the list.
    function test_10_capture_at_the_end(): void {
        startOn(million);
        const view = openWindow(million, null);
        view.positionViewAtIndex(view.count - 1, ListView.End);
        verify(idleUntil(() => shownRowsLoaded(view), arrival), "the last rows arrived");
        probe.idle(100);

        const first = view.indexAt(0, view.contentY);
        const last = view.indexAt(0, view.contentY + view.height - 1);
        verify(last === view.count - 1, "the last row is on show");
        const top = view.mapToItem(null, 0, 0).y;
        for (let row = first; row <= last; ++row) {
            const item = view.itemAtIndex(row);
            compare(item.y, row * rowHeight, "row " + row + " starts at index * height");
            compare(item.mapToItem(null, 0, 0).y, top + row * rowHeight - view.contentY, "row " + row + " is in place in the window");
        }
        datesWithinTheList(view);

        const path = probe.outputDir() + "/rows-" + Screen.devicePixelRatio + ".png";
        let saved = false;
        verify(view.grabToImage(result => {
            saved = result.saveToFile(path);
        }), "the capture started");
        verify(idleUntil(() => saved, 5000), "the capture was saved to " + path);
        console.info("the capture: " + path);
    }

    // The time from a selection asked of the window to the change that shows it applied, over 1,000
    // selections that alternate between two mailboxes.
    function test_11_hop(): void {
        session.start(3, 300);
        const window = windowOf(createProgram(), 0);
        probe.attach(window);
        const view = messageView(window);
        verify(idleUntil(() => view.count === 150 && shownRowsLoaded(view), arrival), "the window shows its inbox");
        probe.forgetHops();
        measure("hop: 1,000 selections between two mailboxes", true, () => {
            for (let selection = 0; selection < 1000; ++selection) {
                window.windowObject.selectMailbox(1 + selection % 2);
                verify(idleUntil(() => probe.hopCount() > selection, arrival), "selection " + selection + " was shown");
            }
        });
        compare(probe.hopCount(), 1000);
        probe.keepHops();
    }

    // Switches the message list between the mailbox of 100 messages and that of a million, ten
    // times. No turn of the loop may take longer than a frame.
    function test_12_switch_to_a_million(): void {
        startOn(million);
        const view = openWindow(million, null);
        const window = view.Window.window as ClientWindow;
        // The record's frame times are intervals between swaps, which include waits in which
        // nothing changes; the turns of the loop are what is held to a frame.
        measure("switch between 100 and a million rows, ten times", true, () => {
            for (let round = 0; round < 10; ++round) {
                window.windowObject.selectMailbox(1);
                verify(idleUntil(() => view.count === 100 && shownRowsLoaded(view), arrival), "the 100 rows show");
                probe.idle(step);
                window.windowObject.selectMailbox(0);
                verify(idleUntil(() => view.count === million && shownRowsLoaded(view), arrival), "the million rows show");
                probe.idle(step);
            }
        });
        verify(probe.lastLongestTurnMs() <= probe.lastBudgetMs(), "a switch held the loop for " + probe.lastLongestTurnMs() + " ms, more than " + probe.lastBudgetMs() + " ms");
    }

    // Rows asked for in one window while a list of a million rows opens in another: how long they
    // take to arrive, ten times.
    function test_13_rows_while_another_list_opens(): void {
        startOn(million);
        const program = createProgram();
        const first = windowOf(program, 0);
        session.requestWindow();
        const second = windowOf(program, 1);
        // Side by side, so that neither is wholly covered, which would stop its frames.
        first.width = 700;
        second.width = 700;
        first.x = 0;
        second.x = 720;
        probe.attach(second);
        second.requestActivate();
        const scrolled = messageView(first);
        const opened = messageView(second);
        verify(idleUntil(() => scrolled.count === million && shownRowsLoaded(scrolled), arrival), "the first window shows its rows");
        verify(idleUntil(() => opened.count === million && shownRowsLoaded(opened), arrival), "the second window shows its rows");
        second.windowObject.selectMailbox(1);
        verify(idleUntil(() => opened.count === 100 && shownRowsLoaded(opened), arrival), "the 100 rows show");
        const list = scrolled.model as MessageListModel;
        measure("rows asked for while a list of a million rows opens in another window", true, () => {
            for (let round = 0; round < 10; ++round) {
                // Far from the rows of the rounds before, so that none is held.
                const row = 50000 + round * 90000;
                probe.forgetHops();
                second.windowObject.selectMailbox(0);
                // The selection is shown once the core has passed the opening on to the store.
                verify(idleUntil(() => probe.hopCount() > 0, arrival), "the selection of the million shows");
                verify(opened.count !== million, "the million rows are still on their way");
                probe.forgetAsk(list);
                scrolled.positionViewAtIndex(row, ListView.Center);
                verify(idleUntil(() => shownRowsLoaded(scrolled), arrival), "the rows at " + row + " arrived");
                verify(probe.keepAsk(list) >= 0, "the rows asked for were timed");
                verify(idleUntil(() => opened.count === million && shownRowsLoaded(opened), arrival), "the million rows show");
                second.windowObject.selectMailbox(1);
                verify(idleUntil(() => opened.count === 100 && shownRowsLoaded(opened), arrival), "the 100 rows show");
            }
        });
    }
}
