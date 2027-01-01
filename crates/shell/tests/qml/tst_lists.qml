// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The lists page over the synthetic source, started with 300 messages: each role reaches the
// delegate, a placeholder becomes a row, Tab from the tree stops on the message list with no row
// current, a page closed while it creates its lists goes without a warning, HTML in a subject is
// shown as its own characters, the keys move the current row and expand and collapse the tree,
// the rows are a whole number of 16 px high, each date lies within the list, the page works
// mirrored, every row is named for assistive technology, each text is aligned to its own direction,
// a row that could not be read and a selected mailbox say so, and the count of a million messages
// is written in the locale's form. Over a million messages the wheel and a flick move the list, a
// jump shows the row it names, and End and Home reach both ends; how long each takes is
// `tst_million.qml`'s to judge, in the release build.
//
// The synthetic rows are computed from their identifiers, which are numbered from 1 in row
// order: message 1 is row 0. Its sender is the second sample, its subject the second, and every
// fourth message is unread, every seventh has attachments, every thirteenth is flagged, and the
// eighth subject is HTML with an image; message 300, the last of the page's list, has the fourth
// subject. The first mailbox is the inbox, at the top of a tree of 121 mailboxes.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Window
import QtTest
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
        id: pageComponent

        ListsPage {
            rows: testCase.messageRows
            width: testCase.width
            height: testCase.height
        }
    }

    Component {
        id: mirroredComponent

        ListsPage {
            rows: testCase.messageRows
            width: testCase.width
            height: testCase.height
            LayoutMirroring.enabled: true
            LayoutMirroring.childrenInherit: true
        }
    }

    Component {
        id: millionComponent

        ListsPage {
            rows: testCase.millionRows
            width: testCase.width
            height: testCase.height
        }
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

    // A page, shown with every row of both lists.
    function createPage(component: Component): ListsPage {
        const page = createTemporaryObject(component, testCase) as ListsPage;
        verify(page !== null, "the page was created");
        tryCompare(messageView(page), "count", messageRows, 5000);
        tryCompare(mailboxView(page), "count", mailboxRows, 5000);
        return page;
    }

    // The list named `name`, once the page has created it: the page creates its lists over
    // several turns of the event loop.
    function createdList(page: ListsPage, name: string): ListView {
        tryVerify(() => page.ready, 5000, "the page created its lists");
        const found = findChild(page, name) as ListView;
        verify(found !== null, name + " was found");
        return found;
    }

    function messageView(page: ListsPage): ListView {
        return createdList(page, "messageView");
    }

    function mailboxView(page: ListsPage): ListView {
        return createdList(page, "mailboxView");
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
        const page = createPage(pageComponent);
        const view = messageView(page);
        const first = loadedMessage(view, 0);
        compare(first.sender, firstSender);
        compare(first.subject, firstSubject);
        verify(!isNaN(first.received.getTime()), "the date is valid");
        compare(label(first, "senderLabel").text, firstSender);
        compare(label(first, "subjectLabel").text, firstSubject);
        compare(label(first, "dateLabel").text, Qt.locale().toString(first.received, Locale.ShortFormat));
        verify(!first.unread && !first.flagged && !first.attachments, "message 1 has no mark");
        verify(!findChild(first, "unreadMark").visible, "no unread mark on message 1");

        const unread = loadedMessage(view, 3);
        verify(unread.unread, "message 4 is unread");
        verify(findChild(unread, "unreadMark").visible, "message 4 shows the unread mark");
        const attached = loadedMessage(view, 6);
        verify(attached.attachments, "message 7 has attachments");
        verify(findChild(attached, "attachmentMark").visible, "message 7 shows the attachment mark");
        const flagged = loadedMessage(view, 12);
        verify(flagged.flagged, "message 13 is flagged");
        verify(findChild(flagged, "flagMark").visible, "message 13 shows the flag mark");

        const tree = mailboxView(page);
        const inbox = mailboxRow(tree, 0);
        compare(inbox.depth, 0);
        verify(inbox.hasChildren && inbox.expanded, "the inbox holds shown mailboxes");
        compare(inbox.role, "inbox");
        verify(inbox.name.length > 0, "the inbox has a name");
        compare(label(inbox, "nameLabel").text, inbox.name);
        compare(mailboxRow(tree, 1).depth, 1);
    }

    // The last row, which nothing has asked for while the page showed its first rows.
    function test_a_placeholder_becomes_a_row(): void {
        const view = messageView(createPage(pageComponent));
        const last = messageRows - 1;
        view.positionViewAtIndex(last, ListView.End);
        view.forceLayout();
        const waiting = view.itemAtIndex(last) as MessageDelegate;
        verify(waiting !== null, "the last row exists at once");
        verify(!waiting.loaded, "the last row is a placeholder before the source answers");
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
        const page = createPage(pageComponent);
        const view = messageView(page);
        compare(view.currentIndex, -1, "no message is current when the page opens");
        const tree = mailboxView(page);
        tree.forceActiveFocus();
        verify(tree.activeFocus, "the mailbox tree has the focus");
        keyClick(Qt.Key_Tab);
        compare(testCase.Window.activeFocusItem, view, "Tab moved the focus to the message list");
        compare(view.currentIndex, -1, "Tab made no message current");
    }

    // A page closed while it still creates its lists goes without a warning.
    function test_a_page_closed_before_it_is_ready(): void {
        // The first page of a process may warn about fonts it loads once; this one does not.
        createPage(pageComponent).destroy();
        failOnWarning(/.*/);
        const page = createTemporaryObject(pageComponent, testCase) as ListsPage;
        verify(page !== null, "the page was created");
        verify(!page.ready, "the page is still creating its lists");
        let gone = false;
        page.Component.destruction.connect(() => {
            gone = true;
        });
        page.destroy();
        tryVerify(() => gone, 1000, "the page is gone");
        // Several frames' time, in which a creation left behind would go on.
        wait(200);
    }

    function test_rich_text_in_a_subject_is_shown_as_characters(): void {
        const view = messageView(createPage(pageComponent));
        const html = loadedMessage(view, 7);
        compare(html.subject, htmlSubject);
        const subject = label(html, "subjectLabel");
        compare(subject.textFormat, Text.PlainText);
        compare(subject.text, htmlSubject);
    }

    function test_home_end_page_keys_move_the_current_row(): void {
        const view = messageView(createPage(pageComponent));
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
        const view = createTemporaryObject(emptyComponent, testCase) as ListView;
        verify(view !== null, "the empty list was created");
        view.forceActiveFocus();
        for (const key of [Qt.Key_Home, Qt.Key_End, Qt.Key_PageUp, Qt.Key_PageDown, Qt.Key_Left, Qt.Key_Right]) {
            keyClick(key);
            compare(view.currentIndex, -1, "key " + key + " moved nothing");
        }
    }

    function test_left_and_right_collapse_and_expand(): void {
        const tree = mailboxView(createPage(pageComponent));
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
        const page = createPage(pageComponent);
        verify(page.messageRowHeight > 0 && page.messageRowHeight % 16 === 0, "message rows are a multiple of 16 px");
        verify(page.mailboxRowHeight > 0 && page.mailboxRowHeight % 16 === 0, "mailbox rows are a multiple of 16 px");
        compare(loadedMessage(messageView(page), 0).height, page.messageRowHeight);
        compare(mailboxRow(mailboxView(page), 0).height, page.mailboxRowHeight);
    }

    // Each row as wide as the list, and its date within the list, in both directions: a row wider
    // than the list would put the date under the scroll bar or past the edge.
    function test_dates_lie_within_the_list(): void {
        for (const component of [pageComponent, mirroredComponent]) {
            const view = messageView(createPage(component));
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
        const page = createPage(mirroredComponent);
        const view = messageView(page);
        const tree = mailboxView(page);
        const row = loadedMessage(view, 0);
        verify(row.width > 0 && row.height > 0, "a message row is shown");
        compare(label(row, "subjectLabel").text, firstSubject);
        verify(tree.mapToItem(page, 0, 0).x > view.mapToItem(page, 0, 0).x, "the tree is on the right");
        const date = label(row, "dateLabel");
        verify(date.mapToItem(row, 0, 0).x + date.width / 2 < row.width / 2, "the date is on the left");
        const child = mailboxRow(tree, 1);
        const name = label(child, "nameLabel");
        const left = name.mapToItem(child, 0, 0).x;
        const right = child.width - left - name.width;
        verify(right > left, "an indented row is indented from the right");
    }

    function test_each_row_is_named_for_assistive_technology(): void {
        const page = createPage(pageComponent);
        const view = messageView(page);
        const tree = mailboxView(page);
        compare(view.Accessible.role, Accessible.List);
        compare(tree.Accessible.role, Accessible.List);
        verify(view.Accessible.name.length > 0 && tree.Accessible.name.length > 0, "both lists are named");
        verify(view.Accessible.name !== tree.Accessible.name, "the lists' names differ");

        const first = loadedMessage(view, 0);
        compare(first.Accessible.role, Accessible.ListItem);
        verify(first.Accessible.name.includes(firstSender), "the name holds the sender");
        verify(first.Accessible.name.includes(firstSubject), "the name holds the subject");
        verify(first.Accessible.description.includes(Qt.locale().toString(first.received, Locale.ShortFormat)), "the description holds the date");
        view.currentIndex = 0;
        verify(first.Accessible.selected, "the current row is selected");
        const unread = loadedMessage(view, 3);
        verify(unread.Accessible.description.includes("Unread"), "the description says unread");
        verify(!unread.Accessible.selected, "another row is not selected");
        verify(loadedMessage(view, 12).Accessible.description.includes("Flagged"), "the description says flagged");
        verify(loadedMessage(view, 6).Accessible.description.includes("attachments"), "the description says attachments");

        // In the tree's order, mailboxes 1, 2, 5, 14 and 41: the fifth row is five deep, a leaf.
        const leaf = mailboxRow(tree, 4);
        verify(!leaf.hasChildren && !leaf.Accessible.expandable, "a mailbox with none under it cannot be expanded");
        const inbox = mailboxRow(tree, 0);
        compare(inbox.Accessible.role, Accessible.ListItem);
        compare(inbox.Accessible.name, inbox.name);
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
        const page = createPage(pageComponent);
        const first = loadedMessage(messageView(page), 0);
        compare(label(first, "senderLabel").effectiveHorizontalAlignment, Text.AlignRight, "an Arabic sender is on the right");
        compare(label(first, "subjectLabel").effectiveHorizontalAlignment, Text.AlignRight, "an Arabic subject is on the right");
        const latin = loadedMessage(messageView(page), 8);
        compare(label(latin, "subjectLabel").effectiveHorizontalAlignment, Text.AlignLeft, "a Latin subject is on the left");

        const tree = mailboxView(page);
        let hebrew = -1;
        for (let row = 0; row < tree.count && hebrew < 0; ++row) {
            if (mailboxRow(tree, row).name === "ארכיון")
                hebrew = row;
        }
        verify(hebrew >= 0, "a mailbox has a Hebrew name");
        compare(label(mailboxRow(tree, hebrew), "nameLabel").effectiveHorizontalAlignment, Text.AlignRight, "a Hebrew name is on the right");

        const mirrored = createPage(mirroredComponent);
        const mirroredView = messageView(mirrored);
        compare(label(loadedMessage(mirroredView, 0), "subjectLabel").effectiveHorizontalAlignment, Text.AlignRight, "an Arabic subject stays on the right");
        const english = loadedMessage(mirroredView, 7);
        compare(english.sender, "Alex Morgan");
        compare(label(english, "senderLabel").effectiveHorizontalAlignment, Text.AlignLeft, "a Latin sender is on the left of a mirrored page");
    }

    // Over a million rows the wheel and a flick move the list, a jump shows the row it names, and
    // End and Home reach the last and the first row.
    function test_a_million_rows_scroll_and_jump(): void {
        const page = createTemporaryObject(millionComponent, testCase) as ListsPage;
        verify(page !== null, "the page was created");
        const view = messageView(page);
        compare(view.count, millionRows);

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

    function test_the_count_is_written_in_the_locale_s_form(): void {
        const page = createTemporaryObject(millionComponent, testCase) as ListsPage;
        verify(page !== null, "the page was created");
        compare(messageView(page).count, millionRows);
        const count = findChild(page, "countLabel") as Text;
        verify(count !== null, "the count's label was found");
        const written = Qt.locale().toString(millionRows, "f", 0);
        tryVerify(() => count.text.includes(written), 5000, "the label shows " + written + ", not " + count.text);
    }
}
