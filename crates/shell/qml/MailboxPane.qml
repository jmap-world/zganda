// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The mailboxes of a window, as a tree.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.ki18n
import org.zganda.shell

FocusScope {
    id: mailboxPane

    required property ZgandaWindow windowObject

    readonly property MailboxTreeModel mailboxes: mailboxPane.windowObject.mailboxes

    // The user chose a mailbox, which may be the one that is open.
    signal chosen

    function choose(row: int): void {
        mailboxPane.windowObject.selectMailbox(row);
        mailboxPane.chosen();
    }

    readonly property bool failed: mailboxPane.windowObject.mailboxesFailure !== ZgandaWindow.NoFailure

    // The height of a row. The pane asks for it before the view makes a row: the first use of
    // RowMetrics creates it and lays out its sample, and inside the binding of a row's height that
    // would set off the same binding again.
    readonly property int rowHeight: RowMetrics.rowHeight(1)
    // The name of the region that the pane is.
    readonly property string region: KI18n.i18nc("@info:accessible", "Mailboxes")

    // The focus of the pane goes to what it shows, so to the failure when the tree fails under it,
    // and back to the tree when it recovers.
    Controls.ScrollView {
        anchors.fill: parent
        focus: !mailboxPane.failed
        visible: !mailboxPane.failed
        // An item that is only invisible keeps the keyboard focus and acts on keys.
        enabled: visible

        ListView {
            id: mailboxView

            objectName: "mailboxView"
            model: mailboxPane.mailboxes
            // A reused delegate loses its place in the accessibility tree until the view lays
            // it out again, and a collapse or expansion lays out only the rows after the
            // change; the tree is small, so its rows are not reused.
            reuseItems: false
            clip: true
            focus: true
            activeFocusOnTab: true
            Accessible.role: Accessible.List
            Accessible.name: mailboxPane.region
            Keys.onPressed: event => {
                event.accepted = mailboxKeys.handle(event);
            }

            ListKeys {
                id: mailboxKeys

                view: mailboxView
                tree: true
                onActivated: row => mailboxPane.choose(row)
            }

            delegate: MailboxDelegate {
                id: mailboxRow

                width: mailboxView.width
                height: mailboxPane.rowHeight
                onSelectRequested: mailboxPane.choose(mailboxRow.index)
                onToggleRequested: {
                    if (mailboxRow.expanded)
                        mailboxPane.mailboxes.collapse(mailboxRow.index);
                    else
                        mailboxPane.mailboxes.expand(mailboxRow.index);
                }
            }
        }
    }

    // Over the rows, and whatever the current one is: a list may have the focus and no current row.
    FocusFrame {
        objectName: "listFocus"
        anchors.fill: parent
        shown: mailboxView.activeFocus
    }

    // An attachment to a view empties the tree in a reset.
    Connections {
        target: mailboxPane.mailboxes

        function onModelReset(): void {
            mailboxState.restartWait();
        }
    }

    PaneState {
        id: mailboxState

        anchors.fill: parent
        focus: mailboxPane.failed
        region: mailboxPane.region
        codeName: mailboxPane.windowObject.mailboxesCode
        mendable: mailboxPane.windowObject.mailboxesMendable
        emptyText: KI18n.i18nc("@info", "No mailboxes")
        loadingText: KI18n.i18nc("@info", "Loading mailboxes")
        loading: mailboxPane.mailboxes.loading && mailboxView.count === 0
        empty: !mailboxPane.mailboxes.loading && mailboxView.count === 0
        onReconnectRequested: mailboxPane.windowObject.reconnect()
    }
}
