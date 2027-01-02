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

    title: KI18n.i18n("zganda")
    width: Kirigami.Units.gridUnit * 60
    height: Kirigami.Units.gridUnit * 40
    visible: true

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

    pageStack.initialPage: Kirigami.Page {
        title: KI18n.i18nc("@title", "Messages")
        padding: 0

        // A Loader is a focus scope: it passes on the focus the message list asks for.
        Loader {
            id: panes

            objectName: "panes"
            anchors.fill: parent
            focus: true
            asynchronous: true

            sourceComponent: Component {
                RowLayout {
                    spacing: 0

                    MailboxPane {
                        windowObject: window.windowObject
                        Layout.fillHeight: true
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 14
                    }

                    Kirigami.Separator {
                        Layout.fillHeight: true
                    }

                    MessagePane {
                        windowObject: window.windowObject
                        focus: true
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                    }
                }
            }
        }
    }

    // The row heights below are rounded up to a multiple of 16 px. The scene graph places items
    // with 32-bit floats, and a row whose height is a multiple of 16 is drawn exactly in place to
    // 2^28 pixels of content, millions of rows deep. The grid unit follows the font, so neither
    // height is written in pixels.

    // What a pane whose view failed shows in place of its rows.
    component FailureMessage: Item {
        id: failed

        // One of ZgandaWindow's failures.
        required property int failure

        readonly property string heading: {
            switch (failed.failure) {
            case ZgandaWindow.TooManyRows:
                return KI18n.i18nc("@info", "Too long to show");
            case ZgandaWindow.TooManyHeld:
            case ZgandaWindow.TooManyViews:
                return KI18n.i18nc("@info", "Too many lists are open");
            case ZgandaWindow.Store:
                return KI18n.i18nc("@info", "Could not read this list");
            case ZgandaWindow.Closing:
                return KI18n.i18nc("@info", "zganda is closing");
            default:
                return "";
            }
        }
        readonly property string details: {
            switch (failed.failure) {
            case ZgandaWindow.TooManyRows:
                return KI18n.i18nc("@info", "This list holds more rows than zganda can show.");
            case ZgandaWindow.TooManyHeld:
            case ZgandaWindow.TooManyViews:
                return KI18n.i18nc("@info", "Close a window and try again.");
            default:
                return "";
            }
        }

        visible: failed.failure !== ZgandaWindow.NoFailure

        Kirigami.PlaceholderMessage {
            objectName: "failureMessage"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.largeSpacing * 4
            text: failed.heading
            explanation: failed.details
        }
    }

    component MailboxPane: FocusScope {
        id: mailboxPane

        required property ZgandaWindow windowObject

        readonly property MailboxTreeModel mailboxes: mailboxPane.windowObject.mailboxes

        // One line of text.
        readonly property int rowUnits: 2
        readonly property int rowHeight: Math.ceil(Kirigami.Units.gridUnit * mailboxPane.rowUnits / 16) * 16

        FailureMessage {
            objectName: "mailboxesFailure"
            anchors.fill: parent
            failure: mailboxPane.windowObject.mailboxesFailure
        }

        Controls.ScrollView {
            anchors.fill: parent
            visible: mailboxPane.windowObject.mailboxesFailure === ZgandaWindow.NoFailure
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
                Accessible.name: KI18n.i18nc("@info:accessible", "Mailboxes")
                Keys.onPressed: event => {
                    event.accepted = mailboxKeys.handle(event);
                }

                ListKeys {
                    id: mailboxKeys

                    view: mailboxView
                    tree: true
                    onActivated: row => mailboxPane.windowObject.selectMailbox(row)
                }

                delegate: MailboxDelegate {
                    id: mailboxRow

                    width: mailboxView.width
                    height: mailboxPane.rowHeight
                    onSelectRequested: mailboxPane.windowObject.selectMailbox(mailboxRow.index)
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

        required property ZgandaWindow windowObject

        readonly property MessageListModel messages: messagePane.windowObject.messages

        // Two lines of text.
        readonly property int rowUnits: 3
        readonly property int rowHeight: Math.ceil(Kirigami.Units.gridUnit * messagePane.rowUnits / 16) * 16

        FailureMessage {
            objectName: "messagesFailure"
            anchors.fill: parent
            failure: messagePane.windowObject.messagesFailure
        }

        Controls.ScrollView {
            anchors.fill: parent
            focus: true
            visible: messagePane.windowObject.messagesFailure === ZgandaWindow.NoFailure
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
