// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// Measures the lists page in a real window and writes what it measured to a JSON record: frame
// times while the message list scrolls by wheel and by flick and across jumps; resident memory
// with 0, 100,000 and 1,000,000 rows, once the page shows and after a pass to the end; the list
// with the styled delegate, with its background replaced by a plain Rectangle, and with a bare
// Item; and a capture of the end of a million rows, whose row edges are checked against
// `index * height`.
//
// These tests measure; they check only that each scenario did what it says. They run with
// `just measure-lists`, on the platform's own window system, and never in the slow group.
//
// Frame times are swap times from the window's `frameSwapped`, which the probe stamps on the
// thread that shows each frame; every interval between two frames of a scenario counts, so each
// scenario is continuous motion. While a scenario runs the test waits through the probe's `idle`,
// never through `wait` or `tryVerify`, which sleep the GUI thread for up to 10 ms between turns of
// the loop and so would show as long frames.
//
// Qt Quick Test runs the functions in the order of their names. The numbers in the names put the
// memory scenarios first, before other pages have grown the program's heap, and the capture last.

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
    // A pause between two steps of a scenario, about a frame, in which the event loop runs.
    readonly property int step: 16
    // How long a check waits between two looks.
    readonly property int poll: 10
    // How long the rows on show may take to arrive.
    readonly property int arrival: 5000
    // The jumps of a pass from the first row to the last.
    readonly property int passJumps: 100
    // The row size of the page under test, which the delegates below take.
    property int rowHeight: 0
    property real rowWidth: 0

    name: "Measure"
    when: windowShown
    width: 960
    height: 640
    // A TestCase is hidden unless told otherwise, and so would be the pages created in it.
    visible: true

    ZgandaMeasureProbe {
        id: probe
    }

    Component {
        id: pageComponent

        ListsPage {
            width: testCase.width
            height: testCase.height
        }
    }

    // The page's own delegate, counted.
    Component {
        id: styledDelegate

        MessageDelegate {
            width: testCase.rowWidth
            height: testCase.rowHeight
            Component.onCompleted: probe.delegateCreated()
            ListView.onReused: probe.delegateReused()
        }
    }

    // The page's own delegate with the desktop style's background replaced by a plain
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

    function initTestCase(): void {
        verify(testCase.Window.window !== null, "the test has a window");
        probe.attach(testCase.Window.window);
    }

    function cleanupTestCase(): void {
        probe.describe(rendererName(), Screen.devicePixelRatio);
        const dir = probe.outputDir();
        verify(dir !== "", "the output directory exists");
        const path = dir + "/lists.json";
        verify(probe.write(path), "the record was written to " + path);
        console.info("the record: " + path);
    }

    function messageView(page: ListsPage): ListView {
        const found = findChild(page, "messageView") as ListView;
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

    // Runs `scenario` as the scenario `name`.
    function measure(name: string, scenario: var): void {
        probe.beginScenario(name);
        scenario();
        probe.endScenario();
    }

    // Creates the page over `rows` messages with `delegate` on its message list, and waits for its
    // first rows and frame.
    function openPage(rows: int, delegate: Component): ListView {
        const page = createTemporaryObject(pageComponent, testCase, {
            rows: rows
        }) as ListsPage;
        verify(page !== null, "the page was created");
        testCase.rowHeight = page.messageRowHeight;
        const view = messageView(page);
        testCase.rowWidth = view.width;
        view.delegate = delegate;
        verify(idleUntil(() => view.count === rows, 10000), "the list holds " + rows + " rows");
        verify(idleUntil(() => shownRowsLoaded(view), arrival), "the first rows arrived");
        // `waitForRendering` waits for a frame that a real window does not draw while nothing in
        // it changes, so the loop runs a few frames' time for the rows that arrived to be drawn.
        probe.idle(100);
        return view;
    }

    // Forty steps of a mouse wheel downwards, each a notch, a frame apart.
    function wheelScroll(view: ListView): void {
        const start = view.contentY;
        for (let notch = 0; notch < 40; ++notch) {
            mouseWheel(view, view.width / 2, view.height / 2, 0, -120);
            probe.idle(step);
        }
        verify(idleUntil(() => !view.moving, 10000), "the wheel scroll came to rest");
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

    // A pass from the first row to the last in `passJumps` jumps, each left until its rows show.
    function pass(view: ListView): void {
        for (let jump = 1; jump <= passJumps; ++jump) {
            const row = Math.floor((view.count - 1) * jump / passJumps);
            view.positionViewAtIndex(row, ListView.Center);
            verify(idleUntil(() => shownRowsLoaded(view), arrival), "the rows at " + row + " arrived");
        }
        verify(view.itemAtIndex(view.count - 1) !== null, "the pass reached the last row");
    }

    // The resident memory once a page of `rows` messages shows, then after a pass to its end.
    function memory(rows: int): void {
        let view = null;
        measure("memory, " + rows + " rows: the page shown", () => {
            view = openPage(rows, styledDelegate);
        });
        // A list of no rows has no end to pass to.
        if (rows > 0)
            measure("memory, " + rows + " rows: after a pass to the end", () => pass(view));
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
        const view = openPage(million, styledDelegate);
        // The wheel scroll comes last: in a real window, a jump or a flick made soon after a wheel
        // scroll was seen undone or cut short, the view returning to where the wheel took it.
        measure("jumps", () => jumps(view));
        measure("flick", () => flickDown(view));
        measure("wheel scroll", () => wheelScroll(view));
        verify(probe.countData() > 0, "the list's data was read");
        verify(probe.countDelegates() > 0, "delegates were created");
    }

    // Opening, scrolling and flicking the list with `delegate`, measured as `kind`.
    function delegateCost(kind: string, delegate: Component): void {
        let view = null;
        measure(kind + " delegate: opening", () => {
            view = openPage(million, delegate);
        });
        // The flick before the wheel scroll, as in `test_04_scrolls_and_jumps`.
        measure(kind + " delegate: flick", () => flickDown(view));
        measure(kind + " delegate: wheel scroll", () => wheelScroll(view));
    }

    function test_05_styled_delegate(): void {
        delegateCost("styled", styledDelegate);
    }

    function test_06_plain_background_delegate(): void {
        delegateCost("plain background", plainDelegate);
    }

    function test_07_bare_delegate(): void {
        delegateCost("bare", bareDelegate);
        verify(probe.countReuses() > 0, "the views reused delegates");
    }

    // The end of a million rows, captured at the current scale factor, and each row on show placed
    // at `index * height` in the list and in the window.
    function test_08_capture_at_the_end(): void {
        const view = openPage(million, styledDelegate);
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

        const path = probe.outputDir() + "/rows-" + Screen.devicePixelRatio + ".png";
        let saved = false;
        verify(view.grabToImage(result => {
            saved = result.saveToFile(path);
        }), "the capture started");
        verify(idleUntil(() => saved, 5000), "the capture was saved to " + path);
        console.info("the capture: " + path);
    }
}
