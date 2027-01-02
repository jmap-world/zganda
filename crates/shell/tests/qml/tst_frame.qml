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

    // One warning is let through, which is Qt's, as tst_window.qml says. From right to left there is
    // another, of two lines, on a binding of Kirigami's page row.
    function init(): void {
        if (Application.layoutDirection === Qt.RightToLeft)
            failOnWarning(/^(?!DelegateModel::cancel: index out range [0-9]+ [0-9]+$|QQmlExpression: Expression \S+\/org\/kde\/kirigami\/controls\/PageRow\.qml:[0-9]+:[0-9]+ depends on non-bindable properties:$|    QQuickRectangle::gradient$)/);
        else
            failOnWarning(/^(?!DelegateModel::cancel: index out range [0-9]+ [0-9]+$)/);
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
