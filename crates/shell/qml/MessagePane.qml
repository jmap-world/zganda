// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The messages of a window's selected mailbox.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.ki18n
import org.zganda.shell

FocusScope {
    id: messagePane

    required property ZgandaWindow windowObject

    readonly property MessageListModel messages: messagePane.windowObject.messages

    readonly property bool failed: messagePane.windowObject.messagesFailure !== ZgandaWindow.NoFailure

    // The height of a row. The pane asks for it before the view makes a row: the first use of
    // RowMetrics creates it and lays out its sample, and inside the binding of a row's height that
    // would set off the same binding again.
    readonly property int rowHeight: RowMetrics.rowHeight(2)
    // The name of the region that the pane is.
    readonly property string region: KI18n.i18nc("@info:accessible", "Messages")
    // How many messages the list holds, and the row of the current one, or -1.
    readonly property alias count: messageView.count
    readonly property alias currentRow: messageView.currentIndex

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
            Accessible.name: messagePane.region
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

    // Over the rows, and whatever the current one is: a list may have the focus and no current row.
    FocusFrame {
        objectName: "listFocus"
        anchors.fill: parent
        shown: messageView.activeFocus
    }

    // Over the list, which is empty when this shows anything but a failure.
    PaneState {
        id: messageState

        anchors.fill: parent
        focus: messagePane.failed
        region: messagePane.region
        codeName: messagePane.windowObject.messagesCode
        mendable: messagePane.windowObject.messagesMendable
        emptyText: KI18n.i18nc("@info", "No messages")
        loadingText: KI18n.i18nc("@info", "Loading messages")
        loading: messagePane.messages.loading && messageView.count === 0
        empty: !messagePane.messages.loading && messageView.count === 0
        onReconnectRequested: messagePane.windowObject.reconnect()
    }
}
