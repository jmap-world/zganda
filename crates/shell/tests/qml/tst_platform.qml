// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The libraries the window needs are found by the engine, as the program sets its import paths.
// A module that is missing, or whose plugin or libraries do not load, is an error of the import.
//
// Qt's translations are found too, when the program starts. The functions named `test_persian_`
// run in a program whose language is Persian, which its environment alone sets.

import QtQuick
import QtTest
import org.kde.ki18n

TestCase {
    id: testCase

    name: "Platform"

    function test_the_libraries_import(): void {
        const source = `import QtQml
import org.kde.kitemmodels
import org.kde.kirigami.actioncollection
import org.kde.kirigami.settings
import Qt.labs.platform

QtObject {}`;

        const created = Qt.createQmlObject(source, testCase, "imports.qml");
        verify(created !== null, "an object of a file with the imports was created");
        created.destroy();
    }

    // Qt takes the direction from its own translation of a marker, so a program that finds no
    // Persian catalogue is laid out from left to right.
    function test_persian_lays_out_right_to_left(): void {
        compare(Application.layoutDirection, Qt.RightToLeft);
    }

    function test_persian_words_of_the_kde_libraries(): void {
        if (Qt.platform.os === "linux")
            skip("the program names no directory there: the libraries know the system's");
        compare(KI18n.i18nd("kiconthemes6", "Places"), "جاها");
    }
}
