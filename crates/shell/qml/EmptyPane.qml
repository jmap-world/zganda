// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A pane that has no message to show, and says so. It has nothing in it that takes the focus, so it
// takes the focus itself and draws it. It is a stop of Tab only while it has the focus, which is what
// Qt needs to move on from it.

import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.ki18n

Item {
    id: pane

    // The name of the region that the pane is, empty when what is around the pane has the name.
    property string region: ""

    activeFocusOnTab: pane.activeFocus
    Accessible.role: Accessible.Pane
    Accessible.name: pane.region
    Accessible.ignored: pane.region === ""

    FocusFrame {
        anchors.fill: parent
        shown: pane.activeFocus
    }

    Kirigami.PlaceholderMessage {
        objectName: "emptyMessage"
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.largeSpacing * 4
        text: KI18n.i18nc("@info", "No message is shown")
    }
}
