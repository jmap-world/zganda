// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The message of a failure: its heading, what the user can do and the code.
//
// Kirigami's message has a screen reader say its words, politely, when it is created and each time it
// becomes visible. A failure is announced by the window, which may interrupt what is being said, so
// the message must not say it a second time. It therefore starts without words: a Loader makes it
// when there is a failure to show, and sets `worded` once it is made, when it has found nothing to
// say.

import QtQuick
import org.kde.kirigami as Kirigami
import org.zganda.shell

Kirigami.PlaceholderMessage {
    id: failure

    // The name of the failure's code.
    required property string codeName
    property bool worded: false

    icon.name: "dialog-error"
    text: words.heading
    explanation: words.details

    // The words are worked out in an object of Qt's own type, as the QML compiler writes no C++ for
    // a binding of a type that is itself written in QML.
    QtObject {
        id: words

        readonly property string codeName: failure.codeName
        readonly property bool given: failure.worded
        readonly property string heading: words.given ? Failures.heading(words.codeName) : ""
        readonly property string details: words.given ? Failures.shown(words.codeName) : ""
    }
}
