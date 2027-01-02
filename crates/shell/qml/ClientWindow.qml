// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A window of the mail client: its menus and its panes. What it shows is its `windowObject`, one of
// the program's model of windows.
//
// The QML compiler does not know the type of an ApplicationWindow, and so compiles no binding that
// goes through the window. The window therefore keeps few of its own, and the panes sit in files
// whose root is an Item, whose bindings are compiled.
//
// The panes are created by an asynchronous Loader, which spreads their creation over several turns
// of the event loop and so shortens the longest turn of opening the window. A ListView created as
// part of an asynchronous creation creates its first delegates asynchronously too, and the Loader
// is ready only once they exist. Rows that arrive after that are created all in one turn.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Kirigami.ApplicationWindow {
    id: window

    required property ZgandaWindow windowObject
    // The folder of the log files, empty when there is none.
    property string logFolder: ""
    // The width in the unit the window takes from its font, which says what fits in it.
    readonly property real widthUnits: window.width / FontUnit.pixels

    // What was announced last.
    readonly property alias lastAnnouncement: announcer.last

    // Has a screen reader say `text`: at once when `assertive`, as a failure is.
    function announce(text: string, assertive: bool): void {
        announcer.announce(text, assertive);
    }

    // Moves the focus to the next or the previous region of the window.
    function nextRegion(): void {
        (panes.item as Panes)?.moveRegion(1);
    }

    function previousRegion(): void {
        (panes.item as Panes)?.moveRegion(-1);
    }

    // Announces where the user is: the region, the mailbox and the row.
    function whereAmI(): void {
        const shown = panes.item as Panes;
        if (shown !== null)
            window.announce(shown.place(), false);
    }

    title: window.windowObject.mailboxes.selectedName === "" ? KI18n.i18n("zganda") : Bidi.isolateName(window.windowObject.mailboxes.selectedName)
    width: Kirigami.Units.gridUnit * 60
    height: Kirigami.Units.gridUnit * 40
    minimumWidth: 320
    minimumHeight: 256
    visible: true
    // A control takes its font from its window, which does not follow the application's by itself.
    font: Kirigami.Theme.defaultFont

    // The close is accepted, so the window hides at once and Qt can end the program after the last
    // one. The window itself goes when its row leaves the model. The panes go first: a ListView
    // still waiting for a delegate warns if the core empties its model under it.
    onClosing: {
        panes.active = false;
        window.windowObject.close();
    }

    menuBar: Controls.MenuBar {
        Controls.Menu {
            title: KI18n.i18n("File")

            Controls.Action {
                text: KI18n.i18n("Quit")
                onTriggered: Qt.quit()
            }
        }
    }

    pageStack.columnView.scrollDuration: Motion.duration(Kirigami.Units.longDuration)
    pageStack.initialPage: Kirigami.Page {
        title: KI18n.i18nc("@title", "Messages")
        padding: 0

        Announcer {
            id: announcer
        }

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            // Above the panes, and before them in the order of Tab.
            NoticeRow {
                id: noticeRow

                objectName: "noticeRow"
                Layout.fillWidth: true
                notices: window.windowObject.notices
                logFolder: window.logFolder
                onDismissed: notice => window.windowObject.dismissNotice(notice)
                onFocusReturnRequested: (panes.item as Panes)?.returnFocus()
                onAnnouncementRequested: (text, assertive) => window.announce(text, assertive)
            }

            // A Loader is a focus scope: it passes on the focus the message list asks for.
            Loader {
                id: panes

                objectName: "panes"
                Layout.fillWidth: true
                Layout.fillHeight: true
                focus: true
                asynchronous: true

                sourceComponent: Component {
                    Panes {
                        windowObject: window.windowObject
                        widthUnits: window.widthUnits
                        notices: noticeRow
                        onAnnouncementRequested: (text, assertive) => window.announce(text, assertive)
                    }
                }
            }
        }
    }
}
