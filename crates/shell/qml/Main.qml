// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// The placeholder window: one page with a button and two labels bound to the shell object, and
// one menu with one action, so that where the menu bar is drawn can be seen. It carries no
// design. Its words go through KI18n's module, so that they can be translated.

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Kirigami.ApplicationWindow {
    id: root

    title: KI18n.i18n("zganda")
    width: 480
    height: 320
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

    pageStack.initialPage: Kirigami.Page {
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
}
