// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What a pane whose view failed shows in place of its rows.

import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Item {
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
