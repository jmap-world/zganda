// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Renders one QML file and saves it as a PNG, for looking at a component without starting the
// program. `zganda-test-qml` passes the file, the PNG's path and, optionally, the component's
// initial properties as JSON, as `--zganda-shot-source=`, `--zganda-shot-out=` and
// `--zganda-shot-properties=`; `just shot` sets them. A component that is a window is shown as its
// own window and its content is saved; any other is placed at the test window's origin, as
// grabImage crops the window's image at the item's position, and takes the test window's size
// unless the component gives its own or the properties do.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Window
import QtTest

TestCase {
    id: testCase

    readonly property string source: argument("--zganda-shot-source=")
    readonly property string out: argument("--zganda-shot-out=")
    readonly property string properties: argument("--zganda-shot-properties=")
    // How long to wait between two looks at the image, and how many alike in a row count as
    // settled: several frames with nothing left to draw.
    readonly property int look: 100
    readonly property int stillLooks: 5
    // How long the image may keep changing before the shot fails, as an animation that never
    // ends would.
    readonly property int settleLimit: 10000

    function argument(prefix: string): string {
        const found = Qt.application.arguments.find(argument => argument.startsWith(prefix));
        return found === undefined ? "" : found.slice(prefix.length);
    }

    // The item's image once it has stopped changing: a component may load its content and its
    // rows asynchronously, and no signal says when all of it is drawn.
    function settled(item: Item): var {
        let image = grabImage(item);
        let still = 0;
        for (let waited = 0; still < testCase.stillLooks; waited += testCase.look) {
            verify(waited < testCase.settleLimit, "the image settled within " + testCase.settleLimit + " ms");
            wait(testCase.look);
            const next = grabImage(item);
            still = next.equals(image) ? still + 1 : 0;
            image = next;
        }
        return image;
    }

    function test_shot(): void {
        verify(source !== "", "a QML file to render was given");
        verify(out !== "", "a path for the PNG was given");
        const component = Qt.createComponent("file://" + source);
        verify(component.status === Component.Ready, component.errorString());
        const initial = properties === "" ? {} : JSON.parse(properties);
        const object = component.createObject(testCase, initial);
        verify(object !== null, "the component was created: " + component.errorString());
        const window = object as Window;
        let item = object as Item;
        if (window !== null) {
            window.visible = true;
            verify(waitForPolish(window), "the window finished its layout");
            item = window.contentItem;
        } else {
            verify(item !== null, "the component is an Item or a Window");
            item.x = 0;
            item.y = 0;
            if (item.width <= 0)
                item.width = testCase.width;
            if (item.height <= 0)
                item.height = testCase.height;
            verify(waitForPolish(item), "the item finished its layout");
        }
        waitForRendering(item);
        settled(item).save(out);
        console.info("the shot: " + out);
        object.destroy();
    }

    name: "Shot"
    when: windowShown
    width: 960
    height: 640
    // A TestCase is hidden unless told otherwise, and so would be the items created in it.
    visible: true
}
