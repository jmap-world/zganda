// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The four panes of a window and the two dividers between them, over a store of three mailboxes and
// forty messages: the sizes they start with, how a divider moves by key and by pointer and what it
// asks of the core, where the reading pane is, which pane gives way when room is short, and the
// order of the panes from right to left.
//
// The sizes are in the unit the window takes from its font, so each test sets the window's width in
// that unit. A pointer is moved by its place over the panes, which stay still, and not by its place
// over the divider, which moves with it.

import QtQuick
import QtTest
import org.zganda.shell

TestCase {
    id: testCase

    readonly property int unit: FontUnit.pixels
    // The program of the test that runs.
    property Main current: null

    name: "Frame"
    when: windowShown

    Component {
        id: sessionComponent

        TestSession {}
    }

    Component {
        id: programComponent

        Main {}
    }

    Component {
        id: spyComponent

        SignalSpy {}
    }

    // The first window of a process may warn about the fonts and icon themes it loads once. This one
    // does, so that the tests fail on any warning of their own.
    function initTestCase(): void {
        const session = sessionComponent.createObject(testCase) as TestSession;
        session.start(1, 1);
        const program = programComponent.createObject(testCase) as Main;
        draw(firstOf(program));
        program.destroy();
        session.destroy();
        wait(0);
    }

    // Two warnings are let through. One is Qt's, as tst_window.qml says. The other, of two lines, is
    // on a binding of Kirigami's page row, and was seen only in a window from right to left.
    function init(): void {
        failOnWarning(/^(?!DelegateModel::cancel: index out range [0-9]+ [0-9]+$|QQmlExpression: Expression \S+\/org\/kde\/kirigami\/controls\/PageRow\.qml|    QQuickRectangle::gradient$)/);
    }

    function firstOf(program: Main): ClientWindow {
        tryVerify(() => {
            const window = program.windows.objectAt(0) as ClientWindow;
            return window !== null && (findChild(window, "panes") as Loader).status === Loader.Ready;
        }, 10000, "the window and its panes were created");
        return program.windows.objectAt(0) as ClientWindow;
    }

    function draw(window: ClientWindow): void {
        // The wait is for the next frame, which a window already drawn would not make unasked.
        window.update();
        verify(waitForRendering(window.contentItem, 10000), "the window is drawn");
    }

    // A window `units` wide that takes keys and shows its lists.
    function openWindow(units: int): ClientWindow {
        const session = createTemporaryObject(sessionComponent, testCase) as TestSession;
        session.start(3, 40);
        current = createTemporaryObject(programComponent, testCase) as Main;
        const window = firstOf(current);
        window.width = units * unit;
        draw(window);
        window.requestActivate();
        tryCompare(window, "active", true, 10000);
        tryCompare(findChild(window, "messageView"), "count", 20, 10000);
        return window;
    }

    function part(window: ClientWindow, name: string): Item {
        const found = findChild(window, name) as Item;
        verify(found !== null, "the window has its " + name);
        return found;
    }

    // Waits until the pane `name` is `units` wide, give or take `slack` pixels.
    function tryWidth(window: ClientWindow, name: string, units: real, slack: real): void {
        const pane = part(window, name);
        tryVerify(() => Math.abs(pane.width - units * unit) <= slack, 5000, name + " is " + units + " units wide, not " + pane.width / unit);
    }

    // Moves the focus by Tab until it is on the item `name`.
    function tabTo(window: ClientWindow, name: string): void {
        for (let steps = 0; steps < 12 && window.activeFocusItem?.objectName !== name; ++steps)
            keyClick(Qt.Key_Tab);
        compare(window.activeFocusItem?.objectName, name, "Tab reached it");
    }

    function spyOn(object: QtObject, signalName: string): SignalSpy {
        return createTemporaryObject(spyComponent, testCase, {
            "target": object,
            "signalName": signalName
        }) as SignalSpy;
    }

    function middleOf(window: ClientWindow, name: string): point {
        const item = part(window, name);
        return item.mapToItem(part(window, "panes"), item.width / 2, item.height / 2);
    }

    // Presses the divider `name` and moves it by `dx` and `dy` in several steps, without letting go.
    // Returns where the pointer is.
    function drag(window: ClientWindow, name: string, dx: int, dy: int): point {
        const panes = part(window, "panes");
        const from = middleOf(window, name);
        mousePress(panes, from.x, from.y);
        for (let step = 1; step <= 4; ++step)
            mouseMove(panes, from.x + Math.round(dx * step / 4), from.y + Math.round(dy * step / 4));
        return Qt.point(from.x + dx, from.y + dy);
    }

    function release(window: ClientWindow, at: point): void {
        mouseRelease(part(window, "panes"), at.x, at.y);
    }

    function test_the_panes_start_at_the_principles_widths(): void {
        const window = openWindow(70);
        tryWidth(window, "mailboxPane", 15, 0);
        tryWidth(window, "messagePane", 22, 0);
        // Two dividers, each thinner than a unit, are between the three.
        tryWidth(window, "readingPane", 33, unit);
        verify(!part(window, "detailsPanel").visible, "the details panel has no room");
        window.width = 77 * unit;
        tryCompare(part(window, "detailsPanel"), "visible", true, 5000);
        tryWidth(window, "detailsPanel", 16, 0);
        tryWidth(window, "mailboxPane", 15, 0);
        // The three lines are all that is missing.
        tryWidth(window, "messagePane", 22, 3);
    }

    // Two taps of a key in one turn of the event loop, before the first is laid out.
    function test_two_quick_taps_are_two_steps(): void {
        const window = openWindow(76);
        tabTo(window, "treeDivider");
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Right);
        tryCompare(window.windowObject, "treeWidth", 170, 5000);
        tryWidth(window, "mailboxPane", 17, 0);
    }

    function test_an_arrow_moves_the_focused_divider_one_grid_unit_data(): var {
        return [
            {
                "tag": "tree, right",
                "divider": "treeDivider",
                "pane": "mailboxPane",
                "size": "treeWidth",
                "key": Qt.Key_Right,
                "units": 16
            },
            {
                "tag": "tree, left",
                "divider": "treeDivider",
                "pane": "mailboxPane",
                "size": "treeWidth",
                "key": Qt.Key_Left,
                "units": 14
            },
            {
                "tag": "tree, home",
                "divider": "treeDivider",
                "pane": "mailboxPane",
                "size": "treeWidth",
                "key": Qt.Key_Home,
                "units": 10
            },
            {
                "tag": "tree, end",
                "divider": "treeDivider",
                "pane": "mailboxPane",
                "size": "treeWidth",
                "key": Qt.Key_End,
                "units": 25
            },
            {
                "tag": "list, right",
                "divider": "listDivider",
                "pane": "messagePane",
                "size": "listWidth",
                "key": Qt.Key_Right,
                "units": 23
            },
            {
                "tag": "list, home",
                "divider": "listDivider",
                "pane": "messagePane",
                "size": "listWidth",
                "key": Qt.Key_Home,
                "units": 16
            }
        ];
    }

    function test_an_arrow_moves_the_focused_divider_one_grid_unit(data: var): void {
        const window = openWindow(76);
        const object = window.windowObject;
        tabTo(window, data.divider);
        const before = object[data.size];
        keyPress(data.key);
        tryWidth(window, data.pane, data.units, 0);
        wait(50);
        compare(object[data.size], before, "the core is told nothing while the key is down");
        keyRelease(data.key);
        tryCompare(object, data.size, data.units * 10, 5000);
        tryWidth(window, data.pane, data.units, 0);
    }

    // A key held down moves the divider again and again, and the core is asked once.
    function test_a_held_key_posts_one_width(): void {
        const window = openWindow(76);
        tabTo(window, "treeDivider");
        const spy = spyOn(window.windowObject, "treeWidthChanged");
        keyPress(Qt.Key_Right);
        keyPress(Qt.Key_Right);
        keyPress(Qt.Key_Right);
        keyRelease(Qt.Key_Right);
        tryCompare(window.windowObject, "treeWidth", 180, 5000);
        tryWidth(window, "mailboxPane", 18, 0);
        wait(50);
        compare(spy.count, 1);
    }

    // End stops where the panes after the divider are at their smallest.
    function test_end_takes_no_more_than_there_is(): void {
        const window = openWindow(70);
        tabTo(window, "listDivider");
        keyClick(Qt.Key_End);
        tryWidth(window, "readingPane", 24, 2);
        tryWidth(window, "mailboxPane", 15, 0);
        tryVerify(() => window.windowObject.listWidth > 300, 5000, "the core has the width the list got");
        fuzzyCompare(window.windowObject.listWidth, part(window, "messagePane").width * 10 / unit, 1);
    }

    function test_a_key_with_a_modifier_is_not_the_dividers(): void {
        const window = openWindow(76);
        tabTo(window, "treeDivider");
        keyClick(Qt.Key_Right, Qt.ControlModifier);
        wait(50);
        tryWidth(window, "mailboxPane", 15, 0);
    }

    function test_a_drag_posts_one_width_when_it_ends_data(): var {
        return [
            {
                "tag": "the tree",
                "divider": "treeDivider",
                "pane": "mailboxPane",
                "size": "treeWidth",
                "units": 4
            },
            {
                "tag": "the list",
                "divider": "listDivider",
                "pane": "messagePane",
                "size": "listWidth",
                "units": -3
            }
        ];
    }

    function test_a_drag_posts_one_width_when_it_ends(data: var): void {
        const window = openWindow(76);
        const object = window.windowObject;
        const before = object[data.size];
        const spy = spyOn(object, data.size + "Changed");
        const at = drag(window, data.divider, data.units * unit, 0);
        tryWidth(window, data.pane, before / 10 + data.units, 0);
        wait(50);
        compare(spy.count, 0, "the core is told nothing during the drag");
        release(window, at);
        tryCompare(object, data.size, before + data.units * 10, 5000);
        wait(50);
        compare(spy.count, 1, "one width was posted");
        tryWidth(window, data.pane, before / 10 + data.units, 0);
    }

    function test_a_width_that_arrives_during_a_drag_waits(): void {
        const window = openWindow(76);
        const object = window.windowObject;
        const at = drag(window, "treeDivider", 4 * unit, 0);
        object.moveDivider(ZgandaWindow.TreeDivider, 120);
        tryCompare(object, "treeWidth", 120, 5000);
        wait(50);
        tryWidth(window, "mailboxPane", 19, 0);
        release(window, at);
        tryCompare(object, "treeWidth", 190, 5000);
        tryWidth(window, "mailboxPane", 19, 0);
        object.moveDivider(ZgandaWindow.TreeDivider, 120);
        tryWidth(window, "mailboxPane", 12, 0);
    }

    // A press that moves nothing leaves a pane that gave way free to take its width back.
    function test_a_press_alone_changes_no_width(): void {
        const window = openWindow(58);
        const spy = spyOn(window.windowObject, "listWidthChanged");
        tryWidth(window, "messagePane", 19, 2);
        const at = drag(window, "listDivider", 0, 0);
        draw(window);
        release(window, at);
        window.width = 70 * unit;
        tryWidth(window, "messagePane", 22, 0);
        compare(spy.count, 0);
    }

    function test_the_reading_pane_goes_below_and_hides_data(): var {
        return [
            {
                "tag": "beside",
                "place": ZgandaWindow.Beside
            },
            {
                "tag": "below",
                "place": ZgandaWindow.Below
            },
            {
                "tag": "hidden",
                "place": ZgandaWindow.Hidden
            }
        ];
    }

    function test_the_reading_pane_goes_below_and_hides(data: var): void {
        const window = openWindow(70);
        const object = window.windowObject;
        // From another place, so that each of the three is a change.
        object.placeReadingPane(data.place === ZgandaWindow.Below ? ZgandaWindow.Hidden : ZgandaWindow.Below);
        tryVerify(() => object.readingPane !== ZgandaWindow.Beside, 5000);
        object.placeReadingPane(data.place);
        tryCompare(object, "readingPane", data.place, 5000);
        const list = part(window, "messagePane");
        const reading = part(window, "readingPane");
        const both = part(window, "panes").height;
        tryCompare(reading, "visible", data.place !== ZgandaWindow.Hidden, 5000);
        if (data.place === ZgandaWindow.Beside) {
            tryWidth(window, "messagePane", 22, 0);
            tryWidth(window, "readingPane", 33, unit);
            tryCompare(list, "height", both, 5000);
            return;
        }
        // The list takes the width that the tree leaves.
        tryWidth(window, "messagePane", 55, unit);
        tryWidth(window, "mailboxPane", 15, 0);
        if (data.place === ZgandaWindow.Hidden) {
            tryCompare(list, "height", both, 5000);
            verify(!part(window, "listDivider").visible, "there is nothing to divide");
            return;
        }
        // A reading pane that was hidden has its old size, all the height, until it is laid out.
        tryVerify(() => Math.abs(reading.height - both / 2) <= 2, 5000, "the reading pane has half");
        tryVerify(() => Math.abs(list.height - both / 2) <= 2, 5000, "and so has the list");
        compare(reading.width, list.width);
        tabTo(window, "listDivider");
        compare(part(window, "listDivider").Accessible.name, "Messages height");
        const half = list.height;
        keyClick(Qt.Key_Right);
        wait(50);
        compare(list.height, half, "the keys of the other direction do nothing");
        keyClick(Qt.Key_Down);
        tryVerify(() => Math.abs(list.height - half - unit) <= 1, 5000, "Down makes the list taller");
        tryVerify(() => object.listHeight > 0, 5000, "the core has the height");
        keyClick(Qt.Key_Home);
        tryCompare(list, "height", 8 * unit, 5000);
        keyClick(Qt.Key_End);
        tryVerify(() => Math.abs(reading.height - 8 * unit) <= 2, 5000, "the reading pane keeps its smallest height");
        tryWidth(window, "mailboxPane", 15, 0);
        const at = drag(window, "listDivider", 0, -5 * unit);
        release(window, at);
        tryVerify(() => Math.abs(reading.height - 13 * unit) <= 2, 5000, "a drag moves it too");
        // The width of the list beside the reading pane is another number.
        compare(object.listWidth, 220);
    }

    function test_hiding_the_tree_gives_its_width_to_the_others_and_back(): void {
        const window = openWindow(70);
        const tree = part(window, "mailboxPane");
        tryWidth(window, "readingPane", 33, unit);
        window.windowObject.showTree(false);
        tryCompare(tree, "visible", false, 5000);
        tryWidth(window, "readingPane", 48, unit);
        tryWidth(window, "messagePane", 22, 0);
        verify(!part(window, "treeDivider").visible, "the divider goes with the tree");
        window.windowObject.showTree(true);
        tryCompare(tree, "visible", true, 5000);
        tryWidth(window, "mailboxPane", 15, 0);
        tryWidth(window, "readingPane", 33, unit);
    }

    function checkWhoGivesWay(): void {
        const window = openWindow(72);
        const object = window.windowObject;
        tryWidth(window, "messagePane", 22, 0);
        object.setDetails(ZgandaWindow.Open);
        tryCompare(part(window, "detailsPanel"), "visible", true, 5000);
        tryWidth(window, "detailsPanel", 16, 0);
        // The reading pane is at its smallest, the list gives up the rest, and the tree nothing.
        tryWidth(window, "readingPane", 24, 0);
        tryWidth(window, "messagePane", 17, unit / 2);
        tryWidth(window, "mailboxPane", 15, 0);
        // With the list at its smallest too, the tree gives way.
        window.width = 68 * unit;
        tryWidth(window, "messagePane", 16, 0);
        tryWidth(window, "readingPane", 24, 0);
        tryWidth(window, "mailboxPane", 12, unit / 2);
        compare([object.treeWidth, object.listWidth], [150, 220], "the core kept what the user chose");
        window.width = 72 * unit;
        object.setDetails(ZgandaWindow.Closed);
        tryCompare(part(window, "detailsPanel"), "visible", false, 5000);
        tryWidth(window, "mailboxPane", 15, 0);
        tryWidth(window, "messagePane", 22, 0);
    }

    function test_the_details_panel_opens_as_a_column_and_the_list_gives_way_first(): void {
        checkWhoGivesWay();
    }

    function leftOf(window: ClientWindow, name: string): real {
        return part(window, name).mapToItem(part(window, "panes"), 0, 0).x;
    }

    // The functions named `test_a_right_to_left_` run in a program whose language is Persian.
    function test_a_right_to_left_window_has_its_panes_in_reverse_order(): void {
        const window = openWindow(80);
        const object = window.windowObject;
        tryCompare(part(window, "detailsPanel"), "visible", true, 5000);
        tryWidth(window, "mailboxPane", 15, 0);
        tryWidth(window, "messagePane", 22, 0);
        const order = ["detailsPanel", "readingPane", "messagePane", "mailboxPane"];
        for (let i = 1; i < order.length; ++i)
            tryVerify(() => leftOf(window, order[i]) > leftOf(window, order[i - 1]), 5000, order[i] + " is to the right of " + order[i - 1]);
        tabTo(window, "listDivider");
        keyClick(Qt.Key_Left);
        tryCompare(object, "listWidth", 230, 5000);
        tabTo(window, "treeDivider");
        keyClick(Qt.Key_Left);
        tryCompare(object, "treeWidth", 160, 5000);
        keyClick(Qt.Key_Right);
        tryCompare(object, "treeWidth", 150, 5000);
        keyClick(Qt.Key_Home);
        tryCompare(object, "treeWidth", 100, 5000);
        tryWidth(window, "mailboxPane", 10, 0);
        const at = drag(window, "treeDivider", -4 * unit, 0);
        release(window, at);
        tryCompare(object, "treeWidth", 140, 5000);
        tryWidth(window, "mailboxPane", 14, 0);
        // Below, the list stays above the reading pane.
        object.placeReadingPane(ZgandaWindow.Below);
        tryVerify(() => part(window, "readingPane").y > part(window, "messagePane").y, 5000);
        object.placeReadingPane(ZgandaWindow.Beside);
        tryVerify(() => leftOf(window, "messagePane") > leftOf(window, "readingPane"), 5000);
    }

    function test_a_right_to_left_window_has_the_list_give_way_first(): void {
        checkWhoGivesWay();
    }

    function test_a_divider_is_a_named_separator(): void {
        const window = openWindow(80);
        const tree = part(window, "treeDivider");
        const list = part(window, "listDivider");
        compare(tree.Accessible.role, Accessible.Separator);
        compare(list.Accessible.role, Accessible.Separator);
        compare(tree.Accessible.name, "Mailboxes width");
        compare(list.Accessible.name, "Messages width");
        tabTo(window, "listDivider");
        verify(list.Accessible.focusable, "the divider says that it can have the focus");
        // Shown by more than a colour: the mark is wider than the line.
        const mark = findChild(list, "mark") as Item;
        // It fades in.
        tryCompare(mark, "opacity", 1, 5000);
        verify(mark.visible && mark.width > list.width, "the focus is drawn");
    }

    function test_the_stand_ins_say_no_message_is_shown(): void {
        const window = openWindow(80);
        for (const name of ["readingPane", "detailsPanel"]) {
            const message = findChild(part(window, name), "emptyMessage");
            verify(message !== null, name + " has its message");
            compare(message["visible"], true);
            compare(message["text"], "No message is shown");
        }
    }

    // The unit follows the text size, and with it the widths; the window's own controls do too.
    function test_the_widths_follow_the_text_size(): void {
        const window = openWindow(70);
        const before = unit;
        const points = window.font.pointSize;
        for (let step = 0; step < 5; ++step)
            current.root.zoomIn();
        tryCompare(current.root, "textSize", 200, 5000);
        tryVerify(() => unit > before * 1.8 && unit < before * 2.2, 5000, "the unit is about twice what it was");
        fuzzyCompare(window.font.pointSize, points * 2, 0.1);
        window.width = 70 * unit;
        tryWidth(window, "mailboxPane", 15, 0);
        tryWidth(window, "messagePane", 22, 0);
        current.root.resetZoom();
        tryCompare(testCase, "unit", before, 5000);
    }
}
