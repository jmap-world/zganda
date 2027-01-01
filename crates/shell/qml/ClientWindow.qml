// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A window of the mail client: the mailbox tree in a column, and beside it the messages of the
// selected mailbox. What it shows is its `windowObject`, one of the program's model of windows.
//
// The QML compiler does not know the type of an ApplicationWindow, and so compiles no binding that
// goes through the window. The window therefore keeps few of its own, and each list sits in an
// Item, whose bindings are compiled.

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

    title: KI18n.i18n("zganda")
    width: Kirigami.Units.gridUnit * 60
    height: Kirigami.Units.gridUnit * 40
    visible: true

    // The close is accepted, so the window hides at once and Qt can end the program after the last
    // one. The window itself goes when its row leaves the model.
    onClosing: window.windowObject.close()

    menuBar: Controls.MenuBar {
        Controls.Menu {
            title: KI18n.i18n("File")

            Controls.Action {
                text: KI18n.i18n("Quit")
                onTriggered: Qt.quit()
            }
        }
    }

    pageStack.initialPage: Kirigami.Page {
        title: KI18n.i18nc("@title", "Messages")
        padding: 0

        RowLayout {
            anchors.fill: parent
            spacing: 0

            MailboxPane {
                mailboxes: window.windowObject.mailboxes
                Layout.fillHeight: true
                Layout.preferredWidth: Kirigami.Units.gridUnit * 14
            }

            Kirigami.Separator {
                Layout.fillHeight: true
            }

            MessagePane {
                messages: window.windowObject.messages
                focus: true
                Layout.fillWidth: true
                Layout.fillHeight: true
            }
        }
    }

    // The row heights below are rounded up to a multiple of 16 px. The scene graph places items
    // with 32-bit floats, and a row whose height is a multiple of 16 is drawn exactly in place to
    // 2^28 pixels of content, millions of rows deep. The grid unit follows the font, so neither
    // height is written in pixels.

    component MailboxPane: FocusScope {
        id: mailboxPane

        required property MailboxTreeModel mailboxes

        // One line of text.
        readonly property int rowUnits: 2
        readonly property int rowHeight: Math.ceil(Kirigami.Units.gridUnit * mailboxPane.rowUnits / 16) * 16

        Controls.ScrollView {
            anchors.fill: parent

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
                Accessible.name: KI18n.i18nc("@info:accessible", "Mailboxes")
                Keys.onPressed: event => {
                    event.accepted = mailboxKeys.handle(event);
                }

                ListKeys {
                    id: mailboxKeys

                    view: mailboxView
                    tree: true
                }

                delegate: MailboxDelegate {
                    id: mailboxRow

                    width: mailboxView.width
                    height: mailboxPane.rowHeight
                    onToggleRequested: {
                        if (mailboxRow.expanded)
                            mailboxPane.mailboxes.collapse(mailboxRow.index);
                        else
                            mailboxPane.mailboxes.expand(mailboxRow.index);
                    }
                }
            }
        }
    }

    component MessagePane: FocusScope {
        id: messagePane

        required property MessageListModel messages

        // Two lines of text.
        readonly property int rowUnits: 3
        readonly property int rowHeight: Math.ceil(Kirigami.Units.gridUnit * messagePane.rowUnits / 16) * 16

        Controls.ScrollView {
            anchors.fill: parent
            focus: true

            ListView {
                id: messageView

                objectName: "messageView"
                model: messagePane.messages
                // A ListView whose model has rows when it is created makes its first row current,
                // and the current row takes the focus within the view. The message list opens with
                // no current row, so that Tab stops on the list itself and the first key that
                // moves picks the row.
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
    }
}
