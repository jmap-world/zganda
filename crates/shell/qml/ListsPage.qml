// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// The lists of the synthetic source: the mailbox tree in a column, the message list beside it,
// and above the list the subject of the record and the number of messages. The page carries no
// design; it exists to show and measure the item models.
//
// The views and their objects come from `SyntheticViews`, which the page creates and starts with
// `rows` messages, so that a test can start it smaller than the window does.
//
// The lists are created by an asynchronous Loader, which spreads their creation over several
// turns of the event loop, so that opening the page never holds the loop for longer than a frame.
// A ListView created as part of an asynchronous creation creates its first delegates
// asynchronously too, and the Loader is ready only once they exist. The source is started when
// the page completes, before the Loader begins, so the lists hold their rows from the start and
// their first rows are part of that creation; rows that arrive later would be created all in one
// turn.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Kirigami.Page {
    id: page

    required property int rows

    // How many grid units high a message row is: two lines of text.
    readonly property int messageRowUnits: 3
    // How many grid units high a mailbox row is: one line of text.
    readonly property int mailboxRowUnits: 2
    // The row heights, rounded up to a multiple of 16 px. The scene graph places items with 32-bit
    // floats, and a row whose height is a multiple of 16 is drawn exactly in place to 2^28 pixels
    // of content, millions of rows deep. The grid unit follows the font, so neither height is
    // written in pixels. tst_measure checks the row edges at the end of a million rows at scale
    // factors 1, 1.5 and 2, and passed on macOS and Linux in the runs that wrote
    // benchmarks/2026-12-18-cc5f08e-*-lists-scale-*.json.
    readonly property int messageRowHeight: Math.ceil(Kirigami.Units.gridUnit * page.messageRowUnits / 16) * 16
    readonly property int mailboxRowHeight: Math.ceil(Kirigami.Units.gridUnit * page.mailboxRowUnits / 16) * 16

    // The mailboxes the source holds: some hundreds, a size a mailbox tree has.
    readonly property int mailboxes: 300

    // Whether the lists and their first rows have been created.
    readonly property bool ready: content.status === Loader.Ready

    title: KI18n.i18nc("@title", "Messages")
    padding: 0

    Component.onCompleted: views.start(page.rows, page.mailboxes)

    SyntheticViews {
        id: views

        objectName: "views"
    }

    // A Loader is a focus scope: it passes on the focus the message list asks for.
    Loader {
        id: content

        anchors.fill: parent
        focus: true
        asynchronous: true

        sourceComponent: Component {
            RowLayout {
                spacing: 0

                Controls.ScrollView {
                    Layout.fillHeight: true
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 14

                    ListView {
                        id: mailboxView

                        objectName: "mailboxView"
                        model: views.mailboxes
                        // A reused delegate loses its place in the accessibility tree until the
                        // view lays it out again, and a collapse or expansion lays out only the
                        // rows after the change; the tree is small, so its rows are not reused.
                        reuseItems: false
                        clip: true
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
                            height: page.mailboxRowHeight
                            onToggleRequested: {
                                if (mailboxRow.expanded)
                                    views.mailboxes.collapse(mailboxRow.index);
                                else
                                    views.mailboxes.expand(mailboxRow.index);
                            }
                        }
                    }
                }

                Kirigami.Separator {
                    Layout.fillHeight: true
                }

                ColumnLayout {
                    spacing: 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    RowLayout {
                        spacing: Kirigami.Units.largeSpacing
                        Layout.margins: Kirigami.Units.smallSpacing
                        Layout.fillWidth: true

                        // The desktop style's Label aligns to the left; a subject is aligned to the
                        // direction of its own text instead.
                        Controls.Label {
                            objectName: "recordLabel"
                            horizontalAlignment: undefined
                            text: views.record.present ? views.record.subject : ""
                            textFormat: Text.PlainText
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }

                        // The count is a 64-bit integer, which reaches KI18n as a double and is written
                        // with an exponent, as "1e+06"; so it is handed over already written in the
                        // locale's form.
                        Controls.Label {
                            objectName: "countLabel"
                            text: KI18n.i18n("Messages: %1", Qt.locale().toString(views.count.count, "f", 0))
                        }
                    }

                    Kirigami.Separator {
                        Layout.fillWidth: true
                    }

                    Controls.ScrollView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true

                        ListView {
                            id: messageView

                            objectName: "messageView"
                            model: views.messages
                            // A ListView whose model has rows when it is created makes its first
                            // row current, and the current row takes the focus within the view.
                            // The message list opens with no current row, so that Tab stops on the
                            // list itself and the first key that moves picks the row.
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
                                height: page.messageRowHeight
                            }
                        }
                    }
                }
            }
        }
    }
}
