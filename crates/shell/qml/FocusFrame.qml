// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A frame around a part of the window that has the keyboard focus and has nothing else to draw it on.

import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    id: frame

    // Whether the part has the focus.
    required property bool shown

    objectName: "focusFrame"
    color: "transparent"
    border.color: Kirigami.Theme.focusColor
    border.width: Kirigami.Units.smallSpacing / 2
    visible: frame.shown
}
