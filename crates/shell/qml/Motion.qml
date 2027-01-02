// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// How long an animation of the window takes, which is no time when the system asks for less motion.
// Kirigami's own durations do not follow that setting on every platform.

pragma Singleton

import QtQuick

QtObject {
    id: motion

    // Whether the system asks for less motion.
    property bool reduced: Application.styleHints.accessibility.motionPreference === Qt.ReducedMotion

    // `milliseconds`, or none.
    function duration(milliseconds: int): int {
        return motion.reduced ? 0 : milliseconds;
    }
}
