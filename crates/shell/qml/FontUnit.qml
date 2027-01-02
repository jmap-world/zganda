// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The unit of the window's widths: the height of a line in the application's font, in whole pixels.
// It follows the font, and so the text size; Kirigami's grid unit is the same number whatever the
// font is. The core keeps a pane's width in tenths of this unit.

pragma Singleton

import QtQuick
import org.kde.kirigami as Kirigami

QtObject {
    id: unit

    readonly property int pixels: Math.max(1, Math.round(unit.metrics.height))

    readonly property FontMetrics metrics: FontMetrics {
        font: Kirigami.Theme.defaultFont
    }

    // The pixels of `tenths` of a unit.
    function fromTenths(tenths: int): int {
        return Math.round(tenths * unit.pixels / 10);
    }

    // The tenths of a unit that `pixels` come nearest to.
    function toTenths(pixels: real): int {
        return Math.round(pixels * 10 / unit.pixels);
    }
}
