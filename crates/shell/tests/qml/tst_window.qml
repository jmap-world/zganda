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
        const window = windowAt(program, 0);
        // The wait is for the next frame, which a window already drawn would not make unasked.
        window.update();
        verify(waitForRendering(window.contentItem, 10000), "the window is drawn");
        program.destroy();
        session.destroy();
        wait(0);
    }

    // Every warning fails a test but one of Qt's. When a mailbox is switched while a list still
    // waits for a row it creates ahead, the view cancels that row after the model's reset has
    // removed it: the call only warns and returns.
    function init(): void {
        failOnWarning(/^(?!DelegateModel::cancel: index out range [0-9]+ [0-9]+$)/);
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

    // Whether the window is there and its panes, which are created over several turns of the event
    // loop, are too.
    function isReady(window: ClientWindow): bool {
        return window !== null && (findChild(window, "panes") as Loader).status === Loader.Ready;
    }

    // The window at the row `row` of the program's windows, once it and its panes are created.
    function windowAt(program: Main, row: int): ClientWindow {
        tryVerify(() => program.windows.count > row && isReady(program.windows.objectAt(row) as ClientWindow), 10000, "the window and its panes were created");
        return program.windows.objectAt(row) as ClientWindow;
    }

    // The first window of a program on `session`, drawn and taking keys.
    function firstWindow(program: Main): ClientWindow {
        tryCompare(program.windows, "count", 1, 10000);
        const window = windowAt(program, 0);
        activate(window);
        return window;
    }

    function activate(window: ClientWindow): void {
        // The wait is for the next frame, which a window already drawn would not make unasked.
        window.update();
        verify(waitForRendering(window.contentItem, 10000), "the window is drawn");
        window.requestActivate();
        tryCompare(window, "active", true, 10000);
    }

    function treeOf(window: ClientWindow): ListView {
        const view = findChild(window, "mailboxView") as ListView;
        verify(view !== null, "the window has its tree");
        return view;
    }

    function listOf(window: ClientWindow): ListView {
        const view = findChild(window, "messageView") as ListView;
        verify(view !== null, "the window has its list");
        return view;
    }

    function mailboxRow(tree: ListView, row: int): MailboxDelegate {
        tryVerify(() => tree.itemAtIndex(row) !== null, 10000, "the tree has row " + row);
        return tree.itemAtIndex(row) as MailboxDelegate;
    }

    function messageRow(list: ListView, row: int): MessageDelegate {
        tryVerify(() => list.itemAtIndex(row) !== null, 10000, "the list has row " + row);
        return list.itemAtIndex(row) as MessageDelegate;
    }

    // Waits until every row the list has made shows its message.
    function tryLoaded(list: ListView, count: int): void {
        tryCompare(list, "count", count, 10000);
        tryVerify(() => {
            for (let row = 0; row < count; ++row) {
                const item = list.itemAtIndex(row) as MessageDelegate;
                if (item !== null && !item.loaded)
                    return false;
            }
            return list.itemAtIndex(0) !== null;
        }, 10000, "the rows show their messages");
    }

    // The rows of the tree that show as selected.
    function selectedRows(tree: ListView): list<int> {
        // A view that has not laid out since a row left still holds that row's delegate.
        tree.forceLayout();
        const rows = [];
        for (let row = 0; row < tree.count; ++row) {
            if (mailboxRow(tree, row).selected)
                rows.push(row);
        }
        return rows;
    }

    // When each message on show was received, which no two of the samples share.
    function receivedOf(list: ListView): var {
        const times = [];
        for (let row = 0; row < list.count; ++row) {
            const item = list.itemAtIndex(row) as MessageDelegate;
            if (item !== null && item.loaded)
                times.push(item.received.getTime());
        }
        return times;
    }

    // Returns once the core has handled every event sent before: it opens a window asked for now
    // after them.
    function barrier(session: TestSession, program: Main): void {
        const windows = program.windows.count;
        session.requestWindow();
        tryCompare(program.windows, "count", windows + 1, 10000);
    }

    function stateOf(window: ClientWindow, pane: string): PaneState {
        const state = findChild(findChild(window, pane), "paneState") as PaneState;
        verify(state !== null, "the pane has its state");
        return state;
    }

    function test_a_keyword_set_repaints_one_row(): void {
        const session = createSession();
        session.start(1, 7);
        const program = createProgram();
        const window = firstWindow(program);
        const list = listOf(window);
        tryLoaded(list, 7);
        // Newest first, the fourth message is on the row of index 3, and is the unread one.
        const row = messageRow(list, 3);
        compare(row.unread, true);
        const spy = createTemporaryObject(spyComponent, testCase, {
            "target": window.windowObject.messages,
            "signalName": "dataChanged"
        }) as SignalSpy;
        session.markSeen(4);
        tryCompare(row, "unread", false, 10000);
        verify(spy.count > 0, "the model announced the change");
        for (let i = 0; i < spy.count; ++i) {
            compare(spy.signalArguments[i][0].row, 3);
            compare(spy.signalArguments[i][1].row, 3);
        }
    }

    function test_an_arrow_moves_the_cursor_and_selects_nothing(): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        const window = firstWindow(program);
        const tree = treeOf(window);
        const list = listOf(window);
        tryCompare(tree, "count", 3, 10000);
        tryLoaded(list, 5);
        const before = receivedOf(list);
        tree.forceActiveFocus();
        keyClick(Qt.Key_Down);
        keyClick(Qt.Key_Down);
        compare(tree.currentIndex, 2);
        // The selected row and the row under the cursor are told apart. This is read before the
        // window asked for below takes the keyboard.
        const selected = mailboxRow(tree, 0);
        const current = mailboxRow(tree, 2);
        compare(selected.Accessible.selected, true);
        compare(selected.activeFocus, false);
        compare(current.Accessible.selected, false);
        compare(current.activeFocus, true);
        barrier(session, program);
        compare(selectedRows(tree), [0]);
        compare(list.count, 5);
        compare(receivedOf(list), before);
    }

    function test_enter_and_space_select_the_row_under_the_cursor_data(): var {
        return [
            {
                "tag": "enter",
                "key": Qt.Key_Enter
            },
            {
                "tag": "return",
                "key": Qt.Key_Return
            },
            {
                "tag": "space",
                "key": Qt.Key_Space
            }
        ];
    }

    function test_enter_and_space_select_the_row_under_the_cursor(data: var): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        const window = firstWindow(program);
        const tree = treeOf(window);
        const list = listOf(window);
        tryCompare(tree, "count", 3, 10000);
        tryCompare(list, "count", 5, 10000);
        tree.forceActiveFocus();
        keyClick(Qt.Key_Down);
        keyClick(data.key);
        tryCompare(mailboxRow(tree, 1), "selected", true, 10000);
        tryCompare(list, "count", 3, 10000);
        compare(selectedRows(tree), [1]);
        // The row that is selected already is chosen again.
        keyClick(data.key);
        barrier(session, program);
        compare(selectedRows(tree), [1]);
        compare(list.count, 3);
        compare(tree.currentIndex, 1);
    }

    function test_a_click_selects(): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        const window = firstWindow(program);
        const tree = treeOf(window);
        const list = listOf(window);
        tryCompare(list, "count", 5, 10000);
        mouseClick(mailboxRow(tree, 2));
        tryCompare(mailboxRow(tree, 2), "selected", true, 10000);
        tryCompare(list, "count", 2, 10000);
        compare(tree.currentIndex, 2);
        compare(selectedRows(tree), [2]);
    }

    function test_a_switch_shows_no_row_of_the_old_mailbox(): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        const window = firstWindow(program);
        const list = listOf(window);
        tryLoaded(list, 5);
        const old = receivedOf(list);
        // What the list showed at each change of its length, laid out so that the rows are there.
        const counts = [];
        let stale = 0;
        const record = () => {
            counts.push(list.count);
            list.forceLayout();
            if (list.count !== old.length)
                stale += receivedOf(list).filter(time => old.includes(time)).length;
        };
        list.countChanged.connect(record);
        window.windowObject.selectMailbox(1);
        tryLoaded(list, 3);
        list.countChanged.disconnect(record);
        for (const count of counts)
            verify(count === 0 || count === 3, "the list shows one mailbox or none, not " + count);
        compare(stale, 0, "no row of the mailbox before is on show while the list changes");
        for (const time of receivedOf(list))
            verify(!old.includes(time), "no row is of the mailbox before");
    }

    function test_a_switch_leaves_no_current_row_data(): var {
        return [
            {
                "tag": "to a longer list",
                "from": 1,
                "fromCount": 50,
                "to": 0,
                "toCount": 100
            },
            {
                "tag": "to a shorter list",
                "from": 0,
                "fromCount": 100,
                "to": 1,
                "toCount": 50
            }
        ];
    }

    function test_a_switch_leaves_no_current_row(data: var): void {
        const session = createSession();
        session.start(3, 200);
        const program = createProgram();
        const window = firstWindow(program);
        const list = listOf(window);
        tryCompare(list, "count", 100, 10000);
        window.windowObject.selectMailbox(data.from);
        tryLoaded(list, data.fromCount);
        list.forceActiveFocus();
        keyClick(Qt.Key_End);
        compare(list.currentIndex, data.fromCount - 1);
        window.windowObject.selectMailbox(data.to);
        tryCompare(list, "count", data.toCount, 10000);
        list.forceLayout();
        compare(list.currentIndex, -1, "no row of the new list is current");
        verify(list.atYBeginning, "the list is at its top");
        compare(list.indexAt(1, list.contentY + 1), 0, "the first row is the top one");
        tryLoaded(list, data.toCount);
        keyClick(Qt.Key_Down);
        compare(list.currentIndex, 0, "Down makes the first row current");
    }

    // A selection made faster than views open.
    function test_fifty_selections_in_one_turn_end_on_the_last(): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        const window = firstWindow(program);
        const tree = treeOf(window);
        const list = listOf(window);
        tryLoaded(list, 5);
        for (let i = 0; i < 50; ++i)
            window.windowObject.selectMailbox(i % 2 === 0 ? 1 : 2);
        barrier(session, program);
        tryCompare(mailboxRow(tree, 2), "selected", true, 10000);
        tryLoaded(list, 2);
        compare(selectedRows(tree), [2]);
        // The last mailbox holds the fourth and eighth messages.
        const hours = receivedOf(list).map(time => new Date(time).getUTCHours()).sort((a, b) => a - b);
        compare(hours, [4, 8]);
    }

    function test_closing_one_window_leaves_the_other_as_it_was(): void {
        const session = createSession();
        session.start(3, 200);
        const program = createProgram();
        const first = firstWindow(program);
        session.requestWindow();
        tryCompare(program.windows, "count", 2, 10000);
        const second = windowAt(program, 1);
        activate(second);
        const tree = treeOf(second);
        const list = listOf(second);
        tryCompare(list, "count", 100, 10000);
        second.windowObject.selectMailbox(1);
        tryCompare(list, "count", 50, 10000);
        tryLoaded(list, 50);
        list.positionViewAtIndex(20, ListView.Beginning);
        tryVerify(() => list.indexAt(1, list.contentY + 1) === 20, 10000, "the list is scrolled");
        const removed = createTemporaryObject(spyComponent, testCase, {
            "target": program.windows,
            "signalName": "objectRemoved"
        }) as SignalSpy;
        first.close();
        tryCompare(removed, "count", 1, 10000);
        barrier(session, program);
        compare(selectedRows(tree), [1]);
        compare(list.count, 50);
        compare(list.indexAt(1, list.contentY + 1), 20);
    }

    function test_a_window_closed_as_it_opens_or_twice(): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        const first = firstWindow(program);
        // Closed twice in the turn that asks for another.
        session.requestWindow();
        first.close();
        first.windowObject.close();
        const removed = createTemporaryObject(spyComponent, testCase, {
            "target": program.windows,
            "signalName": "objectRemoved"
        }) as SignalSpy;
        tryCompare(removed, "count", 1, 10000);
        tryCompare(program.windows, "count", 1, 10000);
        // The window that stays must be there first, or the next step would close it too.
        windowAt(program, 0);
        // Closed twice as it opens.
        const closeAtOnce = (index, object) => {
            object.close();
            object.windowObject.close();
        };
        program.windows.objectAdded.connect(closeAtOnce);
        session.requestWindow();
        tryCompare(removed, "count", 2, 10000);
        program.windows.objectAdded.disconnect(closeAtOnce);
        compare(program.windows.count, 1);
        const window = windowAt(program, 0);
        activate(window);
        const list = listOf(window);
        tryCompare(list, "count", 5, 10000);
        window.windowObject.selectMailbox(1);
        tryCompare(list, "count", 3, 10000);
        compare(selectedRows(treeOf(window)), [1]);
    }

    function test_messages_added_and_removed_show_in_the_list(): void {
        const session = createSession();
        session.start(1, 4);
        const program = createProgram();
        const list = listOf(firstWindow(program));
        tryCompare(list, "count", 4, 10000);
        session.addMessages(3);
        tryCompare(list, "count", 7, 10000);
        session.removeMessages(2);
        tryCompare(list, "count", 5, 10000);
        session.addMessages(1);
        tryCompare(list, "count", 6, 10000);
    }

    // What QML reads of the frame, and each method called as QML calls it: with an enum's value,
    // and with a notice's number as the list of notices gives it.
    function test_the_frame_is_read_and_set_from_qml(): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        const window = firstWindow(program);
        const object = window.windowObject;
        tryCompare(listOf(window), "count", 5, 10000);
        verify(object.mailboxes.selectedName !== "", "the selected mailbox has a name");
        compare(object.readingPane, ZgandaWindow.Beside);
        compare(object.details, ZgandaWindow.Automatic);
        compare(object.treeShown, true);
        compare([object.treeWidth, object.listWidth, object.listHeight], [150, 220, 0]);
        compare(object.mailboxesCode + object.messagesCode, "");
        compare(object.canReconnect, false);
        object.placeReadingPane(ZgandaWindow.Below);
        tryCompare(object, "readingPane", ZgandaWindow.Below, 10000);
        object.setDetails(ZgandaWindow.Closed);
        tryCompare(object, "details", ZgandaWindow.Closed, 10000);
        object.showTree(false);
        tryCompare(object, "treeShown", false, 10000);
        object.moveDivider(ZgandaWindow.TreeDivider, 200);
        tryCompare(object, "treeWidth", 200, 10000);
        object.moveDivider(ZgandaWindow.ListBelowDivider, 90);
        tryCompare(object, "listHeight", 90, 10000);
        program.root.zoomIn();
        tryCompare(program.root, "textSize", 110, 10000);
        program.root.resetZoom();
        tryCompare(program.root, "textSize", 100, 10000);
        program.root.setSingleKeys(true);
        tryCompare(program.root, "singleKeys", true, 10000);

        compare(object.notices.length, 0);
        // The store of a test has no folder of log files, so the folder is not opened.
        ignoreWarning(/code=OpenRefused/);
        object.openLogFolder();
        tryVerify(() => object.notices.length === 1, 10000, "the window has a notice");
        verify(object.notices.includes(ZgandaWindow.LogFolderNotOpened), "it is of the folder");
        object.dismissNotice(object.notices[0]);
        tryVerify(() => object.notices.length === 0, 10000, "the notice is gone");
    }

    function test_the_selected_mailbox_is_removed(): void {
        const session = createSession();
        session.start(3, 10);
        const program = createProgram();
        const window = firstWindow(program);
        const tree = treeOf(window);
        const list = listOf(window);
        tryCompare(list, "count", 5, 10000);
        window.windowObject.selectMailbox(1);
        tryCompare(list, "count", 3, 10000);
        session.removeMailbox(1);
        tryCompare(tree, "count", 2, 10000);
        tryCompare(list, "count", 0, 10000);
        barrier(session, program);
        compare(selectedRows(tree), []);
        compare(window.windowObject.mailboxesFailure, ZgandaWindow.NoFailure);
        compare(window.windowObject.messagesFailure, ZgandaWindow.NoFailure);
    }

    function test_a_failed_pane_shows_its_message_and_the_other_goes_on(): void {
        const session = createSession();
        session.startWithTooManyMailboxes();
        ignoreWarning(/code=TooManyRows/);
        const program = createProgram();
        const window = firstWindow(program);
        const object = window.windowObject;
        tryCompare(object, "mailboxesFailure", ZgandaWindow.TooManyRows, 10000);
        const state = stateOf(window, "mailboxPane");
        tryVerify(() => findChild(state, "paneFault") !== null, 10000, "the pane says why");
        const message = findChild(state, "paneFault");
        compare(message["visible"], true);
        compare(message["text"], "This list is too long to show.");
        compare(message["explanation"], "Open another mailbox. [TooManyRows]");
        compare(treeOf(window).visible, false);
        // The inbox holds every second message of the ten.
        const list = listOf(window);
        tryLoaded(list, 5);
        compare(list.visible, true);
        compare(object.messagesFailure, ZgandaWindow.NoFailure);
        compare(stateOf(window, "messagePane").visible, false);
    }

    // A tree that fails while it has the keyboard: its rows are still in its model, out of sight.
    function test_keys_do_nothing_to_a_tree_that_failed(): void {
        const session = createSession();
        // As many mailboxes as a tree may hold.
        session.start(10000, 10);
        const program = createProgram();
        const window = firstWindow(program);
        const tree = treeOf(window);
        const list = listOf(window);
        tryCompare(tree, "count", 10000, 10000);
        tryCompare(list, "count", 5, 10000);
        tree.forceActiveFocus();
        keyClick(Qt.Key_Home);
        keyClick(Qt.Key_Down);
        compare(tree.currentIndex, 1);
        ignoreWarning(/code=TooManyRows/);
        session.addMailbox();
        tryCompare(window.windowObject, "mailboxesFailure", ZgandaWindow.TooManyRows, 10000);
        compare(tree.activeFocus, false);
        keyClick(Qt.Key_Down);
        keyClick(Qt.Key_Return);
        keyClick(Qt.Key_Space);
        compare(tree.currentIndex, 1);
        // The window the barrier opens has a tree of its own, which fails too.
        ignoreWarning(/code=TooManyRows/);
        barrier(session, program);
        // The warning comes with the failure, which the barrier does not wait for.
        tryCompare(windowAt(program, 1).windowObject, "mailboxesFailure", ZgandaWindow.TooManyRows, 10000);
        compare(list.count, 5);
    }

    function test_a_refused_request_arrives_once_the_views_are_let_go(): void {
        const session = createSession();
        session.start(1, 1200);
        const program = createProgram();
        const list = listOf(firstWindow(program));
        tryLoaded(list, 1200);
        session.holdViews();
        session.fillViewsQueue();
        list.positionViewAtEnd();
        const last = messageRow(list, 1199);
        compare(last.loaded, false);
        // The list offers its request on a later turn of the loop, and is refused.
        wait(0);
        session.releaseViews();
        tryCompare(last, "loaded", true, 10000);
    }

    function test_a_ready_store_shows_one_window_with_its_lists(): void {
        createSession().start(20, 500);
        const program = createProgram();
        tryCompare(program.windows, "count", 1, 10000);
        const window = windowAt(program, 0);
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
        const first = windowAt(program, 0);
        const second = windowAt(program, 1);
        first.close();
        tryCompare(program.windows, "count", 1, 10000);
        compare(program.windows.objectAt(0), second, "the other window stays");
        verify(second.visible, "the other window is shown");
        // Time for the window and its object to be deleted, which must go without a warning.
        wait(100);
    }
}
