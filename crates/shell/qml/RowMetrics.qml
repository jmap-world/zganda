// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The height of a row of a list. It comes from a sample that holds a Latin, a Chinese, a Japanese and
// a Thai letter and an emoji, because a line is as tall as the tallest font it needs: the height of
// the application's font alone would cut a line that holds another. The sample is laid out once for
// each font, and not by each row, as rows are made while the user scrolls.
//
// A height is a multiple of 16 px. The scene graph places items with 32-bit floats, and a row whose
// height is a multiple of 16 is drawn exactly in place to 2^28 pixels of content, millions of rows
// deep.

pragma Singleton

import QtQuick
import org.kde.kirigami as Kirigami

QtObject {
    id: metrics

    // The height of one line of text, in whole pixels.
    readonly property int lineHeight: Math.ceil(metrics.sample.implicitHeight)
    // What the desktop style leaves above and below the content of a row, at most: the last row of a
    // view has as much below as above, and the others less.
    readonly property int around: (Kirigami.Units.mediumSpacing + Kirigami.Units.smallSpacing) * 2

    readonly property Text sample: Text {
        text: "Ágjy 永あ ที่นี้ 😀"
        textFormat: Text.PlainText
        // By this object's theme: that of an item in no window does not follow the font.
        font: metrics.Kirigami.Theme.defaultFont
    }

    // The height of a row that holds `lines` lines.
    function rowHeight(lines: int): int {
        return Math.ceil((lines * metrics.lineHeight + metrics.around) / 16) * 16;
    }
}
