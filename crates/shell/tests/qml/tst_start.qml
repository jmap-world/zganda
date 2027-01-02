// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The window shown before there is mail to show: while the program starts, and when it could not.

import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami
import org.zganda.shell

TestCase {
    id: testCase

    name: "Start"
    when: windowShown

    Component {
        id: sessionComponent

        TestSession {}
    }

    Component {
        id: failedComponent

        StartFailed {}
    }

    Component {
        id: programComponent

        Main {}
    }

    Component {
        id: windowComponent

        StartWindow {}
    }

    Component {
        id: spyComponent

        SignalSpy {}
    }

    // The first window of a process may warn about the fonts and icon themes it loads once. This one
    // does, so that the tests fail on any warning of their own.
    function initTestCase(): void {
        failOnWarning(/Binding loop/);
        const window = windowComponent.createObject(testCase, {
            "starting": true
        }) as StartWindow;
        activate(window);
        window.destroy();
        wait(0);
    }

    function init(): void {
        failOnWarning(/.?/);
    }

    // What an item that has words says, whatever its type.
    function textOf(item: var): string {
        return item?.text ?? "";
    }

    function createSession(): TestSession {
        return createTemporaryObject(sessionComponent, testCase) as TestSession;
    }

    // The window of a program that could not start for the reason `code`.
    function failedWindow(session: TestSession, code: int): StartWindow {
        session.startFailed(code);
        const program = createTemporaryObject(failedComponent, testCase) as StartFailed;
        verify(program !== null, "the program was created");
        activate(program.window);
        return program.window;
    }

    function activate(window: StartWindow): void {
        // The wait is for the next frame, which a window already drawn would not make unasked.
        window.update();
        verify(waitForRendering(window.contentItem, 10000), "the window is drawn");
        window.requestActivate();
        tryCompare(window, "active", true, 10000);
    }

    function failureOf(window: StartWindow): Kirigami.PlaceholderMessage {
        const failure = findChild(window, "startFailure") as Kirigami.PlaceholderMessage;
        verify(failure !== null, "the window says why");
        return failure;
    }

    function buttonOf(window: StartWindow, name: string): Controls.Button {
        const button = findChild(window, name) as Controls.Button;
        verify(button !== null, "the window has its button " + name);
        return button;
    }

    function test_each_start_failure_shows_words_code_and_actions_data(): var {
        return [
            {
                "tag": "data",
                "code": ZgandaRoot.Data,
                "heading": "zganda could not read its data.",
                "details": "[DataUnreadable]",
                "log": true
            },
            {
                "tag": "already running",
                "code": ZgandaRoot.AlreadyRunning,
                "heading": "zganda is already running.",
                "details": "Switch to the window that is open. [AlreadyRunning]",
                "log": false
            },
            {
                "tag": "too new",
                "code": ZgandaRoot.TooNew,
                "heading": "This data was written by a newer version of zganda.",
                "details": "Install that version. [DataTooNew]",
                "log": false
            },
            {
                "tag": "not usable",
                "code": ZgandaRoot.NotUsable,
                "heading": "zganda cannot use the data it found.",
                "details": "[DataNotUsable]",
                "log": true
            },
            {
                "tag": "no data directory",
                "code": ZgandaRoot.NoDataDirectory,
                "heading": "zganda found no place to keep its data.",
                "details": "[NoDataDirectory]",
                "log": false
            },
            {
                "tag": "thread",
                "code": ZgandaRoot.Thread,
                "heading": "zganda could not start.",
                "details": "[NoThread]",
                "log": true
            }
        ];
    }

    function test_each_start_failure_shows_words_code_and_actions(data: var): void {
        const window = failedWindow(createSession(), data.code);
        const failure = failureOf(window);
        compare(failure.visible, true);
        compare(failure.text, data.heading);
        compare(failure.explanation, data.details);
        compare(failure.icon.name, "dialog-error");
        const openLog = buttonOf(window, "openLogFolderButton");
        compare(openLog.visible, data.log);
        compare(openLog.text, "Open Log Folder");
        const quit = buttonOf(window, "quitButton");
        compare(quit.visible, true);
        compare(quit.text, "Quit");
    }

    // The window is made before it is shown, and what is said before then reaches nobody.
    function test_a_failure_is_announced_once_the_window_is_shown(): void {
        createSession().startFailed(ZgandaRoot.TooNew);
        const window = createTemporaryObject(windowComponent, testCase, {
            "code": ZgandaRoot.TooNew,
            "codeName": "DataTooNew"
        }) as StartWindow;
        compare(window.lastAnnouncement, "");
        const spy = createTemporaryObject(spyComponent, testCase, {
            "target": window,
            "signalName": "lastAnnouncementChanged"
        }) as SignalSpy;
        activate(window);
        tryCompare(window, "lastAnnouncement", "This data was written by a newer version of zganda.", 5000);
        compare(findChild(window, "announcer")["lastAssertive"], true);
        compare(spy.count, 1);
    }

    function test_no_log_folder_is_offered_where_there_is_none(): void {
        const window = createTemporaryObject(windowComponent, testCase, {
            "code": ZgandaRoot.Data,
            "codeName": "DataUnreadable",
            "hasLogFolder": false
        }) as StartWindow;
        activate(window);
        compare(buttonOf(window, "openLogFolderButton").visible, false);
        compare(buttonOf(window, "quitButton").activeFocus, true);
        const bar = findChild(window, "startMenuBar") as Controls.MenuBar;
        compare(bar.count, 1);
        compare(bar.menuAt(0).title, "File");
    }

    function test_the_menus_hold_quit_and_open_log_folder(): void {
        const window = failedWindow(createSession(), ZgandaRoot.NotUsable);
        const bar = findChild(window, "startMenuBar") as Controls.MenuBar;
        compare(bar.count, 2);
        compare(bar.menuAt(0).title, "File");
        compare((bar.menuAt(0).itemAt(0) as Controls.MenuItem).text, "Quit");
        compare(bar.menuAt(1).title, "Help");
        compare((bar.menuAt(1).itemAt(0) as Controls.MenuItem).text, "Open Log Folder");
    }

    function test_focus_starts_on_the_first_action_data(): var {
        return [
            {
                "tag": "two actions",
                "code": ZgandaRoot.NotUsable,
                "first": "openLogFolderButton"
            },
            {
                "tag": "one action",
                "code": ZgandaRoot.AlreadyRunning,
                "first": "quitButton"
            }
        ];
    }

    function test_focus_starts_on_the_first_action(data: var): void {
        const window = failedWindow(createSession(), data.code);
        compare(buttonOf(window, data.first).activeFocus, true);
        // Quit is the second action, or the only one.
        keyClick(Qt.Key_Tab);
        compare(buttonOf(window, "quitButton").activeFocus, true);
    }

    function test_quit_asks_to_quit(): void {
        const window = createTemporaryObject(windowComponent, testCase, {
            "code": ZgandaRoot.AlreadyRunning,
            "codeName": "AlreadyRunning"
        }) as StartWindow;
        activate(window);
        const spy = createTemporaryObject(spyComponent, testCase, {
            "target": window,
            "signalName": "quitRequested"
        }) as SignalSpy;
        keyClick(Qt.Key_Space);
        compare(spy.count, 1);
    }

    function test_starting_shows_progress(): void {
        const window = createTemporaryObject(windowComponent, testCase, {
            "starting": true
        }) as StartWindow;
        activate(window);
        const starting = findChild(window, "starting") as Kirigami.LoadingPlaceholder;
        verify(starting !== null, "the window says that the program starts");
        compare(starting.visible, true);
        compare(starting.text, "Starting");
        compare(starting.progressBar.visible, true);
        compare(starting.progressBar.indeterminate, true);
        compare(starting.progressBar.Accessible.name, "Starting");
        compare(findChild(window, "startFailure"), null);
        compare(findChild(window, "phaseMessage")["visible"], false);
    }

    function test_a_failed_request_shows_the_same_window(): void {
        const session = createSession();
        ignoreWarning(/code=DataUnreadable/);
        session.startWithAFailedRequest();
        const program = createTemporaryObject(programComponent, testCase) as Main;
        verify(program !== null, "the program was created");
        tryCompare(program.root, "failureCode", ZgandaRoot.Data, 10000);
        const window = program.startWindow;
        compare(window.visible, true);
        activate(window);
        const failure = failureOf(window);
        compare(failure.text, "zganda could not read its data.");
        compare(failure.explanation, "[DataUnreadable]");
        compare(findChild(window, "starting")["visible"], false);
        compare(buttonOf(window, "openLogFolderButton").activeFocus, true);
        compare(program.windows.count, 0, "no window of mail exists");
        keyClick(Qt.Key_Space);
        const opened = [];
        tryVerify(() => opened.push(...session.takeOpenedFolders()) > 0);
        compare(opened, [program.root.logFolder]);
    }

    function test_open_log_folder_opens_the_folder_and_does_nothing_else(): void {
        const session = createSession();
        session.startFailed(ZgandaRoot.NotUsable);
        const program = createTemporaryObject(failedComponent, testCase) as StartFailed;
        const window = program.window;
        activate(window);
        verify(/\/log$/.test(program.failure.logFolder), "the folder is the log's");
        const spy = createTemporaryObject(spyComponent, testCase, {
            "target": window,
            "signalName": "quitRequested"
        }) as SignalSpy;
        compare(session.takeOpenedFolders(), []);
        mouseClick(buttonOf(window, "openLogFolderButton"));
        compare(session.takeOpenedFolders(), [program.failure.logFolder]);
        compare(spy.count, 0);
        compare(window.visible, true);
        compare(failureOf(window).explanation, "[DataNotUsable]");
    }

    function test_a_refused_log_folder_shows_a_banner_data(): var {
        return [
            {
                "tag": "could not start, by key",
                "request": false,
                "pointer": false
            },
            {
                "tag": "could not start, by pointer",
                "request": false,
                "pointer": true
            },
            {
                "tag": "a failed request, by key",
                "request": true,
                "pointer": false
            },
            {
                "tag": "a failed request, by pointer",
                "request": true,
                "pointer": true
            }
        ];
    }

    function test_a_refused_log_folder_shows_a_banner(data: var): void {
        const session = createSession();
        let window = null;
        let folder = "";
        if (data.request) {
            ignoreWarning(/code=DataUnreadable/);
            session.startWithAFailedRequest();
            const program = createTemporaryObject(programComponent, testCase) as Main;
            tryCompare(program.root, "failureCode", ZgandaRoot.Data, 10000);
            window = program.startWindow;
            folder = program.root.logFolder;
            activate(window);
        } else {
            session.startFailed(ZgandaRoot.NotUsable);
            const program = createTemporaryObject(failedComponent, testCase) as StartFailed;
            window = program.window;
            folder = program.failure.logFolder;
            activate(window);
        }
        const openLog = buttonOf(window, "openLogFolderButton");
        const press = () => {
            if (data.pointer) {
                mouseClick(openLog);
            } else {
                openLog.forceActiveFocus(Qt.TabFocusReason);
                keyClick(Qt.Key_Space);
            }
        };
        const row = findChild(window, "noticeRow") as NoticeRow;
        verify(row !== null, "the window has its row of notices");
        compare(findChild(row, "notice"), null);

        session.refuseFolders(true);
        ignoreWarning(/code=OpenRefused/);
        press();
        tryVerify(() => findChild(row, "notice") !== null, 5000, "the banner shows");
        const banner = findChild(row, "notice") as Kirigami.InlineMessage;
        compare(banner.visible, true);
        compare(banner.text, "The log folder could not be opened. [OpenRefused]");
        compare(banner.type, Kirigami.MessageType.Error);
        compare(banner.icon.name, "dialog-error");
        compare(window.lastAnnouncement, "The log folder could not be opened.");
        compare(findChild(window, "announcer")["lastAssertive"], true);
        const path = findChild(row, "noticePath") as Controls.Label;
        compare(path.text, Bidi.isolate(folder));
        compare(path.textFormat, Text.PlainText);
        compare(path.visible, true);

        // Closing it gives the focus back to the button.
        waitForRendering(window.contentItem);
        if (data.pointer) {
            tryVerify(() => banner.height > 0);
            // The close button is at the trailing end.
            mouseClick(banner, banner.width - Kirigami.Units.gridUnit, banner.height / 2);
        } else {
            keyClick(Qt.Key_Backtab);
            compare(testCase.textOf(window.activeFocusItem), "Close");
            keyClick(Qt.Key_Space);
        }
        tryVerify(() => findChild(row, "notice") === null, 5000, "the banner is gone");
        tryCompare(openLog, "activeFocus", true, 5000);

        // A later opening that succeeds takes it away.
        ignoreWarning(/code=OpenRefused/);
        press();
        tryVerify(() => findChild(row, "notice") !== null, 5000, "the banner shows again");
        session.refuseFolders(false);
        press();
        tryVerify(() => findChild(row, "notice") === null, 5000, "the folder opened");
    }

    // The names come from the program's own list of codes, so that a new one has words or fails here.
    function test_every_code_of_a_pane_and_a_notice_has_words(): void {
        const session = createSession();
        const panes = [...session.viewCodeNames()];
        const notices = [...session.noticeCodeNames()];
        verify(panes.length > 0 && notices.length > 0, "there are codes");
        // The codes that leave the user nothing to do. Every other has a hint.
        const plain = ["ListUnreadable", "Closing", "OpenRefused"];
        for (const name of [...panes, ...notices]) {
            verify(Failures.heading(name) !== "", name + " has a heading");
            compare(Failures.hint(name) !== "", !plain.includes(name), name + " has the hint it needs");
        }
        for (let notice = 0; notice < notices.length; ++notice)
            compare(Failures.noticeName(notice), notices[notice]);
    }

    function test_an_isolated_text_is_wrapped_in_the_isolates(): void {
        compare(Bidi.isolate("/home/پرونده/log"), "\u2068/home/پرونده/log\u2069");
        compare(Bidi.isolate(""), "\u2068\u2069");
    }

    function test_an_isolated_text_cannot_break_out_data(): var {
        const rows = [];
        for (const code of [0x2066, 0x2067, 0x2068, 0x2069, 0x202A, 0x202B, 0x202C, 0x202D, 0x202E])
            rows.push({
                "tag": "U+" + code.toString(16).toUpperCase(),
                "code": code
            });
        return rows;
    }

    function test_an_isolated_text_cannot_break_out(data: var): void {
        const inside = String.fromCharCode(data.code);
        compare(Bidi.isolate("/home/a" + inside + "b/log" + inside), "\u2068/home/ab/log\u2069");
    }

    // The characters beside those ranges are part of a text.
    function test_an_isolated_text_keeps_its_other_characters(): void {
        const text = "a\u2065b\u206Ac\u2029d\u200Fe";
        compare(Bidi.isolate(text), "\u2068" + text + "\u2069");
    }
}
