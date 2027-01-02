// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A pane that has no message to show, and says so.

import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.ki18n

Item {
    Kirigami.PlaceholderMessage {
        objectName: "emptyMessage"
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.largeSpacing * 4
        text: KI18n.i18nc("@info", "No message is shown")
    }
}
