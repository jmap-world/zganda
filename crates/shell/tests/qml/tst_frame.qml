// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The four panes of a window and the two dividers between them, over a store of three mailboxes and
// forty messages: the sizes they start with, how a divider moves by key and by pointer and what it
// asks of the core, where the reading pane is, which pane gives way when room is short, and the
// order of the panes from right to left. And what leaves as the window narrows, and the drawers that
// hold the tree and the details panel then.
//
// The sizes are in the unit the window takes from its font, so each test sets the window's width in
// that unit. A pointer is moved by its place over the panes, which stay still, and not by its place
// over the divider, which moves with it.

import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami
import org.zganda.shell

TestCase {
    id: testCase

    readonly property int unit: FontUnit.pixels
    // The program of the test that runs.
    property Main current: null
    // The session of that program.
    property TestSession session: null
    // What `Motion.reduced` was, while a test has changed it.
    property var motionAsked: undefined

    // A size whose core is the test.
    readonly property PaneDivider.Size ownSize: PaneDivider.Size {
        kept: 150
        smallest: 100
        largest: 250
        extent: 15 * testCase.unit
        room: 10 * testCase.unit
    }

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
    // does, so that the tests fail on any warning of their own. A binding loop is never one of those.
    function initTestCase(): void {
        failOnWarning(/Binding loop/);
        const session = sessionComponent.createObject(testCase) as TestSession;
        session.start(1, 1);
        const program = programComponent.createObject(testCase) as Main;
        draw(firstOf(program));
        program.destroy();
        session.destroy();
        wait(0);
    }

    // One warning is let through, which is Qt's, as tst_window.qml says. From right to left there is
    // another, of two lines, on a binding of Kirigami's page row.
    function init(): void {
        if (Application.layoutDirection === Qt.RightToLeft)
            failOnWarning(/^(?!DelegateModel::cancel: index out range [0-9]+ [0-9]+$|QQmlExpression: Expression \S+\/org\/kde\/kirigami\/controls\/PageRow\.qml:[0-9]+:[0-9]+ depends on non-bindable properties:$|    QQuickRectangle::gradient$)/);
        else
            failOnWarning(/^(?!DelegateModel::cancel: index out range [0-9]+ [0-9]+$)/);
    }

    // What a test of reduced motion changed goes back, whatever the test found.
    function cleanup(): void {
        if (testCase.motionAsked !== undefined)
            Motion.reduced = testCase.motionAsked;
        testCase.motionAsked = undefined;
    }

    function firstOf(program: Main): ClientWindow {
        return windowAt(program, 0);
    }

    // The window at the row `row` of the program's windows, once it and its panes are created.
    function windowAt(program: Main, row: int): ClientWindow {
        tryVerify(() => {
            const window = program.windows.objectAt(row) as ClientWindow;
            return window !== null && (findChild(window, "panes") as Loader).status === Loader.Ready;
        }, 10000, "the window and its panes were created");
        return program.windows.objectAt(row) as ClientWindow;
    }

    function draw(window: ClientWindow): void {
        // The wait is for the next frame, which a window already drawn would not make unasked.
        window.update();
        verify(waitForRendering(window.contentItem, 10000), "the window is drawn");
    }

    // A window `units` wide that takes keys and shows its lists.
    function openWindow(units: int, mailboxes = 3, messages = 40, logFolder = false): ClientWindow {
        testCase.session = createTemporaryObject(sessionComponent, testCase) as TestSession;
        if (logFolder)
            testCase.session.startWithLogFolder(mailboxes, messages);
        else
            testCase.session.start(mailboxes, messages);
        current = createTemporaryObject(programComponent, testCase) as Main;
        const window = firstOf(current);
        window.width = units * unit;
        draw(window);
        window.requestActivate();
        tryCompare(window, "active", true, 10000);
        // The inbox holds every second message.
        tryCompare(findChild(window, "messageView"), "count", messages / 2, 10000);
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

    // Moves the focus by Tab until it is on the item `name`, or on a row of it.
    function tabTo(window: ClientWindow, name: string): void {
        const item = part(window, name);
        for (let steps = 0; steps < 12 && !item.activeFocus; ++steps)
            keyClick(Qt.Key_Tab);
        verify(item.activeFocus, "Tab reached " + name);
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

    // The core answers the first of two moves after the second was posted.
    function test_an_answer_to_an_earlier_move_changes_nothing(): void {
        const size = ownSize;
        size.move(160);
        size.end();
        size.move(170);
        size.end();
        size.kept = 160;
        compare(size.tenths, 170);
        size.kept = 170;
        compare(size.tenths, 170);
        size.kept = 120;
        compare(size.tenths, 120, "the core has its say again");
        // One change may answer two moves, and then hold another size than either.
        size.move(130);
        size.end();
        size.kept = 200;
        compare(size.tenths, 200);
    }

    function test_a_key_that_finds_no_room_changes_no_width_data(): var {
        return [
            {
                "tag": "tree, right",
                "divider": "treeDivider",
                "size": "treeWidth",
                "width": 54,
                "key": Qt.Key_Right
            },
            {
                "tag": "tree, end",
                "divider": "treeDivider",
                "size": "treeWidth",
                "width": 54,
                "key": Qt.Key_End
            },
            {
                "tag": "list, right",
                "divider": "listDivider",
                "size": "listWidth",
                "width": 58,
                "key": Qt.Key_Right
            },
            {
                "tag": "list, end",
                "divider": "listDivider",
                "size": "listWidth",
                "width": 58,
                "key": Qt.Key_End
            }
        ];
    }

    // In each window the pane has given way, and every pane after it is at its smallest. The pane
    // takes its width back when there is room.
    function test_a_key_that_finds_no_room_changes_no_width(data: var): void {
        const window = openWindow(data.width);
        const spy = spyOn(window.windowObject, data.size + "Changed");
        tryWidth(window, "readingPane", 24, 0);
        tabTo(window, data.divider);
        keyClick(data.key);
        keyClick(data.key);
        wait(50);
        compare(spy.count, 0, "nothing was posted");
        window.width = 70 * unit;
        tryWidth(window, "messagePane", 22, 0);
        tryWidth(window, "mailboxPane", 15, 0);
    }

    // A drag that begins while a key is down ends the key's move. Each posts its own width.
    function test_a_drag_ends_the_move_of_a_key(): void {
        const window = openWindow(76);
        const object = window.windowObject;
        tabTo(window, "treeDivider");
        const spy = spyOn(object, "treeWidthChanged");
        keyPress(Qt.Key_Right);
        tryWidth(window, "mailboxPane", 16, 0);
        const at = drag(window, "treeDivider", 3 * unit, 0);
        tryCompare(object, "treeWidth", 160, 5000);
        keyRelease(Qt.Key_Right);
        wait(50);
        tryWidth(window, "mailboxPane", 19, 0);
        compare(spy.count, 1, "the release of the key posts nothing");
        release(window, at);
        tryCompare(object, "treeWidth", 190, 5000);
        wait(50);
        compare(spy.count, 2);
        tryWidth(window, "mailboxPane", 19, 0);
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

    // The reading pane changes its place while the list's divider is moved: the move ends there, and
    // the other size of the list is as it was.
    function test_another_place_ends_a_move_data(): var {
        return [
            {
                "tag": "of a key",
                "dragged": false,
                "units": 23
            },
            {
                "tag": "of the pointer",
                "dragged": true,
                "units": 25
            }
        ];
    }

    function test_another_place_ends_a_move(data: var): void {
        const window = openWindow(76);
        const object = window.windowObject;
        const list = part(window, "messagePane");
        const both = part(window, "panes").height;
        tabTo(window, "listDivider");
        let at = Qt.point(0, 0);
        if (data.dragged)
            at = drag(window, "listDivider", 3 * unit, 0);
        else
            keyPress(Qt.Key_Right);
        tryWidth(window, "messagePane", data.units, 0);
        object.placeReadingPane(ZgandaWindow.Below);
        tryCompare(object, "listWidth", data.units * 10, 5000);
        if (data.dragged)
            release(window, at);
        else
            keyRelease(Qt.Key_Right);
        wait(50);
        compare(object.listHeight, 0, "no height was posted");
        tryVerify(() => Math.abs(list.height - both / 2) <= 2, 5000, "the list has half the height");
        object.placeReadingPane(ZgandaWindow.Beside);
        tryWidth(window, "messagePane", data.units, 0);
        object.moveDivider(ZgandaWindow.ListDivider, 200);
        tryWidth(window, "messagePane", 20, 0);
    }

    // The same, when the reading pane goes and the list takes its width.
    function test_hiding_the_reading_pane_ends_a_drag(): void {
        const window = openWindow(76);
        const object = window.windowObject;
        const at = drag(window, "listDivider", 3 * unit, 0);
        object.placeReadingPane(ZgandaWindow.Hidden);
        tryCompare(object, "listWidth", 250, 5000);
        tryWidth(window, "messagePane", 61, unit);
        release(window, at);
        wait(50);
        compare(object.listWidth, 250);
        object.placeReadingPane(ZgandaWindow.Beside);
        tryWidth(window, "messagePane", 25, 0);
    }

    function test_the_focus_stays_when_the_reading_pane_goes_below_data(): var {
        return [
            {
                "tag": "on the list",
                "item": "messageView"
            },
            {
                "tag": "on the divider",
                "item": "listDivider"
            }
        ];
    }

    function test_the_focus_stays_when_the_reading_pane_goes_below(data: var): void {
        const window = openWindow(76);
        const object = window.windowObject;
        const view = findChild(window, "messageView") as ListView;
        view.currentIndex = 3;
        tabTo(window, data.item);
        const focused = window.activeFocusItem;
        for (const place of [ZgandaWindow.Below, ZgandaWindow.Beside]) {
            object.placeReadingPane(place);
            tryCompare(object, "readingPane", place, 5000);
            draw(window);
            compare(window.activeFocusItem, focused);
            compare(view.currentIndex, 3);
        }
    }

    function test_what_goes_gives_the_list_the_focus_data(): var {
        return [
            {
                "tag": "the tree",
                "item": "mailboxView",
                "divider": "treeDivider",
                "size": "treeWidth"
            },
            {
                "tag": "the divider of the tree",
                "item": "treeDivider",
                "divider": "treeDivider",
                "size": "treeWidth"
            },
            {
                "tag": "the divider of the list",
                "item": "listDivider",
                "divider": "listDivider",
                "size": "listWidth"
            }
        ];
    }

    function test_what_goes_gives_the_list_the_focus(data: var): void {
        const window = openWindow(76);
        const object = window.windowObject;
        const view = findChild(window, "messageView") as ListView;
        tabTo(window, data.item);
        if (data.divider === "treeDivider")
            object.showTree(false);
        else
            object.placeReadingPane(ZgandaWindow.Hidden);
        tryCompare(part(window, data.divider), "visible", false, 5000);
        const before = object[data.size];
        keyClick(Qt.Key_Right);
        wait(50);
        compare(object[data.size], before, "the hidden divider takes no key");
        verify(view.activeFocus, "the list has the focus");
        keyClick(Qt.Key_Down);
        compare(view.currentIndex, 0, "and its keys work");
    }

    // A window that closes with the focus on a divider does so without a warning.
    function test_a_window_closes_with_the_focus_on_a_divider(): void {
        const window = openWindow(76);
        tabTo(window, "treeDivider");
        window.close();
        tryCompare(current.windows, "count", 0, 5000);
    }

    function checkHiding(): void {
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
        window.windowObject.placeReadingPane(ZgandaWindow.Hidden);
        tryWidth(window, "messagePane", 55, unit);
        tryWidth(window, "mailboxPane", 15, 0);
        window.windowObject.placeReadingPane(ZgandaWindow.Beside);
        tryWidth(window, "messagePane", 22, 0);
        tryWidth(window, "readingPane", 33, unit);
    }

    function test_hiding_the_tree_gives_its_width_to_the_others_and_back(): void {
        checkHiding();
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

    function test_a_right_to_left_window_hides_the_tree_and_the_reading_pane(): void {
        checkHiding();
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

    function panesOf(window: ClientWindow): Panes {
        return (findChild(window, "panes") as Loader).item as Panes;
    }

    // Whether the drawer of the pane `name` is what shows it, and not a column of the window.
    function inDrawer(window: ClientWindow, name: string): bool {
        const panes = part(window, "panes");
        for (let item = part(window, name); item !== null; item = item.parent) {
            if (item === panes)
                return false;
        }
        return true;
    }

    // Sets the width, in units, and waits for the window to draw it.
    function narrow(window: ClientWindow, units: int): void {
        window.width = units * unit;
        draw(window);
    }

    function openTreeDrawer(window: ClientWindow): void {
        panesOf(window).toggleTree();
        tryCompare(panesOf(window), "treeOnScreen", true, 5000);
        tryCompare(part(window, "mailboxView"), "activeFocus", true, 5000);
    }

    function openDetailsDrawer(window: ClientWindow): void {
        panesOf(window).toggleDetails();
        tryCompare(panesOf(window), "detailsOnScreen", true, 5000);
    }

    // The drawer is closed, and has finished closing.
    function tryClosed(window: ClientWindow, property: string): void {
        tryCompare(panesOf(window), property, false, 5000);
    }

    function test_what_leaves_at_each_width_data(): var {
        const rows = [];
        const add = (units, tree, reading, details) => rows.push({
                "tag": units + " units",
                "units": units,
                "tree": tree,
                "reading": reading,
                "details": details
            });
        add(80, "column", true, "column");
        add(70, "column", true, "column");
        add(66, "column", true, "column");
        add(65, "column", true, "drawer");
        add(60, "column", true, "drawer");
        add(50, "column", true, "drawer");
        add(49, "column", false, "drawer");
        add(40, "column", false, "drawer");
        add(26, "column", false, "drawer");
        add(25, "drawer", false, "drawer");
        add(20, "drawer", false, "drawer");
        return rows;
    }

    function test_what_leaves_at_each_width(data: var): void {
        const window = openWindow(80);
        const object = window.windowObject;
        const panes = panesOf(window);
        object.setDetails(ZgandaWindow.Open);
        tryCompare(object, "details", ZgandaWindow.Open, 5000);
        narrow(window, data.units);
        compare(window.widthUnits, data.units);
        tryCompare(part(window, "readingPane"), "visible", data.reading, 5000);
        tryCompare(part(window, "messagePane"), "visible", true, 5000);
        tryCompare(part(window, "mailboxPane"), "visible", data.tree === "column", 5000);
        tryCompare(part(window, "detailsPanel"), "visible", data.details === "column", 5000);
        compare(panes.treeOnScreen, data.tree === "column");
        compare(panes.detailsOnScreen, data.details === "column");
        const treeSpy = spyOn(object, "treeShownChanged");
        const detailsSpy = spyOn(object, "detailsChanged");
        if (data.tree === "drawer") {
            openTreeDrawer(window);
            verify(inDrawer(window, "mailboxPane"), "the tree is over the list");
            verify(part(window, "mailboxPane").visible, "and is shown");
            panes.toggleTree();
            tryClosed(window, "treeOnScreen");
        }
        if (data.details === "drawer") {
            openDetailsDrawer(window);
            panes.toggleDetails();
            tryClosed(window, "detailsOnScreen");
        }
        wait(50);
        compare(treeSpy.count, 0, "a drawer posts nothing");
        compare(detailsSpy.count, 0, "a drawer posts nothing");
        compare([object.treeShown, object.details], [true, ZgandaWindow.Open]);
    }

    function test_a_toggle_where_the_pane_is_a_column_asks_the_core(): void {
        const window = openWindow(80);
        const object = window.windowObject;
        const panes = panesOf(window);
        // Automatic details show at this width.
        tryCompare(panes, "detailsOnScreen", true, 5000);
        panes.toggleDetails();
        tryCompare(object, "details", ZgandaWindow.Closed, 5000);
        tryCompare(panes, "detailsOnScreen", false, 5000);
        panes.toggleDetails();
        tryCompare(object, "details", ZgandaWindow.Open, 5000);
        tryCompare(panes, "detailsOnScreen", true, 5000);
        panes.toggleTree();
        tryCompare(object, "treeShown", false, 5000);
        tryCompare(panes, "treeOnScreen", false, 5000);
        panes.toggleTree();
        tryCompare(object, "treeShown", true, 5000);
        tryCompare(panes, "treeOnScreen", true, 5000);
    }

    function test_automatic_details_show_from_77_units(): void {
        const window = openWindow(76);
        const panes = panesOf(window);
        compare(window.windowObject.details, ZgandaWindow.Automatic);
        compare(panes.detailsOnScreen, false);
        narrow(window, 77);
        tryCompare(panes, "detailsOnScreen", true, 5000);
        verify(part(window, "detailsPanel").visible);
        narrow(window, 76);
        tryCompare(panes, "detailsOnScreen", false, 5000);
        compare(window.windowObject.details, ZgandaWindow.Automatic);
    }

    function test_the_tree_drawer_opens_takes_focus_and_closes_on_a_choice_data(): var {
        return [
            {
                "tag": "Enter",
                "key": Qt.Key_Return,
                "chosen": true
            },
            {
                "tag": "Space",
                "key": Qt.Key_Space,
                "chosen": true
            },
            {
                "tag": "a click",
                "key": 0,
                "chosen": true
            },
            {
                "tag": "Escape",
                "key": Qt.Key_Escape,
                "chosen": false
            }
        ];
    }

    function test_the_tree_drawer_opens_takes_focus_and_closes_on_a_choice(data: var): void {
        const window = openWindow(20);
        const tree = findChild(window, "mailboxView") as ListView;
        openTreeDrawer(window);
        // The tree is at the leading side.
        const pane = part(window, "mailboxPane");
        tryVerify(() => Math.abs(pane.mapToItem(window.contentItem, 0, 0).x) <= 1, 5000, "the drawer is at the left");
        // Focus stays in the drawer.
        for (let i = 0; i < 4; ++i) {
            keyClick(Qt.Key_Tab);
            verify(tree.activeFocus, "Tab stays in the drawer");
        }
        keyClick(Qt.Key_Down);
        const second = tree.itemAtIndex(1) as MailboxDelegate;
        if (data.key === 0)
            mouseClick(second);
        else
            keyClick(data.key);
        tryClosed(window, "treeOnScreen");
        tryCompare(part(window, "messageView"), "activeFocus", true, 5000);
        tryCompare(second, "selected", data.chosen, 5000);
        // The mailbox that is open already is a choice too.
        openTreeDrawer(window);
        keyClick(Qt.Key_Return);
        tryClosed(window, "treeOnScreen");
        tryCompare(part(window, "messageView"), "activeFocus", true, 5000);
    }

    function test_the_details_drawer_opens_takes_focus_and_gives_it_back(): void {
        const window = openWindow(60);
        const view = part(window, "messageView");
        verify(view.activeFocus);
        openDetailsDrawer(window);
        tryCompare(view, "activeFocus", false, 5000);
        const panel = part(window, "detailsDrawerPanel");
        // At the trailing side.
        tryVerify(() => Math.abs(panel.mapToItem(window.contentItem, panel.width, 0).x - window.width) <= unit, 5000, "the drawer is at the right");
        compare(findChild(panel, "emptyMessage")["text"], "No message is shown");
        keyClick(Qt.Key_Escape);
        tryClosed(window, "detailsOnScreen");
        tryCompare(view, "activeFocus", true, 5000);
    }

    // One tree, not a second view of the model: its row and its scroll position hold.
    function test_the_tree_keeps_its_row_and_scroll_between_column_and_drawer(): void {
        const window = openWindow(70, 30);
        window.height = 256;
        draw(window);
        const tree = findChild(window, "mailboxView") as ListView;
        tryVerify(() => tree.count > 20, 5000);
        tree.currentIndex = 15;
        tree.positionViewAtIndex(15, ListView.Beginning);
        tree.forceActiveFocus();
        draw(window);
        const scrolled = tree.contentY;
        verify(scrolled > 0, "the tree is scrolled");
        narrow(window, 20);
        openTreeDrawer(window);
        compare(findChild(window, "mailboxView"), tree);
        compare(tree.currentIndex, 15);
        fuzzyCompare(tree.contentY, scrolled, 1);
        narrow(window, 70);
        tryCompare(part(window, "mailboxPane"), "visible", true, 5000);
        verify(!inDrawer(window, "mailboxPane"), "the tree is a column again");
        compare(findChild(window, "mailboxView"), tree);
        compare(tree.currentIndex, 15);
        fuzzyCompare(tree.contentY, scrolled, 1);
    }

    function test_a_drawer_closes_when_the_window_widens_and_the_core_kept_its_choice_data(): var {
        return [
            {
                "tag": "shown and open",
                "tree": true,
                "details": ZgandaWindow.Open
            },
            {
                "tag": "hidden and closed",
                "tree": false,
                "details": ZgandaWindow.Closed
            }
        ];
    }

    function test_a_drawer_closes_when_the_window_widens_and_the_core_kept_its_choice(data: var): void {
        const window = openWindow(70);
        const object = window.windowObject;
        const panes = panesOf(window);
        object.showTree(data.tree);
        object.setDetails(data.details);
        tryCompare(object, "treeShown", data.tree, 5000);
        tryCompare(object, "details", data.details, 5000);
        const treeSpy = spyOn(object, "treeShownChanged");
        const detailsSpy = spyOn(object, "detailsChanged");
        for (const name of ["tree", "details"]) {
            narrow(window, 20);
            if (name === "tree")
                openTreeDrawer(window);
            else
                openDetailsDrawer(window);
            narrow(window, 70);
            tryCompare(panes, "treeOnScreen", data.tree, 5000);
            tryCompare(panes, "detailsOnScreen", data.details === ZgandaWindow.Open, 5000);
            tryCompare(part(window, "mailboxPane"), "visible", data.tree, 5000);
            tryCompare(part(window, "detailsPanel"), "visible", data.details === ZgandaWindow.Open, 5000);
            tryCompare(part(window, "messageView"), "activeFocus", true, 5000);
        }
        wait(50);
        compare(treeSpy.count, 0);
        compare(detailsSpy.count, 0);
    }

    function test_a_drawer_never_opens_by_itself(): void {
        const window = openWindow(80);
        const object = window.windowObject;
        const panes = panesOf(window);
        object.setDetails(ZgandaWindow.Open);
        tryCompare(panes, "detailsOnScreen", true, 5000);
        const check = () => {
            narrow(window, 20);
            wait(50);
            compare(panes.treeOnScreen, false);
            compare(panes.detailsOnScreen, false);
            narrow(window, 80);
            tryCompare(panes, "treeOnScreen", true, 5000);
        };
        check();
        // Nor once it was opened and closed again.
        narrow(window, 20);
        openTreeDrawer(window);
        keyClick(Qt.Key_Escape);
        tryClosed(window, "treeOnScreen");
        openDetailsDrawer(window);
        keyClick(Qt.Key_Escape);
        tryClosed(window, "detailsOnScreen");
        narrow(window, 80);
        check();
    }

    function test_narrowing_gives_the_list_the_focus_data(): var {
        return [
            {
                "tag": "from the tree",
                "item": "mailboxView",
                "units": 20,
                "before": false
            },
            {
                "tag": "from the tree whose drawer was used",
                "item": "mailboxView",
                "units": 20,
                "before": true
            },
            {
                "tag": "from the divider of the tree",
                "item": "treeDivider",
                "units": 20,
                "before": false
            },
            {
                "tag": "from the divider of the list",
                "item": "listDivider",
                "units": 40,
                "before": false
            }
        ];
    }

    function test_narrowing_gives_the_list_the_focus(data: var): void {
        const window = openWindow(70);
        if (data.before) {
            narrow(window, 20);
            openTreeDrawer(window);
            keyClick(Qt.Key_Escape);
            tryClosed(window, "treeOnScreen");
            narrow(window, 70);
        }
        tabTo(window, data.item);
        narrow(window, data.units);
        tryCompare(part(window, "messageView"), "activeFocus", true, 5000);
    }

    // The details drawer gives the focus back to what had it, which may have left by then.
    function test_a_drawer_gives_no_focus_to_what_has_left(): void {
        const window = openWindow(60);
        tabTo(window, "mailboxView");
        openDetailsDrawer(window);
        narrow(window, 20);
        keyClick(Qt.Key_Escape);
        tryClosed(window, "detailsOnScreen");
        tryCompare(part(window, "messageView"), "activeFocus", true, 5000);
    }

    function test_opening_a_drawer_closes_the_other_data(): var {
        return [
            {
                "tag": "the tree over the details",
                "tree": true
            },
            {
                "tag": "the details over the tree",
                "tree": false
            }
        ];
    }

    // Both are modal, so the one behind would keep the window from the one with the focus.
    function test_opening_a_drawer_closes_the_other(data: var): void {
        const window = openWindow(20);
        const list = part(window, "messageView");
        const tree = part(window, "mailboxView");
        if (data.tree) {
            openDetailsDrawer(window);
            openTreeDrawer(window);
            tryClosed(window, "detailsOnScreen");
            wait(50);
            verify(tree.activeFocus, "the tree keeps the focus");
            keyClick(Qt.Key_Return);
            tryClosed(window, "treeOnScreen");
        } else {
            openTreeDrawer(window);
            openDetailsDrawer(window);
            tryClosed(window, "treeOnScreen");
            wait(50);
            verify(!list.activeFocus && !tree.activeFocus, "the details drawer has the focus");
            keyClick(Qt.Key_Escape);
            tryClosed(window, "detailsOnScreen");
        }
        tryCompare(list, "activeFocus", true, 5000);
    }

    function isInside(item: Item, ancestor: Item): bool {
        for (let at = item; at !== null; at = at.parent) {
            if (at === ancestor)
                return true;
        }
        return false;
    }

    function test_a_drawer_that_closes_late_leaves_the_focus_in_the_open_one_data(): var {
        return [
            {
                "tag": "the details open as the tree closes",
                "tree": true
            },
            {
                "tag": "the tree opens as the details close",
                "tree": false
            }
        ];
    }

    // The closing drawer's exit ends after the other drawer has the focus.
    function test_a_drawer_that_closes_late_leaves_the_focus_in_the_open_one(data: var): void {
        const window = openWindow(20);
        const panes = panesOf(window);
        if (data.tree)
            openTreeDrawer(window);
        else
            openDetailsDrawer(window);
        const closing = data.tree ? panes.treeDrawer : panes.detailsDrawer;
        tryCompare(closing, "opened", true, 5000);
        keyClick(Qt.Key_Escape);
        verify(closing.visible, "the drawer is still closing");
        if (data.tree)
            panes.toggleDetails();
        else
            panes.toggleTree();
        const open = data.tree ? panes.detailsDrawer : panes.treeDrawer;
        tryCompare(closing, "visible", false, 5000);
        tryCompare(open, "opened", true, 5000);
        verify(isInside(window.activeFocusItem, open.contentItem.parent), "the focus is in the open drawer");
    }

    function test_each_drawer_has_the_name_of_its_region(): void {
        const window = openWindow(20);
        const panes = panesOf(window);
        openTreeDrawer(window);
        // The popup's own item is what assistive technology sees.
        tryCompare(panes.treeDrawer.contentItem.parent.Accessible, "name", "Mailboxes", 5000);
        openDetailsDrawer(window);
        tryCompare(panes.detailsDrawer.contentItem.parent.Accessible, "name", "Details", 5000);
    }

    function test_a_drawer_takes_no_time_when_less_motion_is_asked_data(): var {
        return [
            {
                "tag": "the tree",
                "tree": true
            },
            {
                "tag": "the details",
                "tree": false
            }
        ];
    }

    function test_a_drawer_takes_no_time_when_less_motion_is_asked(data: var): void {
        testCase.motionAsked = Motion.reduced;
        Motion.reduced = true;
        const window = openWindow(20);
        const panes = panesOf(window);
        const open = () => data.tree ? openTreeDrawer(window) : openDetailsDrawer(window);
        const shown = data.tree ? "treeOnScreen" : "detailsOnScreen";
        open();
        const drawer = data.tree ? panes.treeDrawer : panes.detailsDrawer;
        compare(drawer.enter.animations[0].duration, 0);
        tryCompare(drawer, "position", 1, 5000);
        keyClick(Qt.Key_Escape);
        tryClosed(window, shown);
        // The animation of a transition is made when it first runs.
        compare(drawer.exit.animations[0].duration, 0);
        open();
        tryCompare(drawer, "position", 1, 5000);
    }

    function test_below_without_room_for_both_heights_hides_the_reading_pane(): void {
        const window = openWindow(70);
        const object = window.windowObject;
        const panes = part(window, "panes");
        const reading = part(window, "readingPane");
        const list = part(window, "messagePane");
        object.placeReadingPane(ZgandaWindow.Below);
        tryCompare(object, "readingPane", ZgandaWindow.Below, 5000);
        tryCompare(reading, "visible", true, 5000);
        window.height = 256;
        draw(window);
        verify(panes.height < 16 * unit, "the two smallest heights do not fit");
        tryCompare(reading, "visible", false, 5000);
        tryCompare(list, "height", panes.height, 5000);
        verify(!part(window, "listDivider").visible, "there is nothing to divide");
        compare(object.readingPane, ZgandaWindow.Below);
        window.height = 40 * unit;
        draw(window);
        tryCompare(reading, "visible", true, 5000);
        // Beside the list the height is no matter.
        object.placeReadingPane(ZgandaWindow.Beside);
        tryCompare(object, "readingPane", ZgandaWindow.Beside, 5000);
        window.height = 256;
        draw(window);
        tryCompare(reading, "visible", true, 5000);
    }

    function test_twice_the_text_size_at_320_px_loses_nothing(): void {
        const window = openWindow(70);
        const object = window.windowObject;
        const before = unit;
        object.setDetails(ZgandaWindow.Open);
        tryCompare(object, "details", ZgandaWindow.Open, 5000);
        tabTo(window, "mailboxView");
        for (let step = 0; step < 5; ++step)
            current.root.zoomIn();
        tryCompare(current.root, "textSize", 200, 5000);
        tryVerify(() => unit > before * 1.8, 5000);
        window.width = 320;
        window.height = 256;
        draw(window);
        const panes = part(window, "panes");
        tryCompare(panes, "width", 320, 5000);
        const shown = () => ["mailboxPane", "messagePane", "readingPane", "detailsPanel"].map(name => part(window, name)).filter(item => item.visible);
        // The list is the whole window.
        tryVerify(() => shown().length === 1, 5000);
        const list = part(window, "messagePane");
        tryCompare(list, "width", 320, 5000);
        tryCompare(list, "height", panes.height, 5000);
        compare(list.mapToItem(panes, 0, 0), Qt.point(0, 0));
        tryVerify(() => window.activeFocusItem !== null && window.activeFocusItem.visible, 5000, "the focus is on what is shown");
        openTreeDrawer(window);
        const pane = part(window, "mailboxPane");
        tryVerify(() => pane.width > 0 && pane.width < 320, 5000, "the drawer leaves room to close it");
        keyClick(Qt.Key_Escape);
        tryClosed(window, "treeOnScreen");
        openDetailsDrawer(window);
        const panel = part(window, "detailsDrawerPanel");
        tryVerify(() => panel.width > 0 && panel.width < 320, 5000);
        keyClick(Qt.Key_Escape);
        tryClosed(window, "detailsOnScreen");
        // A smaller text gives the window more than 26 units, with the tree's drawer open.
        window.width = 36 * before;
        draw(window);
        openTreeDrawer(window);
        current.root.resetZoom();
        tryCompare(testCase, "unit", before, 5000);
        tryCompare(window, "widthUnits", 36, 5000);
        tryCompare(part(window, "mailboxPane"), "visible", true, 5000);
        tryVerify(() => !inDrawer(window, "mailboxPane"), 5000, "the tree is a column again");
        tryCompare(part(window, "messageView"), "activeFocus", true, 5000);
    }

    function test_the_window_is_never_smaller_than_320_by_256(): void {
        const window = openWindow(70);
        compare(window.minimumWidth, 320);
        compare(window.minimumHeight, 256);
    }

    function test_a_window_closes_with_a_drawer_open_data(): var {
        return [
            {
                "tag": "the tree",
                "tree": true
            },
            {
                "tag": "the details",
                "tree": false
            }
        ];
    }

    function test_a_window_closes_with_a_drawer_open(data: var): void {
        const window = openWindow(20);
        if (data.tree)
            openTreeDrawer(window);
        else
            openDetailsDrawer(window);
        window.close();
        tryCompare(current.windows, "count", 0, 5000);
    }

    function test_a_right_to_left_window_opens_the_drawers_from_the_other_side(): void {
        const window = openWindow(20);
        openTreeDrawer(window);
        const pane = part(window, "mailboxPane");
        tryVerify(() => Math.abs(pane.mapToItem(window.contentItem, pane.width, 0).x - window.width) <= unit, 5000, "the tree is at the right");
        keyClick(Qt.Key_Escape);
        tryClosed(window, "treeOnScreen");
        openDetailsDrawer(window);
        const panel = part(window, "detailsDrawerPanel");
        tryVerify(() => Math.abs(panel.mapToItem(window.contentItem, 0, 0).x) <= unit, 5000, "the details are at the left");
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

    Component {
        id: messageRowComponent

        MessageDelegate {
            width: 400
            index: 0
            sender: "Maria Okafor"
            subject: "Harbour survey"
            received: new Date(2027, 0, 3, 10, 42)
            unread: true
            flagged: true
            attachments: false
            loaded: true
            damaged: false
        }
    }

    Component {
        id: mailboxRowComponent

        MailboxDelegate {
            width: 200
            index: 0
            name: "A mailbox"
            role: ""
            depth: 0
            expanded: false
            hasChildren: false
            selected: false
            damaged: false
        }
    }

    // The state of the pane `name`.
    function stateOf(window: ClientWindow, name: string): PaneState {
        const state = findChild(part(window, name), "paneState") as PaneState;
        verify(state !== null, name + " has its state");
        return state;
    }

    // The message of a failure, which is there only while the pane has failed.
    function faultOf(state: PaneState): Kirigami.PlaceholderMessage {
        tryVerify(() => findChild(state, "paneFault") !== null, 5000, "the state says why");
        return findChild(state, "paneFault") as Kirigami.PlaceholderMessage;
    }

    function placeholderOf(state: PaneState): Kirigami.PlaceholderMessage {
        const message = findChild(state, "paneMessage") as Kirigami.PlaceholderMessage;
        verify(message !== null, "the state has its message");
        return message;
    }

    // Tabs until the focus is on an item whose text is `text`.
    function tabToText(window: ClientWindow, text: string): void {
        for (let steps = 0; steps < 16 && window.activeFocusItem?.["text"] !== text; ++steps)
            keyClick(Qt.Key_Tab);
        compare(window.activeFocusItem?.["text"], text, "Tab reached it");
    }

    function test_a_failed_list_shows_heading_hint_code_and_reconnect_data(): var {
        const rows = [];
        const add = (tag, failure, heading, shown, reconnect) => {
            for (const pane of ["messagePane", "mailboxPane"])
                rows.push({
                    "tag": tag + " of the " + pane,
                    "pane": pane,
                    "failure": failure,
                    "heading": heading,
                    "shown": shown,
                    "reconnect": reconnect
                });
        };
        add("unreadable", ZgandaWindow.Store, "This list could not be read.", "[ListUnreadable]", true);
        add("too many views", ZgandaWindow.TooManyViews, "Too many lists are open.", "Close a window, then reconnect. [TooManyViews]", true);
        add("too many held", ZgandaWindow.TooManyHeld, "Too many lists are open.", "Close a window, then reconnect. [TooManyHeld]", true);
        add("too many rows", ZgandaWindow.TooManyRows, "This list is too long to show.", "Open another mailbox. [TooManyRows]", false);
        add("closing", ZgandaWindow.Closing, "zganda is closing.", "[Closing]", false);
        return rows;
    }

    function test_a_failed_list_shows_heading_hint_code_and_reconnect(data: var): void {
        const window = openWindow(76);
        const state = stateOf(window, data.pane);
        verify(!state.visible, "a list that shows its rows has no state");
        testCase.session.failView(window.windowObject, data.pane === "mailboxPane", data.failure);
        tryCompare(state, "visible", true, 5000);
        const message = faultOf(state);
        compare(message.visible, true);
        compare(message.text, data.heading);
        compare(message.explanation, data.shown);
        compare(message.icon.name, "dialog-error");
        compare(message.helpfulAction.text, "Reconnect");
        compare(message.helpfulAction.enabled, data.reconnect);
        // The other list goes on.
        verify(!stateOf(window, data.pane === "mailboxPane" ? "messagePane" : "mailboxPane").visible);
    }

    function test_reconnect_brings_the_rows_back(): void {
        const window = openWindow(76);
        const view = findChild(window, "messageView") as ListView;
        const tree = findChild(window, "mailboxView") as ListView;
        testCase.session.failView(window.windowObject, false, ZgandaWindow.Store);
        testCase.session.failView(window.windowObject, true, ZgandaWindow.Store);
        const state = stateOf(window, "messagePane");
        tryCompare(state, "visible", true, 5000);
        tryCompare(view, "visible", false, 5000);
        tryCompare(stateOf(window, "mailboxPane"), "visible", true, 5000);
        faultOf(state).helpfulAction.trigger();
        tryCompare(state, "visible", false, 5000);
        tryCompare(stateOf(window, "mailboxPane"), "visible", false, 5000);
        tryCompare(view, "count", 20, 10000);
        tryCompare(view, "visible", true, 5000);
        tryCompare(tree, "count", 3, 10000);
    }

    function test_an_empty_mailbox_says_so(): void {
        const window = openWindow(76, 3, 0);
        const state = stateOf(window, "messagePane");
        tryCompare(state, "visible", true, 5000);
        const message = placeholderOf(state);
        compare(message.visible, true);
        compare(message.text, "No messages");
        compare(message.explanation, "");
        compare(message.icon.name, "mail-folder-inbox");
        compare(message.helpfulAction, null);
        compare((findChild(state, "paneLoading") as Item).visible, false);
    }

    // A list is read in far less than a second, and a pane says nothing of it: no flash of a
    // placeholder, and nothing for a screen reader to say.
    function test_a_switch_of_mailbox_never_shows_the_loading_state(): void {
        const window = openWindow(76);
        const view = findChild(window, "messageView") as ListView;
        const state = stateOf(window, "messagePane");
        compare(state.loadingDelay, 1000);
        const shown = spyOn(state, "visibleChanged");
        const loading = spyOn(findChild(state, "paneLoading") as Item, "visibleChanged");
        const message = spyOn(placeholderOf(state), "visibleChanged");
        const answered = spyOn(window.windowObject.messages, "loadingChanged");
        for (const row of [1, 0]) {
            answered.clear();
            window.windowObject.selectMailbox(row);
            // Loading, and then answered.
            tryCompare(answered, "count", 2, 10000);
            tryVerify(() => view.count > 0, 10000);
        }
        compare([shown.count, loading.count, message.count], [0, 0, 0]);
    }

    // A window of a program whose views answer nothing until they are released.
    function openHeldWindow(mailboxes: int): ClientWindow {
        testCase.session = createTemporaryObject(sessionComponent, testCase) as TestSession;
        testCase.session.start(mailboxes, 40);
        testCase.session.holdViews();
        current = createTemporaryObject(programComponent, testCase) as Main;
        tryCompare(current.windows, "count", 1, 10000);
        const window = firstOf(current);
        tryVerify(() => findChild(window, "mailboxView") !== null, 10000, "the panes are there");
        return window;
    }

    function test_an_account_with_no_mailbox_says_so(): void {
        const window = openWindow(76, 0, 0);
        const state = stateOf(window, "mailboxPane");
        tryCompare(state, "visible", true, 5000);
        const message = placeholderOf(state);
        compare(message.visible, true);
        compare(message.text, "No mailboxes");
        compare(message.explanation, "");
        compare(message.icon.name, "mail-folder-inbox");
        compare(message.helpfulAction, null);
        compare((findChild(state, "paneLoading") as Item).visible, false);
    }

    function test_a_loading_tree_shows_its_placeholder_only_when_it_lasts(): void {
        const window = openHeldWindow(3);
        const view = findChild(window, "mailboxView") as ListView;
        const state = stateOf(window, "mailboxPane");
        const loading = findChild(state, "paneLoading") as Kirigami.LoadingPlaceholder;
        compare(state.loadingDelay, 1000);
        compare(view.count, 0);
        verify(!state.visible, "neither loading nor empty is said yet");
        state.loadingDelay = 1;
        tryCompare(state, "visible", true, 5000);
        compare(loading.visible, true);
        compare(loading.text, "Loading mailboxes");
        compare(loading.progressBar.Accessible.name, "Loading mailboxes");
        compare(placeholderOf(state).visible, false, "no word of an empty tree");
        // A tree that fails while it loads says that alone.
        testCase.session.failView(window.windowObject, true, ZgandaWindow.Store);
        compare(faultOf(state).text, "This list could not be read.");
        compare(placeholderOf(state).visible, false);
        compare(loading.visible, false);
        testCase.session.releaseViews();
        // A window is not torn down while a view's first answer is on its way.
        tryCompare(window.windowObject.messages, "loading", false, 10000);
    }

    function test_a_tree_that_starts_says_nothing_in_passing(): void {
        const window = openHeldWindow(3);
        const view = findChild(window, "mailboxView") as ListView;
        const state = stateOf(window, "mailboxPane");
        verify(!state.visible);
        const shown = spyOn(state, "visibleChanged");
        testCase.session.releaseViews();
        tryCompare(view, "count", 3, 10000);
        compare(shown.count, 0);
        verify(!state.visible);
    }

    // A window whose pane `name` waits for a view that does not answer.
    function openUnanswered(name: string): ClientWindow {
        if (name === "mailboxPane")
            return openHeldWindow(3);
        const window = openWindow(76);
        testCase.session.holdViews();
        window.windowObject.selectMailbox(1);
        tryCompare(window.windowObject.messages, "loading", true, 5000);
        return window;
    }

    function test_the_wait_starts_again_after_a_failure_data(): var {
        return [
            {
                "tag": "the list",
                "pane": "messagePane"
            },
            {
                "tag": "the tree",
                "pane": "mailboxPane"
            }
        ];
    }

    // The wait that ran behind a failure is not the new attachment's.
    function test_the_wait_starts_again_after_a_failure(data: var): void {
        const window = openUnanswered(data.pane);
        const state = stateOf(window, data.pane);
        const loading = findChild(state, "paneLoading") as Item;
        state.loadingDelay = 1;
        tryCompare(loading, "visible", true, 5000);
        testCase.session.failView(window.windowObject, data.pane === "mailboxPane", ZgandaWindow.Store);
        tryCompare(state, "failed", true, 5000);
        // Long past the delay.
        wait(20);
        state.loadingDelay = 60000;
        window.windowObject.reconnect();
        tryCompare(state, "failed", false, 5000);
        verify(!loading.visible, "the new view has its own wait");
        state.loadingDelay = 1;
        tryCompare(loading, "visible", true, 5000);
        testCase.session.releaseViews();
        // A window is not torn down while its indicator runs, which Qt warns of.
        tryCompare(loading, "visible", false, 10000);
    }

    function test_the_wait_starts_again_when_another_mailbox_is_chosen(): void {
        const window = openUnanswered("messagePane");
        const state = stateOf(window, "messagePane");
        const loading = findChild(state, "paneLoading") as Item;
        // Part of the way through the first wait, and past its end counted from the start.
        state.loadingDelay = 2000;
        wait(1500);
        window.windowObject.selectMailbox(2);
        wait(1000);
        verify(!loading.visible, "the second mailbox has its own wait");
        tryCompare(loading, "visible", true, 5000);
        // And after a wait that has ended.
        state.loadingDelay = 60000;
        window.windowObject.selectMailbox(0);
        tryCompare(loading, "visible", false, 5000);
        state.loadingDelay = 1;
        tryCompare(loading, "visible", true, 5000);
        testCase.session.releaseViews();
        // A window is not torn down while its indicator runs, which Qt warns of.
        tryCompare(loading, "visible", false, 10000);
    }

    function test_a_loading_list_shows_its_placeholder_only_when_it_holds_nothing(): void {
        const window = openWindow(76);
        const view = findChild(window, "messageView") as ListView;
        const state = stateOf(window, "messagePane");
        const loading = findChild(state, "paneLoading") as Kirigami.LoadingPlaceholder;
        verify(!state.visible, "rows are shown, and no placeholder over them");
        testCase.session.holdViews();
        window.windowObject.selectMailbox(1);
        // Until it has taken a while the pane is blank, with no word of an empty list.
        tryCompare(window.windowObject.messages, "loading", true, 5000);
        tryCompare(view, "count", 0, 5000);
        verify(!state.visible, "nothing is said yet");
        state.loadingDelay = 1;
        tryCompare(state, "visible", true, 5000);
        compare(loading.visible, true);
        compare(loading.text, "Loading messages");
        compare(loading.progressBar.Accessible.name, "Loading messages");
        compare(placeholderOf(state).visible, false, "no word of an empty list");
        testCase.session.releaseViews();
        tryVerify(() => view.count > 0, 10000);
        tryCompare(state, "visible", false, 5000);
    }

    function test_focus_goes_to_the_pane_that_failed_or_was_reset(): void {
        const window = openWindow(76);
        const view = findChild(window, "messageView") as ListView;
        const tree = findChild(window, "mailboxView") as ListView;
        const state = stateOf(window, "messagePane");
        verify(view.activeFocus);
        testCase.session.failView(window.windowObject, false, ZgandaWindow.Store);
        tryCompare(state, "activeFocus", true, 5000);
        const frame = findChild(state, "focusFrame") as Item;
        verify(frame.visible, "the focus is drawn");
        // Reconnect is the next stop.
        keyClick(Qt.Key_Tab);
        compare(window.activeFocusItem["text"], "Reconnect");
        verify(!frame.visible, "the button draws its own focus");
        keyClick(Qt.Key_Space);
        tryCompare(state, "visible", false, 5000);
        tryCompare(view, "activeFocus", true, 5000);
        // A pane that fails while the focus is elsewhere does not take it.
        tree.forceActiveFocus();
        testCase.session.failView(window.windowObject, false, ZgandaWindow.Store);
        tryCompare(state, "visible", true, 5000);
        verify(tree.activeFocus, "the focus stays");
        // The tree that fails holds it.
        testCase.session.failView(window.windowObject, true, ZgandaWindow.Store);
        tryCompare(stateOf(window, "mailboxPane"), "activeFocus", true, 5000);
    }

    function test_a_refused_log_folder_shows_a_banner_with_its_code_and_the_path(): void {
        const window = openWindow(76, 3, 40, true);
        const row = part(window, "noticeRow");
        testCase.session.refuseFolders(true);
        ignoreWarning(/code=OpenRefused/);
        compare(findChild(row, "notice"), null);
        window.windowObject.openLogFolder();
        tryVerify(() => findChild(row, "notice") !== null, 5000, "the banner shows");
        const banner = findChild(row, "notice") as Kirigami.InlineMessage;
        compare(banner.visible, true);
        compare(banner.text, "The log folder could not be opened. [OpenRefused]");
        compare(banner.type, Kirigami.MessageType.Error);
        compare(banner.icon.name, "dialog-error");
        const path = findChild(row, "noticePath") as Controls.Label;
        verify(current.root.logFolder !== "", "there is a folder");
        compare(path.text, Bidi.isolate(current.root.logFolder));
        compare(path.textFormat, Text.PlainText);
        compare(path.visible, true);
        // The row is above the panes, which give it its height.
        const panes = part(window, "panes");
        verify(row.mapToItem(window.contentItem, 0, row.height).y <= panes.mapToItem(window.contentItem, 0, 0).y + 1);
    }

    function test_closing_the_banner_returns_focus_to_the_region_that_had_it_data(): var {
        return [
            {
                "tag": "the tree, by key",
                "region": "mailboxView",
                "back": "mailboxView",
                "pointer": false,
                "gone": false
            },
            {
                "tag": "the list, by pointer",
                "region": "messageView",
                "back": "messageView",
                "pointer": true,
                "gone": false
            },
            {
                "tag": "a tree that has gone",
                "region": "mailboxView",
                "back": "messageView",
                "pointer": false,
                "gone": true
            }
        ];
    }

    function test_closing_the_banner_returns_focus_to_the_region_that_had_it(data: var): void {
        const window = openWindow(76);
        testCase.session.refuseFolders(true);
        ignoreWarning(/code=OpenRefused/);
        const row = part(window, "noticeRow");
        window.windowObject.openLogFolder();
        tryVerify(() => findChild(row, "notice") !== null, 5000, "the banner shows");
        draw(window);
        const region = part(window, data.region);
        region.forceActiveFocus();
        const close = findChild(row, "notice");
        if (data.pointer) {
            const banner = close as Item;
            // The close button is at the trailing end.
            tryVerify(() => banner.height > 0, 5000);
            mouseClick(banner, banner.width - unit, banner.height / 2);
        } else {
            // The banner is before the panes in the order of Tab.
            keyClick(Qt.Key_Backtab);
            compare(window.activeFocusItem["text"], "Close", "the close button has a name");
            if (data.gone) {
                window.windowObject.showTree(false);
                tryCompare(part(window, "mailboxPane"), "visible", false, 5000);
            }
            keyClick(Qt.Key_Space);
        }
        tryVerify(() => window.windowObject.notices.length === 0, 5000, "the core was told");
        tryCompare(part(window, data.back), "activeFocus", true, 5000);
    }

    function test_the_flag_the_unread_dot_and_the_mailbox_icons_data(): var {
        return [
            {
                "tag": "the inbox",
                "role": "inbox",
                "icon": "mail-folder-inbox"
            },
            {
                "tag": "sent",
                "role": "sent",
                "icon": "mail-folder-sent"
            },
            {
                "tag": "trash",
                "role": "trash",
                "icon": "user-trash"
            },
            {
                "tag": "drafts",
                "role": "drafts",
                "icon": "folder-mail"
            },
            {
                "tag": "a role of the server's own",
                "role": "x-other",
                "icon": "folder-mail"
            },
            {
                "tag": "no role",
                "role": "",
                "icon": "folder"
            }
        ];
    }

    function test_the_flag_the_unread_dot_and_the_mailbox_icons(data: var): void {
        const mailbox = createTemporaryObject(mailboxRowComponent, testCase, {
            "role": data.role
        }) as MailboxDelegate;
        const icon = findChild(mailbox, "roleIcon") as Kirigami.Icon;
        compare(icon.source, data.icon);
        compare([icon.width, icon.height], [Kirigami.Units.iconSizes.small, Kirigami.Units.iconSizes.small]);

        // Shown in a window, as an item in none has no visible children.
        const window = openWindow(76);
        const message = createTemporaryObject(messageRowComponent, window.contentItem) as MessageDelegate;
        const flag = findChild(message, "flagMark") as Kirigami.Icon;
        compare(flag.source, "flag-red");
        compare([flag.width, flag.height], [Kirigami.Units.iconSizes.small, Kirigami.Units.iconSizes.small]);
        const mark = findChild(message, "unreadMark") as Item;
        compare(mark.visible, true);
        compare([mark.width, mark.height], [Kirigami.Units.iconSizes.small, Kirigami.Units.iconSizes.small]);
        const dot = findChild(mark, "unreadDot") as Rectangle;
        verify(dot.width > 0 && dot.width <= mark.width, "a dot within the mark");
        compare(dot.height, dot.width);
        compare(dot.radius, dot.width / 2, "round");
        compare(dot.color.a, 1, "filled");
    }

    // The item that stands for each region: it has the region's name and holds the focus.
    readonly property var regionItems: ({
            "Status": "noticeRow",
            "Mailboxes": "mailboxView",
            "Messages": "messageView",
            "Message": "readingPane",
            "Details": "detailsPanel"
        })

    // Waits until the focus is in the region `name`.
    function tryRegion(window: ClientWindow, name: string): void {
        const item = part(window, regionItems[name]);
        tryVerify(() => item.activeFocus, 5000, "the focus is in " + name);
        compare(item.Accessible.name, name);
    }

    function showNotice(window: ClientWindow): void {
        testCase.session.refuseFolders(true);
        ignoreWarning(/code=OpenRefused/);
        window.windowObject.openLogFolder();
        tryCompare(part(window, "noticeRow"), "visible", true, 5000);
    }

    // Moves through `names` from the list, by `step`, and comes back to it.
    function visitRegions(window: ClientWindow, names: list<string>): void {
        part(window, "messageView").forceActiveFocus();
        const start = names.indexOf("Messages");
        for (let i = 1; i <= names.length; ++i) {
            window.nextRegion();
            tryRegion(window, names[(start + i) % names.length]);
        }
        for (let i = names.length - 1; i >= 0; --i) {
            window.previousRegion();
            tryRegion(window, names[(start + i) % names.length]);
        }
    }

    function test_the_regions_in_reading_order_and_back(): void {
        const window = openWindow(80);
        visitRegions(window, ["Mailboxes", "Messages", "Message", "Details"]);
        showNotice(window);
        visitRegions(window, ["Status", "Mailboxes", "Messages", "Message", "Details"]);
        // Each that is not a list draws the focus itself, and Tab goes on from it.
        for (const name of ["readingPane", "detailsPanel", "noticeRow"]) {
            const region = part(window, name);
            region.forceActiveFocus();
            verify((findChild(region, "focusFrame") as Item).visible, name + " draws the focus");
        }
        keyClick(Qt.Key_Tab);
        tryCompare(window.activeFocusItem, "text", "Close");
        // The banner closes from there, and the region before it has the focus again.
        keyClick(Qt.Key_Space);
        tryCompare(part(window, "detailsPanel"), "activeFocus", true, 5000);
    }

    function test_a_hidden_pane_is_not_a_region_data(): var {
        return [
            {
                "tag": "no details",
                "units": 70,
                "tree": true,
                "place": ZgandaWindow.Beside,
                "names": ["Mailboxes", "Messages", "Message"]
            },
            {
                "tag": "the reading pane below",
                "units": 70,
                "tree": true,
                "place": ZgandaWindow.Below,
                "names": ["Mailboxes", "Messages", "Message"]
            },
            {
                "tag": "no reading pane",
                "units": 70,
                "tree": true,
                "place": ZgandaWindow.Hidden,
                "names": ["Mailboxes", "Messages"]
            },
            {
                "tag": "no tree",
                "units": 70,
                "tree": false,
                "place": ZgandaWindow.Beside,
                "names": ["Messages", "Message"]
            },
            {
                "tag": "narrow",
                "units": 20,
                "tree": true,
                "place": ZgandaWindow.Beside,
                "names": ["Mailboxes", "Messages"]
            },
            {
                "tag": "narrow, with the tree hidden where it is a column",
                "units": 20,
                "tree": false,
                "place": ZgandaWindow.Beside,
                "names": ["Mailboxes", "Messages"]
            }
        ];
    }

    function test_a_hidden_pane_is_not_a_region(data: var): void {
        const window = openWindow(data.units);
        window.windowObject.placeReadingPane(data.place);
        window.windowObject.showTree(data.tree);
        tryCompare(window.windowObject, "readingPane", data.place, 5000);
        tryCompare(window.windowObject, "treeShown", data.tree, 5000);
        draw(window);
        visitRegions(window, data.names);
    }

    // The drawer of the tree opens for the region and closes behind it, and the focus stays where it
    // went once the drawer has gone.
    function test_moving_on_from_the_tree_closes_its_drawer(): void {
        const window = openWindow(20);
        const panes = panesOf(window);
        showNotice(window);
        const posted = [spyOn(window.windowObject, "treeShownChanged"), spyOn(window.windowObject, "detailsChanged")];
        for (const move of [
            {
                "step": () => window.nextRegion(),
                "to": "Messages"
            },
            {
                "step": () => window.previousRegion(),
                "to": "Status"
            }
        ]) {
            openTreeDrawer(window);
            tryCompare(panes.treeDrawer, "opened", true, 5000);
            window.whereAmI();
            verify(window.lastAnnouncement.startsWith("Mailboxes, "), window.lastAnnouncement);
            move.step();
            tryRegion(window, move.to);
            tryCompare(panes.treeDrawer, "visible", false, 5000);
            wait(50);
            tryRegion(window, move.to);
        }
        // From the region before it, the drawer opens.
        window.nextRegion();
        tryRegion(window, "Mailboxes");
        tryCompare(panes.treeDrawer, "opened", true, 5000);
        verify(inDrawer(window, "mailboxPane"));
        compare(posted.map(spy => spy.count), [0, 0]);
    }

    function test_moving_on_from_the_details_closes_their_drawer_data(): var {
        return [
            {
                "tag": "forward, beside the tree",
                "units": 60,
                "step": 1,
                "to": "Mailboxes"
            },
            {
                "tag": "back, beside the tree",
                "units": 60,
                "step": -1,
                "to": "Message"
            },
            {
                "tag": "forward, to the drawer of the tree",
                "units": 20,
                "step": 1,
                "to": "Mailboxes"
            },
            {
                "tag": "back, in a narrow window",
                "units": 20,
                "step": -1,
                "to": "Messages"
            }
        ];
    }

    function test_moving_on_from_the_details_closes_their_drawer(data: var): void {
        const window = openWindow(data.units);
        const panes = panesOf(window);
        const posted = [spyOn(window.windowObject, "treeShownChanged"), spyOn(window.windowObject, "detailsChanged")];
        openDetailsDrawer(window);
        tryCompare(panes.detailsDrawer, "opened", true, 5000);
        window.whereAmI();
        verify(window.lastAnnouncement.startsWith("Details, "), window.lastAnnouncement);
        if (data.step > 0)
            window.nextRegion();
        else
            window.previousRegion();
        tryRegion(window, data.to);
        tryCompare(panes.detailsDrawer, "visible", false, 5000);
        wait(50);
        tryRegion(window, data.to);
        compare(posted.map(spy => spy.count), [0, 0]);
    }

    // The pane that failed is the same region, and its message says what went wrong.
    function test_a_failed_pane_keeps_the_name_of_its_region(): void {
        const window = openWindow(76);
        for (const tree of [false, true]) {
            const name = tree ? "Mailboxes" : "Messages";
            const pane = tree ? "mailboxPane" : "messagePane";
            part(window, tree ? "mailboxView" : "messageView").forceActiveFocus();
            testCase.session.failView(window.windowObject, tree, ZgandaWindow.Store);
            const state = stateOf(window, pane);
            tryCompare(state, "activeFocus", true, 5000);
            compare(window.activeFocusItem.Accessible.name, name);
            compare(faultOf(state).text, "This list could not be read.");
        }
        window.nextRegion();
        compare(window.activeFocusItem.Accessible.name, "Messages");
        window.previousRegion();
        compare(window.activeFocusItem.Accessible.name, "Mailboxes");
    }

    // A screen reader follows the active window alone. A failure of another waits, and is not said
    // when it has been mended before.
    function test_a_failure_of_a_window_behind_waits_until_it_is_active(): void {
        const window = openWindow(76);
        testCase.session.requestWindow();
        const other = windowAt(current, 1);
        const activate = shown => {
            shown.requestActivate();
            tryCompare(shown, "active", true, 10000);
        };
        activate(other);
        tryCompare(window, "active", false, 5000);
        const said = recordOf(window);
        const state = stateOf(window, "mailboxPane");
        testCase.session.failView(window.windowObject, true, ZgandaWindow.Store);
        tryCompare(state, "visible", true, 5000);
        compare(said, []);
        window.windowObject.reconnect();
        tryCompare(state, "visible", false, 5000);
        activate(window);
        wait(50);
        compare(said, [], "a mended failure is not said");
        activate(other);
        testCase.session.failView(window.windowObject, true, ZgandaWindow.Store);
        tryCompare(state, "visible", true, 5000);
        compare(said, []);
        activate(window);
        tryCompare(said, "length", 1, 5000);
        compare(said, ["This list could not be read."]);
        // It is said once.
        activate(other);
        activate(window);
        wait(50);
        compare(said.length, 1);
    }

    function test_focus_is_drawn_on_the_focused_list(): void {
        const window = openWindow(70);
        for (const names of [["mailboxPane", "mailboxView", "messagePane"], ["messagePane", "messageView", "mailboxPane"]]) {
            const view = part(window, names[1]) as ListView;
            view.forceActiveFocus();
            const frame = findChild(part(window, names[0]), "listFocus") as Rectangle;
            verify(frame.visible && frame.border.width > 0, "the focus is drawn");
            verify(!(findChild(part(window, names[2]), "listFocus") as Item).visible, "on this list alone");
        }
        // With no current row there is nothing else to draw it on.
        compare((part(window, "messageView") as ListView).currentIndex, -1);
    }

    function test_hiding_the_pane_that_has_focus_sends_it_to_the_list_data(): var {
        return [
            {
                "tag": "the tree",
                "item": "mailboxView",
                "hide": window => window.windowObject.showTree(false)
            },
            {
                "tag": "the reading pane",
                "item": "readingPane",
                "hide": window => window.windowObject.placeReadingPane(ZgandaWindow.Hidden)
            },
            {
                "tag": "the details",
                "item": "detailsPanel",
                "hide": window => window.windowObject.setDetails(ZgandaWindow.Closed)
            },
            {
                "tag": "the details in a window made narrow",
                "item": "detailsPanel",
                "hide": window => narrow(window, 60)
            }
        ];
    }

    function test_hiding_the_pane_that_has_focus_sends_it_to_the_list(data: var): void {
        const window = openWindow(80);
        const item = part(window, data.item);
        item.forceActiveFocus();
        verify(item.activeFocus);
        data.hide(window);
        tryCompare(item, "visible", false, 5000);
        tryCompare(part(window, "messageView"), "activeFocus", true, 5000);
    }

    function test_the_title_is_the_open_mailbox_isolated_data(): var {
        return [
            {
                "tag": "plain",
                "name": "Invoices",
                "shown": "Invoices"
            },
            {
                "tag": "Persian",
                "name": "صندوق ورودی",
                "shown": "صندوق ورودی"
            },
            {
                "tag": "markup",
                "name": "<b>Bold</b> &amp; <img src=\"http://example.com/x.png\">",
                "shown": "<b>Bold</b> &amp; <img src=\"http://example.com/x.png\">"
            },
            {
                "tag": "a right-to-left override",
                "name": "invoice\u202Efdp.exe",
                "shown": "invoicefdp.exe"
            },
            {
                "tag": "line breaks",
                "name": "a\nb\rc\u2028d\u2029e",
                "shown": "a b c d e"
            },
            {
                "tag": "two hundred characters",
                "name": "x".repeat(200),
                "shown": "x".repeat(200)
            }
        ];
    }

    function test_the_title_is_the_open_mailbox_isolated(data: var): void {
        const window = openWindow(70);
        testCase.session.renameMailbox(1, data.name);
        tryCompare(window, "title", "\u2068" + data.shown + "\u2069", 5000);
    }

    function test_the_title_with_no_mailbox_is_the_programs_name(): void {
        const window = openWindow(70, 0, 0);
        compare(window.title, "zganda");
    }

    // What the window announces from now on, in order.
    function recordOf(window: ClientWindow): var {
        const said = [];
        window.lastAnnouncementChanged.connect(() => said.push(window.lastAnnouncement));
        return said;
    }

    function test_opening_a_mailbox_announces_its_name_and_count(): void {
        testCase.session = createTemporaryObject(sessionComponent, testCase) as TestSession;
        testCase.session.start(3, 40);
        current = createTemporaryObject(programComponent, testCase) as Main;
        const window = firstOf(current);
        tryCompare(window, "lastAnnouncement", "\u2068أرشيف\u2069, 20 messages", 5000);
        const spy = spyOn(window, "lastAnnouncementChanged");
        window.windowObject.selectMailbox(1);
        tryCompare(window, "lastAnnouncement", "\u2068ארכיון\u2069, 10 messages", 5000);
        // Neither a new name nor a new message opens a mailbox.
        testCase.session.renameMailbox(2, "Invoices");
        tryCompare(window, "title", "\u2068Invoices\u2069", 5000);
        const view = findChild(window, "messageView") as ListView;
        testCase.session.addMessages(4);
        tryVerify(() => view.count > 10, 5000);
        compare(spy.count, 1, "it was said once");
        testCase.session.removeMessages(43);
        tryCompare(view, "count", 0, 5000);
        window.windowObject.selectMailbox(0);
        tryCompare(window, "lastAnnouncement", "\u2068أرشيف\u2069, 1 message", 5000);
        // One opened after the open one has gone.
        window.windowObject.selectMailbox(1);
        tryCompare(window, "lastAnnouncement", "\u2068Invoices\u2069, 0 messages", 5000);
        testCase.session.removeMailbox(1);
        tryCompare(window, "title", "zganda", 5000);
        const said = recordOf(window);
        window.windowObject.selectMailbox(0);
        tryCompare(window, "lastAnnouncement", "\u2068أرشيف\u2069, 1 message", 5000);
        wait(50);
        compare(said, ["\u2068أرشيف\u2069, 1 message"], "and nothing else");
    }

    // The first mailbox of a window that had none: no list was there before it.
    function test_the_first_mailbox_chosen_announces_its_count_alone(): void {
        const window = openWindow(70, 0, 0);
        testCase.session.addMailbox();
        testCase.session.addMessages(4);
        tryCompare(findChild(window, "mailboxView"), "count", 1, 5000);
        const said = recordOf(window);
        window.windowObject.selectMailbox(0);
        tryCompare(window, "lastAnnouncement", "\u2068أرشيف\u2069, 4 messages", 5000);
        wait(50);
        compare(said, ["\u2068أرشيف\u2069, 4 messages"]);
    }

    function test_where_am_i_says_region_mailbox_and_row(): void {
        const window = openWindow(80);
        const view = findChild(window, "messageView") as ListView;
        const mailbox = "\u2068أرشيف\u2069";
        window.whereAmI();
        compare(window.lastAnnouncement, "Messages, " + mailbox + ", 20 messages", "no row is current");
        keyClick(Qt.Key_Down);
        keyClick(Qt.Key_Down);
        compare(view.currentIndex, 1);
        window.whereAmI();
        compare(window.lastAnnouncement, "Messages, " + mailbox + ", message 2 of 20");
        for (const names of [["mailboxView", "Mailboxes"], ["readingPane", "Message"], ["detailsPanel", "Details"]]) {
            part(window, names[0]).forceActiveFocus();
            window.whereAmI();
            compare(window.lastAnnouncement, names[1] + ", " + mailbox + ", message 2 of 20");
        }
        showNotice(window);
        part(window, "noticeRow").forceActiveFocus();
        window.whereAmI();
        compare(window.lastAnnouncement, "Status, " + mailbox + ", message 2 of 20");
        // A list that failed has no rows to count.
        testCase.session.failView(window.windowObject, false, ZgandaWindow.Store);
        tryCompare(stateOf(window, "messagePane"), "visible", true, 5000);
        window.whereAmI();
        compare(window.lastAnnouncement, "Status, " + mailbox);
    }

    function test_where_am_i_with_no_mailbox_says_the_region(): void {
        const window = openWindow(70, 0, 0);
        window.whereAmI();
        compare(window.lastAnnouncement, "Messages");
    }

    function test_a_failure_and_a_notice_are_announced_assertively(): void {
        const window = openWindow(76);
        const assertive = () => findChild(window, "announcer")["lastAssertive"];
        window.whereAmI();
        compare(assertive(), false);
        testCase.session.failView(window.windowObject, false, ZgandaWindow.Store);
        tryCompare(window, "lastAnnouncement", "This list could not be read.", 5000);
        compare(assertive(), true);
        window.whereAmI();
        compare(assertive(), false);
        testCase.session.failView(window.windowObject, true, ZgandaWindow.TooManyRows);
        tryCompare(window, "lastAnnouncement", "This list is too long to show.", 5000);
        compare(assertive(), true);
        window.whereAmI();
        showNotice(window);
        compare(window.lastAnnouncement, "The log folder could not be opened.");
        compare(assertive(), true);
        // The focus is where it was.
        verify(stateOf(window, "messagePane").activeFocus);
    }

    function test_a_moved_divider_announces_its_size(): void {
        const window = openWindow(76);
        tabTo(window, "treeDivider");
        const spy = spyOn(window, "lastAnnouncementChanged");
        keyPress(Qt.Key_Right);
        keyPress(Qt.Key_Right);
        wait(50);
        compare(spy.count, 0, "nothing is said during the move");
        keyRelease(Qt.Key_Right);
        compare(window.lastAnnouncement, "17 grid units");
        compare(spy.count, 1);
        const at = drag(window, "listDivider", 2 * unit, 0);
        release(window, at);
        tryCompare(window, "lastAnnouncement", "24 grid units", 5000);
    }

    function test_no_animation_of_ours_takes_time_when_less_motion_is_asked(): void {
        testCase.motionAsked = Motion.reduced;
        Motion.reduced = false;
        compare(Motion.duration(200), 200);
        const window = openWindow(70);
        const scroll = () => window.pageStack.columnView.scrollDuration;
        const fade = (findChild(part(window, "treeDivider"), "mark") as Item);
        verify(scroll() > 0, "the page row scrolls in some time");
        Motion.reduced = true;
        compare(Motion.duration(200), 0);
        compare(scroll(), 0);
        // The divider's mark is there at once.
        part(window, "treeDivider").forceActiveFocus();
        tryCompare(fade, "opacity", 1, 50);
    }
}
