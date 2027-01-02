// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Keeps a text the program did not write apart from the direction of the text around it, and a name
// in one line.

pragma Singleton

import QtQml

QtObject {
    id: bidi

    // U+2068, which takes its direction from the text after it, and U+2069, which ends it. They are
    // made from their numbers, because a C++ compiler refuses a literal that holds one alone.
    readonly property string opening: String.fromCharCode(0x2068)
    readonly property string closing: String.fromCharCode(0x2069)

    // `text` between the two.
    function isolate(text: string): string {
        return bidi.opening + bidi.withoutControls(text) + bidi.closing;
    }

    // `name` in one line, between the two: what a title, an announcement or a row's spoken name takes.
    function isolateName(name: string): string {
        return bidi.isolate(bidi.oneLine(name));
    }

    // `name` with a space for each line feed, carriage return, line separator and paragraph separator.
    // A name from a server or a message may hold them, and a label would then be taller than its row.
    // Every label that shows a name takes it from here. A path is not a name: it is shown as it is.
    function oneLine(name: string): string {
        return name.replace(/[\n\r\u2028\u2029]/g, " ");
    }

    // `text` without the characters that would end an isolate early or turn the text around it: the
    // isolates and their end, U+2066 to U+2069, and the embeddings, overrides and their end, U+202A
    // to U+202E. They are compared by number, for the reason given above. The QML compiler writes no
    // C++ for a string's own methods, so this is apart from `isolate`, which it does compile.
    function withoutControls(text: string): string {
        let shown = "";
        for (let at = 0; at < text.length; ++at) {
            const code = text.charCodeAt(at);
            if ((code < 0x2066 || code > 0x2069) && (code < 0x202A || code > 0x202E))
                shown += text.charAt(at);
        }
        return shown;
    }
}
