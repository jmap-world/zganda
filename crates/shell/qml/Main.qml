// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The placeholder window: one page with a button and two labels bound to the shell object, the
// lists of a million synthetic messages and a mailbox tree beside it, and one menu with one
// action, so that where the menu bar is drawn can be seen. It carries no design. Its words go
// through KI18n's module, so that they can be translated.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Kirigami.ApplicationWindow {
    id: root

    title: KI18n.i18n("zganda")
    // Wide enough for both pages side by side: the placeholder's column and the lists.
    width: Kirigami.Units.gridUnit * 60
    height: Kirigami.Units.gridUnit * 40
    visible: true

    menuBar: Controls.MenuBar {
        Controls.Menu {
            title: KI18n.i18n("File")

            Controls.Action {
                text: KI18n.i18n("Quit")
                onTriggered: Qt.quit()
            }
        }
    }

    ZgandaShell {
        id: shell
    }

    pageStack.initialPage: [placeholderPage, listsPage]

    Kirigami.Page {
        id: placeholderPage

        title: KI18n.i18n("Placeholder")

        ColumnLayout {
            Controls.Button {
                objectName: "askButton"
                text: KI18n.i18n("Ask")
                onClicked: shell.press()
            }

            Controls.Label {
                objectName: "serviceLabel"
                text: KI18n.i18n("Service answered %1", shell.serviceAnswer)
            }

            Controls.Label {
                objectName: "helperLabel"
                text: shell.helperError === "" ? KI18n.i18n("Helper read %1 bytes", shell.helperBytes) : KI18n.i18n("Helper failed: %1", shell.helperError)
            }
        }
    }

    // A million rows: the size the lists are measured at.
    ListsPage {
        id: listsPage

        rows: 1000000
    }
}
