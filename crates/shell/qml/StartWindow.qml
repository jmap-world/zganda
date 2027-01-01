// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The window shown while there is no mail to show: it says where start-up is, or why it ended.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Kirigami.ApplicationWindow {
    id: window

    // One of ZgandaRoot's phases.
    required property int phase

    title: KI18n.i18n("zganda")
    width: Kirigami.Units.gridUnit * 30
    height: Kirigami.Units.gridUnit * 20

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
        PhaseMessage {
            anchors.fill: parent
            phase: window.phase
        }
    }

    // The QML compiler does not know the type of an ApplicationWindow, and so compiles no binding
    // that goes through the window. What is worth compiling sits in an Item of its own.
    component PhaseMessage: Item {
        id: message

        required property int phase

        readonly property string heading: {
            switch (message.phase) {
            case ZgandaRoot.Starting:
                return KI18n.i18nc("@info", "Starting");
            case ZgandaRoot.NoAccount:
                return KI18n.i18nc("@info", "No account");
            case ZgandaRoot.Failed:
                return KI18n.i18nc("@info", "Could not start");
            default:
                return "";
            }
        }
        readonly property string details: {
            switch (message.phase) {
            case ZgandaRoot.NoAccount:
                return KI18n.i18nc("@info", "zganda has no account yet.");
            case ZgandaRoot.Failed:
                return KI18n.i18nc("@info", "zganda could not read its data.");
            default:
                return "";
            }
        }

        Kirigami.PlaceholderMessage {
            objectName: "phaseMessage"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.largeSpacing * 4
            text: message.heading
            explanation: message.details
        }
    }
}
