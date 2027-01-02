// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The window's two lists, over a store of 300 mailboxes with 300 messages in the inbox: each role
// reaches the delegate, a placeholder becomes a row, Tab from the tree stops on the message list
// with no row current, a window closed before its rows arrive goes without a warning, HTML in a
// subject is shown as its own characters, the keys move the current row and expand and collapse the
// tree, the rows are a whole number of 16 px high, each date lies within the list, the window works
// mirrored, every row is named for assistive technology, each text is aligned to its own direction,
// and a row that could not be read and a selected mailbox say so. Over a million messages the wheel
// and a flick move the list, a jump shows the row it names, and End and Home reach both ends; how
// long each takes is `tst_million.qml`'s to judge, in the release build.
//
// The messages are computed from their numbers, and the list shows the newest first, so a test
// finds the row of the message it names with `rowOf`. A message's sender is the sample at its
// number, its subject likewise, and every fourth message is unread, every seventh has attachments,
// every thirteenth is flagged, and the eighth subject is HTML with an image. The first mailbox is
// the inbox, at the top of a tree of 121 mailboxes.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Window
import QtTest
import org.kde.kirigami as Kirigami
import org.zganda.shell

TestCase {
    id: testCase

    readonly property string firstSender: "ليلى منصور"
    readonly property string firstSubject: "اجتماع الفريق يوم الأحد"
    readonly property string lastSubject: "Re: الميزانية for Q3 review"
    readonly property string htmlSubject: "<b>Monthly report</b> <img src=\"http://example.com/x.png\">"
    readonly property int messageRows: 300
    readonly property int mailboxRows: 300
    readonly property int firstTree: 121
    readonly property int millionRows: 1000000

    name: "Lists"
    when: windowShown
    width: 960
    height: 640
    // A TestCase is hidden unless told otherwise, and so would be the pages created in it.
    visible: true

    Component {
        id: sessionComponent

        TestSession {}
    }

    Component {
        id: programComponent

        Main {}
    }

    Component {
        id: emptyComponent

        ListView {
            id: emptyView

            width: 200
            height: 200
            model: 0
            focus: true
            Keys.onPressed: event => {
                event.accepted = emptyKeys.handle(event);
            }

            ListKeys {
                id: emptyKeys

                view: emptyView
                tree: true
            }
        }
    }

    Component {
        id: damagedMessageComponent

        MessageDelegate {
            index: 0
            sender: ""
            subject: ""
            received: new Date(0)
            unread: false
            flagged: false
            attachments: false
            loaded: false
            damaged: true
            width: 400
            height: 64
        }
    }

    Component {
        id: messageComponent

        MessageDelegate {
            index: 0
            sender: "Maria Okafor"
            subject: "Harbour \u202Esurvey"
            received: new Date(2027, 0, 3, 10, 42)
            unread: false
            flagged: false
            attachments: false
            loaded: true
            damaged: false
            width: 400
        }
    }

    // The sample of the row heights, in the application's font.
    Component {
        id: sampleComponent

        Text {
            text: "Ágjy 永あ ที่นี้ 😀"
            textFormat: Text.PlainText
            font: Kirigami.Theme.defaultFont
        }
    }

    Component {
        id: mailboxComponent

        MailboxDelegate {
            index: 0
            role: ""
            depth: 0
            expanded: false
            hasChildren: false
            selected: false
            damaged: false
            width: 400
        }
    }

    Component {
        id: damagedMailboxComponent

        MailboxDelegate {
            index: 0
            name: ""
            role: ""
            depth: 0
            expanded: false
            hasChildren: false
            selected: true
            damaged: true
            width: 200
            height: 32
        }
    }

    // A program on `session`, which was started first, so that the program finds it.
    function createProgram(): Main {
        const program = createTemporaryObject(programComponent, testCase) as Main;
        verify(program !== null, "the program was created");
        return program;
    }

    function createSession(): TestSession {
        const session = createTemporaryObject(sessionComponent, testCase) as TestSession;
        verify(session !== null, "the session was created");
        return session;
    }

    function activate(window: ClientWindow): void {
        // The wait is for the next frame, which a window already drawn would not make unasked.
        window.update();
        verify(waitForRendering(window.contentItem, 10000), "the window is drawn");
        window.requestActivate();
        tryCompare(window, "active", true, 10000);
    }

    // Whether the window is there and its panes, which are created over several turns of the event
    // loop, are too.
    function isReady(window: ClientWindow): bool {
        return window !== null && (findChild(window, "panes") as Loader).status === Loader.Ready;
    }

    // The window at the row `row` of the program's windows, once it and its panes are created.
    function windowAt(program: Main, row: int): ClientWindow {
        tryCompare(program.windows, "count", row + 1, 10000);
        tryVerify(() => isReady(program.windows.objectAt(row) as ClientWindow), 10000, "the window and its panes were created");
        return program.windows.objectAt(row) as ClientWindow;
    }

    function firstWindow(program: Main): ClientWindow {
        const window = windowAt(program, 0);
        activate(window);
        return window;
    }

    // A window, shown with every row of both lists, in the direction asked for.
    function createWindow(mirrored: bool): ClientWindow {
        createSession().startInbox(mailboxRows, messageRows);
        const window = firstWindow(createProgram());
        window.LayoutMirroring.enabled = mirrored;
        window.LayoutMirroring.childrenInherit = mirrored;
        tryCompare(messageView(window), "count", messageRows, 5000);
        tryCompare(mailboxView(window), "count", mailboxRows, 5000);
        return window;
    }

    function messageView(window: ClientWindow): ListView {
        const found = findChild(window, "messageView") as ListView;
        verify(found !== null, "the window has its list");
        return found;
    }

    function mailboxView(window: ClientWindow): ListView {
        const found = findChild(window, "mailboxView") as ListView;
        verify(found !== null, "the window has its tree");
        return found;
    }

    // Where the message numbered `message` was received, as seconds of the one day all of the
    // messages of the tests' lists were received on.
    function secondOfDay(message: int): int {
        return message % 24 * 3600 + message % 60 * 60 + Math.floor(message / 60) % 60;
    }

    // The row of the message numbered `message` in a list of the first `messageRows` messages.
    function rowOf(message: int): int {
        let row = 0;
        for (let other = 1; other <= messageRows; ++other) {
            if (secondOfDay(other) > secondOfDay(message))
                ++row;
        }
        return row;
    }

    // The message row at `row`, once it shows a message.
    function loadedMessage(view: ListView, row: int): MessageDelegate {
        view.positionViewAtIndex(row, ListView.Contain);
        view.forceLayout();
        tryVerify(() => {
            const item = view.itemAtIndex(row) as MessageDelegate;
            return item !== null && item.loaded;
        }, 5000, "message row " + row + " arrived");
        return view.itemAtIndex(row) as MessageDelegate;
    }

    function mailboxRow(view: ListView, row: int): MailboxDelegate {
        view.positionViewAtIndex(row, ListView.Contain);
        view.forceLayout();
        const item = view.itemAtIndex(row) as MailboxDelegate;
        verify(item !== null, "mailbox row " + row + " exists");
        return item;
    }

    function label(row: Item, objectName: string): Text {
        const found = findChild(row, objectName) as Text;
        verify(found !== null, objectName + " was found");
        return found;
    }

    function test_each_role_reaches_the_delegate(): void {
        const window = createWindow(false);
        const view = messageView(window);
        const first = loadedMessage(view, rowOf(1));
        compare(first.sender, firstSender);
        compare(first.subject, firstSubject);
        verify(!isNaN(first.received.getTime()), "the date is valid");
        compare(label(first, "senderLabel").text, firstSender);
        compare(label(first, "subjectLabel").text, firstSubject);
        compare(label(first, "dateLabel").text, Qt.locale().toString(first.received, Locale.ShortFormat));
        verify(!first.unread && !first.flagged && !first.attachments, "message 1 has no mark");
        verify(!findChild(first, "unreadMark").visible, "no unread mark on message 1");

        const unread = loadedMessage(view, rowOf(4));
        verify(unread.unread, "message 4 is unread");
        verify(findChild(unread, "unreadMark").visible, "message 4 shows the unread mark");
        const attached = loadedMessage(view, rowOf(7));
        verify(attached.attachments, "message 7 has attachments");
        verify(findChild(attached, "attachmentMark").visible, "message 7 shows the attachment mark");
        const flagged = loadedMessage(view, rowOf(13));
        verify(flagged.flagged, "message 13 is flagged");
        verify(findChild(flagged, "flagMark").visible, "message 13 shows the flag mark");

        const tree = mailboxView(window);
        const inbox = mailboxRow(tree, 0);
        compare(inbox.depth, 0);
        verify(inbox.hasChildren && inbox.expanded, "the inbox holds shown mailboxes");
        compare(inbox.role, "inbox");
        verify(inbox.name.length > 0, "the inbox has a name");
        compare(label(inbox, "nameLabel").text, inbox.name);
        compare(mailboxRow(tree, 1).depth, 1);
    }

    // The last row, which nothing has asked for while the window showed its first rows. It holds
    // message 120, the oldest.
    function test_a_placeholder_becomes_a_row(): void {
        const view = messageView(createWindow(false));
        const last = messageRows - 1;
        view.positionViewAtIndex(last, ListView.End);
        view.forceLayout();
        const waiting = view.itemAtIndex(last) as MessageDelegate;
        verify(waiting !== null, "the last row exists at once");
        verify(!waiting.loaded, "the last row is a placeholder before the store answers");
        verify(findChild(waiting, "placeholder").visible, "the placeholder draws its bars");
        verify(!label(waiting, "subjectLabel").visible, "no text is shown for a placeholder");
        compare(waiting.Accessible.name, "Loading");
        tryVerify(() => waiting.loaded, 5000, "the last row arrived");
        verify(!findChild(waiting, "placeholder").visible, "the bars are gone");
        verify(label(waiting, "subjectLabel").visible, "the subject is shown");
        compare(label(waiting, "subjectLabel").text, lastSubject);
    }

    // The message list opens with no current row, so that Tab from the mailbox tree stops on the
    // list itself and not on its first row.
    function test_tab_stops_on_the_message_list(): void {
        const window = createWindow(false);
        const view = messageView(window);
        compare(view.currentIndex, -1, "no message is current when the window opens");
        compare(window.activeFocusItem, view, "the list has the focus when the window opens");
        const tree = mailboxView(window);
        tree.forceActiveFocus();
        verify(tree.activeFocus, "the mailbox tree has the focus");
        keyClick(Qt.Key_Tab);
        compare(window.activeFocusItem, view, "Tab moved the focus to the message list");
        compare(view.currentIndex, -1, "Tab made no message current");
    }

    // A window whose lists are still waiting for the store goes without a warning, and so does one
    // whose panes are not created yet. The first window of a process may warn about fonts it loads
    // once, so the warnings count from the second.
    function test_a_window_closed_before_its_rows_arrive(): void {
        const session = createSession();
        session.startInbox(mailboxRows, messageRows);
        const program = createProgram();
        firstWindow(program);
        failOnWarning(/.*/);
        session.holdViews();
        session.requestWindow();
        const second = windowAt(program, 1);
        compare(messageView(second).count, 0, "the store has answered nothing yet");
        const gone = [];
        second.Component.destruction.connect(() => gone.push("second"));
        second.close();
        tryCompare(program.windows, "count", 1, 10000);
        tryCompare(gone, "length", 1, 10000);
        // A window closed as it is created. Its panes may be there by then, so they are started
        // again, and the window closes while they load.
        const closeAtOnce = (index, object) => {
            const panes = findChild(object, "panes") as Loader;
            panes.active = false;
            panes.active = true;
            compare(panes.status, Loader.Loading, "the panes are not created yet");
            object.Component.destruction.connect(() => gone.push("third"));
            object.close();
        };
        program.windows.objectAdded.connect(closeAtOnce);
        session.requestWindow();
        tryCompare(gone, "length", 2, 10000);
        program.windows.objectAdded.disconnect(closeAtOnce);
        compare(program.windows.count, 1);
        session.releaseViews();
        // Time for what the store answers to arrive, and for the window to be deleted.
        wait(200);
    }

    function test_rich_text_in_a_subject_is_shown_as_characters(): void {
        const view = messageView(createWindow(false));
        const html = loadedMessage(view, rowOf(8));
        compare(html.subject, htmlSubject);
        const subject = label(html, "subjectLabel");
        compare(subject.textFormat, Text.PlainText);
        compare(subject.text, htmlSubject);
    }

    function test_home_end_page_keys_move_the_current_row(): void {
        const view = messageView(createWindow(false));
        view.forceActiveFocus();
        view.currentIndex = 0;
        loadedMessage(view, 0);
        const page = Math.floor(view.height / view.itemAtIndex(0).height);
        verify(page > 1, "more than one row fits");
        keyClick(Qt.Key_End);
        compare(view.currentIndex, messageRows - 1);
        keyClick(Qt.Key_Home);
        compare(view.currentIndex, 0);
        keyClick(Qt.Key_PageDown);
        compare(view.currentIndex, page);
        keyClick(Qt.Key_PageDown);
        compare(view.currentIndex, page * 2);
        keyClick(Qt.Key_PageUp);
        compare(view.currentIndex, page);
        keyClick(Qt.Key_PageUp);
        keyClick(Qt.Key_PageUp);
        compare(view.currentIndex, 0, "Page Up stops at the first row");
        keyClick(Qt.Key_End);
        keyClick(Qt.Key_PageDown);
        compare(view.currentIndex, messageRows - 1, "Page Down stops at the last row");
        keyClick(Qt.Key_Up);
        compare(view.currentIndex, messageRows - 2, "the view's own keys still work");
    }

    function test_keys_on_an_empty_list_do_nothing(): void {
        testCase.Window.window.requestActivate();
        tryCompare(testCase.Window.window, "active", true, 10000);
        const view = createTemporaryObject(emptyComponent, testCase) as ListView;
        verify(view !== null, "the empty list was created");
        view.forceActiveFocus();
        for (const key of [Qt.Key_Home, Qt.Key_End, Qt.Key_PageUp, Qt.Key_PageDown, Qt.Key_Left, Qt.Key_Right]) {
            keyClick(key);
            compare(view.currentIndex, -1, "key " + key + " moved nothing");
        }
    }

    function test_left_and_right_collapse_and_expand(): void {
        const tree = mailboxView(createWindow(false));
        tree.forceActiveFocus();
        tree.currentIndex = 0;
        keyClick(Qt.Key_Left);
        compare(tree.count, mailboxRows - (firstTree - 1), "Left collapsed the inbox");
        compare(tree.currentIndex, 0);
        keyClick(Qt.Key_Left);
        compare(tree.currentIndex, 0, "a top-level row has no parent to move to");
        keyClick(Qt.Key_Right);
        compare(tree.count, mailboxRows, "Right expanded the inbox");
        compare(tree.currentIndex, 0);
        keyClick(Qt.Key_Right);
        compare(tree.currentIndex, 1, "Right on an expanded row moves to its first child");
        keyClick(Qt.Key_Left);
        verify(!mailboxRow(tree, 1).expanded, "Left collapsed the child");
        keyClick(Qt.Key_Left);
        compare(tree.currentIndex, 0, "Left on a collapsed row moves to its parent");

        // A row deep in the first tree, whose parent is far above it.
        keyClick(Qt.Key_Right);
        compare(tree.currentIndex, 1);
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_End);
        const last = tree.currentIndex;
        const depth = mailboxRow(tree, last).depth;
        keyClick(Qt.Key_Left);
        verify(tree.currentIndex < last, "Left moved up");
        compare(mailboxRow(tree, tree.currentIndex).depth, depth - 1, "to the parent");
    }

    function test_row_heights_are_multiples_of_16(): void {
        const window = createWindow(false);
        const message = loadedMessage(messageView(window), 0).height;
        const mailbox = mailboxRow(mailboxView(window), 0).height;
        verify(message > 0 && message % 16 === 0, "message rows are a multiple of 16 px");
        verify(mailbox > 0 && mailbox % 16 === 0, "mailbox rows are a multiple of 16 px");
    }

    function test_a_row_is_as_tall_as_the_measured_sample_data(): var {
        return [
            {
                "tag": "the default size",
                "steps": 0
            },
            {
                "tag": "twice the size",
                "steps": 5
            }
        ];
    }

    // The sample has a letter of each script that is tall. A row holds its lines and the space the
    // style leaves around them, and no more than the next multiple of 16 px.
    function test_a_row_is_as_tall_as_the_measured_sample(data: var): void {
        createSession().startInbox(mailboxRows, messageRows);
        const program = createProgram();
        const window = firstWindow(program);
        const sample = createTemporaryObject(sampleComponent, testCase) as Text;
        const before = sample.implicitHeight;
        for (let step = 0; step < data.steps; ++step)
            program.root.zoomIn();
        tryCompare(program.root, "textSize", data.steps === 0 ? 100 : 200, 5000);
        if (data.steps > 0)
            tryVerify(() => sample.implicitHeight > before * 1.8, 5000, "the sample is about twice as tall");
        tryCompare(RowMetrics, "lineHeight", Math.ceil(sample.implicitHeight), 5000);
        const view = messageView(window);
        const check = (row, lines) => {
            const height = RowMetrics.rowHeight(lines);
            tryCompare(row, "height", height, 5000);
            const needed = lines * RowMetrics.lineHeight + row.topPadding + row.bottomPadding;
            verify(height % 16 === 0 && height >= needed && height < needed + 32, height + " px hold " + needed);
        };
        tryCompare(view, "count", messageRows, 5000);
        const message = loadedMessage(view, 0);
        check(message, 2);
        check(mailboxRow(mailboxView(window), 0), 1);
        const subject = label(message, "subjectLabel");
        tryVerify(() => subject.height >= subject.contentHeight, 5000, "the subject is not cut");
        tryVerify(() => subject.mapToItem(message, 0, subject.height).y <= message.height, 5000, "and lies within its row");
        program.root.resetZoom();
        tryCompare(sample, "implicitHeight", before, 5000);
    }

    function test_the_row_says_status_first_then_sender_subject_and_date_data(): var {
        return [
            {
                "tag": "no state",
                "states": {},
                "said": ""
            },
            {
                "tag": "unread",
                "states": {
                    "unread": true
                },
                "said": "Unread, "
            },
            {
                "tag": "flagged",
                "states": {
                    "flagged": true
                },
                "said": "Flagged, "
            },
            {
                "tag": "an attachment",
                "states": {
                    "attachments": true
                },
                "said": "Has attachment, "
            },
            {
                "tag": "all three",
                "states": {
                    "unread": true,
                    "flagged": true,
                    "attachments": true
                },
                "said": "Unread, Flagged, Has attachment, "
            }
        ];
    }

    function test_the_row_says_status_first_then_sender_subject_and_date(data: var): void {
        const row = createTemporaryObject(messageComponent, testCase, data.states) as MessageDelegate;
        const date = Qt.locale().toString(row.received, Locale.ShortFormat);
        compare(row.Accessible.name, data.said + [Bidi.isolate("Maria Okafor"), Bidi.isolate("Harbour survey"), date].join(", "));
        compare(row.Accessible.description, "");
    }

    // A text that holds a line break is shown and said in one line, as its row has the height of one.
    function test_a_line_break_in_a_name_is_a_space(): void {
        const broken = "a\nb\rc\u2028d\u2029e";
        const names = label(createTemporaryObject(mailboxComponent, testCase, {
            "name": broken
        }) as MailboxDelegate, "nameLabel");
        const plain = label(createTemporaryObject(mailboxComponent, testCase, {
            "name": "a b c d e"
        }) as MailboxDelegate, "nameLabel");
        compare(names.text, "a b c d e");
        compare(names.implicitHeight, plain.implicitHeight);
        const mailbox = createTemporaryObject(mailboxComponent, testCase, {
            "name": broken
        }) as MailboxDelegate;
        compare(mailbox.Accessible.name, "\u2068a b c d e\u2069");
        const message = createTemporaryObject(messageComponent, testCase, {
            "sender": broken,
            "subject": broken
        }) as MessageDelegate;
        for (const name of ["senderLabel", "subjectLabel"]) {
            compare(label(message, name).text, "a b c d e");
            compare(label(message, name).lineCount, 1);
        }
        verify(message.Accessible.name.startsWith("\u2068a b c d e\u2069, \u2068a b c d e\u2069, "), message.Accessible.name);
    }

    // Each row as wide as the list, and its date within the list, in both directions: a row wider
    // than the list would put the date under the scroll bar or past the edge.
    function test_dates_lie_within_the_list(): void {
        for (const mirrored of [false, true]) {
            const view = messageView(createWindow(mirrored));
            for (const row of [0, 1, 2]) {
                const item = loadedMessage(view, row);
                compare(item.width, view.width, "row " + row + " is as wide as the list");
                const date = label(item, "dateLabel");
                // The row's layouts place the date when they are polished; a row that has just
                // loaded keeps its placeholder layout until then. Only these two are waited for:
                // other items of the window may ask to be polished again at any time.
                const line = date.parent as Item;
                verify(waitForPolish(line, 5000) && waitForPolish(line.parent as Item, 5000), "row " + row + " was laid out");
                const left = date.mapToItem(view, 0, 0).x;
                verify(left >= 0 && left + date.width <= view.width, "the date of row " + row + " lies within the list (" + left + " to " + (left + date.width) + " of " + view.width + ")");
            }
        }
    }

    function test_mirrored_layout_shows_rows(): void {
        const window = createWindow(true);
        const view = messageView(window);
        const tree = mailboxView(window);
        const row = loadedMessage(view, rowOf(1));
        verify(row.width > 0 && row.height > 0, "a message row is shown");
        compare(label(row, "subjectLabel").text, firstSubject);
        verify(tree.mapToItem(window.contentItem, 0, 0).x > view.mapToItem(window.contentItem, 0, 0).x, "the tree is on the right");
        const date = label(row, "dateLabel");
        verify(date.mapToItem(row, 0, 0).x + date.width / 2 < row.width / 2, "the date is on the left");
        const child = mailboxRow(tree, 1);
        const name = label(child, "nameLabel");
        const left = name.mapToItem(child, 0, 0).x;
        const right = child.width - left - name.width;
        verify(right > left, "an indented row is indented from the right");
    }

    function test_each_row_is_named_for_assistive_technology(): void {
        const window = createWindow(false);
        const view = messageView(window);
        const tree = mailboxView(window);
        compare(view.Accessible.role, Accessible.List);
        compare(tree.Accessible.role, Accessible.List);
        verify(view.Accessible.name.length > 0 && tree.Accessible.name.length > 0, "both lists are named");
        verify(view.Accessible.name !== tree.Accessible.name, "the lists' names differ");

        const first = loadedMessage(view, rowOf(1));
        compare(first.Accessible.role, Accessible.ListItem);
        compare(first.Accessible.name, [Bidi.isolate(firstSender), Bidi.isolate(firstSubject), Qt.locale().toString(first.received, Locale.ShortFormat)].join(", "));
        compare(first.Accessible.description, "", "the name says it all");
        view.currentIndex = rowOf(1);
        verify(first.Accessible.selected, "the current row is selected");
        const unread = loadedMessage(view, rowOf(4));
        verify(unread.Accessible.name.startsWith("Unread, "), "the name says unread first");
        verify(!unread.Accessible.selected, "another row is not selected");
        verify(loadedMessage(view, rowOf(13)).Accessible.name.startsWith("Flagged, "), "the name says flagged first");
        verify(loadedMessage(view, rowOf(7)).Accessible.name.startsWith("Has attachment, "), "the name says that it has one first");

        // In the tree's order, mailboxes 1, 2, 5, 14 and 41: the fifth row is five deep, a leaf.
        const leaf = mailboxRow(tree, 4);
        verify(!leaf.hasChildren && !leaf.Accessible.expandable, "a mailbox with none under it cannot be expanded");
        const inbox = mailboxRow(tree, 0);
        compare(inbox.Accessible.role, Accessible.ListItem);
        compare(inbox.Accessible.name, Bidi.isolate(inbox.name));
        verify(inbox.Accessible.expandable, "the inbox can be expanded");
        verify(inbox.Accessible.expanded, "the inbox is expanded");
        tree.forceActiveFocus();
        tree.currentIndex = 0;
        keyClick(Qt.Key_Left);
        verify(!mailboxRow(tree, 0).Accessible.expanded, "the collapsed inbox says so");
    }

    function test_a_damaged_row_and_a_selected_mailbox_say_so(): void {
        const said = "This row could not be read";
        const message = createTemporaryObject(damagedMessageComponent, testCase) as MessageDelegate;
        verify(message !== null, "the message row was created");
        verify(label(message, "damagedLabel").visible, "the damaged text is shown");
        compare(label(message, "damagedLabel").text, said);
        verify(!findChild(message, "placeholder").visible, "no bars of a row still loading");
        verify(!label(message, "subjectLabel").visible, "no subject is shown");
        compare(message.Accessible.name, said);

        const mailbox = createTemporaryObject(damagedMailboxComponent, testCase) as MailboxDelegate;
        verify(mailbox !== null, "the mailbox row was created");
        compare(label(mailbox, "nameLabel").text, said);
        compare(mailbox.Accessible.name, said);
        verify(mailbox.highlighted, "the selected mailbox is highlighted");
        verify(mailbox.Accessible.selected, "the selected mailbox says so");
    }

    function test_text_is_aligned_to_its_own_direction(): void {
        const window = createWindow(false);
        const first = loadedMessage(messageView(window), rowOf(1));
        compare(label(first, "senderLabel").effectiveHorizontalAlignment, Text.AlignRight, "an Arabic sender is on the right");
        compare(label(first, "subjectLabel").effectiveHorizontalAlignment, Text.AlignRight, "an Arabic subject is on the right");
        const latin = loadedMessage(messageView(window), rowOf(9));
        compare(label(latin, "subjectLabel").effectiveHorizontalAlignment, Text.AlignLeft, "a Latin subject is on the left");

        const tree = mailboxView(window);
        let hebrew = -1;
        for (let row = 0; row < tree.count && hebrew < 0; ++row) {
            if (mailboxRow(tree, row).name === "ארכיון")
                hebrew = row;
        }
        verify(hebrew >= 0, "a mailbox has a Hebrew name");
        compare(label(mailboxRow(tree, hebrew), "nameLabel").effectiveHorizontalAlignment, Text.AlignRight, "a Hebrew name is on the right");

        const mirroredView = messageView(createWindow(true));
        compare(label(loadedMessage(mirroredView, rowOf(1)), "subjectLabel").effectiveHorizontalAlignment, Text.AlignRight, "an Arabic subject stays on the right");
        const english = loadedMessage(mirroredView, rowOf(8));
        compare(english.sender, "Alex Morgan");
        compare(label(english, "senderLabel").effectiveHorizontalAlignment, Text.AlignLeft, "a Latin sender is on the left of a mirrored window");
    }

    // Over a million rows the wheel and a flick move the list, a jump shows the row it names, and
    // End and Home reach the last and the first row.
    function test_a_million_rows_scroll_and_jump(): void {
        // Filling the store, when no run kept one, takes longer than a wait below.
        const session = createSession();
        session.startMillion();
        const view = messageView(firstWindow(createProgram()));
        tryCompare(view, "count", millionRows, 10000);

        let from = view.contentY;
        mouseWheel(view, view.width / 2, view.height / 2, 0, -120);
        tryVerify(() => view.contentY > from, 2000, "the wheel scrolled the list");
        tryVerify(() => !view.moving, 5000, "the list came to rest");
        from = view.contentY;
        view.flick(0, -view.maximumFlickVelocity);
        tryVerify(() => !view.moving && view.contentY > from, 10000, "the flick scrolled the list");

        view.positionViewAtIndex(view.count - 1, ListView.End);
        view.forceLayout();
        compare(view.indexAt(0, view.contentY + view.height - 1), view.count - 1, "the jump shows the last row");
        const far = 654321;
        view.positionViewAtIndex(far, ListView.Center);
        view.forceLayout();
        verify(view.itemAtIndex(far) !== null, "the jump shows row " + far);

        view.forceActiveFocus();
        view.currentIndex = 0;
        keyClick(Qt.Key_End);
        compare(view.currentIndex, millionRows - 1, "End moved to the last row");
        keyClick(Qt.Key_Home);
        compare(view.currentIndex, 0, "Home moved to the first row");
    }
}
