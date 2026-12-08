// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// The engine has no network, so that no QML, and no mail shown in it, can fetch remote content
// on its own. An image item and an image named inside rich text both ask for a remote image at
// a local port, and neither request is sent. `tests/slow.rs` listens on the port and fails on
// any connection; `zganda-test-qml` passes the port to the application as
// `--zganda-test-port=<port>`.

pragma ComponentBehavior: Bound

import QtQuick
import QtTest

TestCase {
    id: testCase

    readonly property string portArgument: "--zganda-test-port="
    readonly property string port: {
        const found = Qt.application.arguments.find(argument => argument.startsWith(testCase.portArgument));
        return found === undefined ? "" : found.slice(testCase.portArgument.length);
    }
    readonly property string host: "http://127.0.0.1:" + port

    name: "Network"
    when: windowShown

    Component {
        id: imageComponent

        Image {
            source: testCase.host + "/a.png"
        }
    }

    Component {
        id: richTextComponent

        Text {
            textFormat: Text.RichText
            text: "<img src=\"" + testCase.host + "/b.png\">"
        }
    }

    function init(): void {
        verify(port !== "", "zganda-test-qml was given ZGANDA_TEST_PORT");
    }

    function test_an_image_item_is_refused(): void {
        const image = createTemporaryObject(imageComponent, testCase) as Image;
        verify(image !== null, "the image item was created");
        tryCompare(image, "status", Image.Error, 2000);
    }

    function test_rich_text_with_an_image_is_rendered(): void {
        const text = createTemporaryObject(richTextComponent, testCase) as Text;
        verify(text !== null, "the text item was created");
        verify(waitForRendering(text, 2000), "the rich text was rendered");
    }
}
