// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The messages of a window's selected mailbox.
//
// The row height is rounded up to a multiple of 16 px. The scene graph places items with 32-bit
// floats, and a row whose height is a multiple of 16 is drawn exactly in place to 2^28 pixels of
// content, millions of rows deep.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

FocusScope {
    id: messagePane

    required property ZgandaWindow windowObject

    readonly property MessageListModel messages: messagePane.windowObject.messages

    readonly property bool failed: messagePane.windowObject.messagesFailure !== ZgandaWindow.NoFailure

    // Two lines of text.
    readonly property int rowUnits: 3
    readonly property int rowHeight: Math.ceil(Kirigami.Units.gridUnit * messagePane.rowUnits / 16) * 16

    // The focus of the pane goes to what it shows, so to the failure when the list fails under it,
    // and back to the list when it recovers.
    Controls.ScrollView {
        anchors.fill: parent
        focus: !messagePane.failed
        visible: !messagePane.failed
        enabled: visible

        ListView {
            id: messageView

            objectName: "messageView"
            model: messagePane.messages
            // A ListView whose model has rows when it is created makes its first row current,
            // and the current row takes the focus within the view. The message list opens with
            // no current row, so that Tab stops on the list itself and the first key that
            // moves picks the row. A click or a key replaces this first value for good.
            currentIndex: -1
            reuseItems: true
            clip: true
            focus: true
            activeFocusOnTab: true
            Accessible.role: Accessible.List
            Accessible.name: KI18n.i18nc("@info:accessible", "Messages")
            Keys.onPressed: event => {
                event.accepted = messageKeys.handle(event);
            }

            // A reset, as for another mailbox, puts other messages at the same rows. The view
            // keeps its current index across one and scrolls back to it, so the index is
            // cleared while the old rows are still there: the view then ends at its top,
            // whatever order the model's signals reach it and this handler in.
            Connections {
                target: messagePane.messages

                function onModelAboutToBeReset(): void {
                    messageView.currentIndex = -1;
                }

                // An attachment to a view empties the list in a reset.
                function onModelReset(): void {
                    messageState.restartWait();
                }
            }

            ListKeys {
                id: messageKeys

                view: messageView
            }

            delegate: MessageDelegate {
                width: messageView.width
                height: messagePane.rowHeight
            }
        }
    }

    // Over the list, which is empty when this shows anything but a failure.
    PaneState {
        id: messageState

        anchors.fill: parent
        focus: messagePane.failed
        codeName: messagePane.windowObject.messagesCode
        mendable: messagePane.windowObject.messagesMendable
        emptyText: KI18n.i18nc("@info", "No messages")
        loadingText: KI18n.i18nc("@info", "Loading messages")
        loading: messagePane.messages.loading && messageView.count === 0
        empty: !messagePane.messages.loading && messageView.count === 0
        onReconnectRequested: messagePane.windowObject.reconnect()
    }
}
