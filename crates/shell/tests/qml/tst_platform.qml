// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The libraries the window needs are found by the engine, as the program sets its import paths.
// A module that is missing, or whose plugin or libraries do not load, is an error of the import.

import QtQuick
import QtTest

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
}
