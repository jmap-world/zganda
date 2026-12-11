// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// The message list: one row per message of the model it is given, each showing the subject.
// The model comes from Rust, which creates it; the page only reads it.

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Kirigami.ScrollablePage {
    id: page

    required property MessageListModel messages

    title: KI18n.i18n("Messages")

    ListView {
        model: page.messages

        delegate: Controls.ItemDelegate {
            id: row

            required property string subject

            width: ListView.view.width
            text: row.subject

            contentItem: Controls.Label {
                text: row.subject
                textFormat: Text.PlainText
                elide: Text.ElideRight
            }
        }
    }
}
