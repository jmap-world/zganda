// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// One row of the message list: the sender and the date on the first line, the subject and the
// marks on the second. A row the model has not yet loaded draws two plain bars in place of its
// text, and tells assistive technology that it is loading. A row whose message could not be read
// says so in place of both lines.
//
// Kirigami's SubtitleDelegate and IconTitleSubtitle hold a title, a subtitle and one icon. A
// message row has three fields, of which the date keeps its own place at the end of the first
// line, and up to three marks; and SubtitleDelegate shows its text in Qt's automatic format, which
// reads a subject that looks like HTML as rich text. So the content item is our own, inside the
// ItemDelegate the desktop style draws.
//
// Every text the message gives is shown as plain text: rich text could fetch an image.
//
// The row's accessible name carries the states, the sender, the subject and the date, so the labels
// that show them are hidden from assistive technology; otherwise a screen reader reads each one
// again after the row.
//
// The desktop style's Label sets its alignment to the left, which keeps Arabic or Hebrew text on
// the left of a left-to-right window. Each text the message gives resets it, so that Qt aligns
// the text to the direction of its own first strong character.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Controls.ItemDelegate {
    id: row

    required property int index
    required property string sender
    required property string subject
    required property date received
    required property bool unread
    required property bool flagged
    required property bool attachments
    required property bool loaded
    required property bool damaged

    readonly property string damagedText: KI18n.i18nc("@info", "This row could not be read")
    readonly property string shownDate: row.loaded ? Qt.locale().toString(row.received, Locale.ShortFormat) : ""
    readonly property int markSize: Kirigami.Units.iconSizes.small

    // Each state the message is in, then its sender, its subject and its date, joined as the language
    // joins them. The states come first, as the user may move on before the rest is read.
    function describe(): string {
        let words = KI18n.i18nc("@info:accessible a message: its sender, its subject, its date", "%1, %2, %3", Bidi.isolateName(row.sender), Bidi.isolateName(row.subject), row.shownDate);
        if (row.attachments)
            words = KI18n.i18nc("@info:accessible a state of a message, then the rest of its description", "%1, %2", KI18n.i18nc("@info:accessible state of a message", "Has attachment"), words);
        if (row.flagged)
            words = KI18n.i18nc("@info:accessible a state of a message, then the rest of its description", "%1, %2", KI18n.i18nc("@info:accessible state of a message", "Flagged"), words);
        if (row.unread)
            words = KI18n.i18nc("@info:accessible a state of a message, then the rest of its description", "%1, %2", KI18n.i18nc("@info:accessible state of a message", "Unread"), words);
        return words;
    }

    highlighted: ListView.isCurrentItem
    onClicked: {
        row.ListView.view.currentIndex = row.index;
        row.ListView.view.forceActiveFocus(Qt.MouseFocusReason);
    }

    Accessible.role: Accessible.ListItem
    Accessible.name: row.damaged ? row.damagedText : row.loaded ? row.describe() : KI18n.i18nc("@info:accessible", "Loading")
    Accessible.selected: row.ListView.isCurrentItem

    contentItem: Item {
        ColumnLayout {
            anchors.fill: parent
            spacing: 0
            visible: row.loaded

            RowLayout {
                spacing: Kirigami.Units.smallSpacing

                // A filled dot: a shape of its own beside the bold text.
                Item {
                    objectName: "unreadMark"
                    visible: row.unread
                    Layout.preferredWidth: row.markSize
                    Layout.preferredHeight: row.markSize

                    Rectangle {
                        objectName: "unreadDot"
                        anchors.centerIn: parent
                        width: row.markSize / 2
                        height: width
                        radius: width / 2
                        color: row.highlighted || row.down ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.highlightColor
                    }
                }

                Controls.Label {
                    objectName: "senderLabel"
                    Accessible.ignored: true
                    horizontalAlignment: undefined
                    text: Bidi.oneLine(row.sender)
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    font.bold: row.unread
                    Layout.fillWidth: true
                }

                Controls.Label {
                    objectName: "dateLabel"
                    Accessible.ignored: true
                    text: row.shownDate
                    textFormat: Text.PlainText
                    opacity: 0.7
                }
            }

            RowLayout {
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    objectName: "subjectLabel"
                    Accessible.ignored: true
                    horizontalAlignment: undefined
                    text: Bidi.oneLine(row.subject)
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    font.bold: row.unread
                    Layout.fillWidth: true
                }

                Kirigami.Icon {
                    objectName: "flagMark"
                    source: "flag-red"
                    visible: row.flagged
                    Layout.preferredWidth: row.markSize
                    Layout.preferredHeight: row.markSize
                }

                Kirigami.Icon {
                    objectName: "attachmentMark"
                    source: "mail-attachment"
                    visible: row.attachments
                    Layout.preferredWidth: row.markSize
                    Layout.preferredHeight: row.markSize
                }
            }
        }

        Controls.Label {
            objectName: "damagedLabel"
            anchors.fill: parent
            Accessible.ignored: true
            text: row.damagedText
            textFormat: Text.PlainText
            elide: Text.ElideRight
            verticalAlignment: Text.AlignVCenter
            visible: row.damaged
        }

        // Two bars in the text's colour, faint, where the two lines will be.
        ColumnLayout {
            objectName: "placeholder"

            anchors.fill: parent
            spacing: Kirigami.Units.smallSpacing
            visible: !row.loaded && !row.damaged

            Rectangle {
                color: Kirigami.Theme.textColor
                opacity: 0.15
                radius: Kirigami.Units.cornerRadius
                Layout.preferredWidth: parent.width * 0.4
                Layout.preferredHeight: Kirigami.Units.gridUnit * 0.6
                Layout.alignment: Qt.AlignVCenter
            }

            Rectangle {
                color: Kirigami.Theme.textColor
                opacity: 0.15
                radius: Kirigami.Units.cornerRadius
                Layout.preferredWidth: parent.width * 0.7
                Layout.preferredHeight: Kirigami.Units.gridUnit * 0.6
                Layout.alignment: Qt.AlignVCenter
            }
        }
    }
}
