// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Keeps a text the program did not write apart from the direction of the text around it.

pragma Singleton

import QtQml

QtObject {
    // `text` between U+2068, which takes its direction from the text itself, and U+2069.
    function isolate(text: string): string {
        return "\u2068" + text + "\u2069";
    }
}
