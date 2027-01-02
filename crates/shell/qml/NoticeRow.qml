// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The row above what a window shows: one banner for each thing that failed and belongs to no pane. A
// banner takes its own words alone, so the path of a folder is in a plain label under it.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.zganda.shell

ColumnLayout {
    id: row

    // The notices to show, each the number of one of ZgandaWindow's.
    required property var notices
    // The folder of the log files, empty when there is none.
    required property string logFolder

    // Whether the focus is on a banner, or left one for nothing when its banner went.
    property bool held: false
    readonly property Item focused: row.Window.activeFocusItem

    // The user closed the banner of `notice`.
    signal dismissed(int notice)
    // A banner that had the focus was closed, and the focus has to go somewhere.
    signal focusReturnRequested

    function holds(outer: Item, inner: Item): bool {
        for (let at = inner; at !== null; at = at.parent) {
            if (at === outer)
                return true;
        }
        return false;
    }

    spacing: 0
    onFocusedChanged: {
        const item = row.focused;
        if (item === null)
            return;
        if (row.holds(row, item))
            row.held = true;
        else if (!row.holds(item, row))
            // The focus goes to what is around the row when a banner is hidden, which says
            // nothing about where the user is.
            row.held = false;
    }

    Repeater {
        model: row.notices

        delegate: ColumnLayout {
            id: notice

            required property int modelData

            readonly property string folder: notice.modelData === ZgandaWindow.LogFolderNotOpened ? row.logFolder : ""

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Kirigami.InlineMessage {
                id: banner

                objectName: "notice"
                Layout.fillWidth: true
                type: Kirigami.MessageType.Error
                icon.name: "dialog-error"
                text: Failures.notice(Failures.noticeName(notice.modelData))
                showCloseButton: true
                visible: true
                // Its close button only hides it. It is not closed when it is hidden because what
                // it is in is hidden.
                onVisibleChanged: {
                    if (banner.visible || !notice.visible)
                        return;
                    // The focus first: what is told of the notice may destroy this banner.
                    if (row.held)
                        row.focusReturnRequested();
                    row.dismissed(notice.modelData);
                }
            }

            Controls.Label {
                objectName: "noticePath"
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
                Layout.rightMargin: Kirigami.Units.largeSpacing
                Layout.bottomMargin: Kirigami.Units.smallSpacing
                visible: notice.folder !== ""
                text: Bidi.isolate(notice.folder)
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
            }
        }
    }
}
