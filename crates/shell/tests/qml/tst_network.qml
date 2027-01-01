// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The engine has no network, so that no QML, and no mail shown in it, can fetch remote content
// on its own. An image item, an image named inside rich text, and a message row whose subject is
// HTML with an image all name a remote image at a local port, and no request is sent.
// `tests/slow.rs` listens on the port and fails on any connection; `zganda-test-qml` passes the
// port to the application as `--zganda-test-port=<port>`.

pragma ComponentBehavior: Bound

import QtQuick
import QtTest
import org.zganda.shell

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

    Component {
        id: messageComponent

        MessageDelegate {
            index: 0
            sender: "Alex Morgan"
            subject: "<b>Report</b> <img src=\"" + testCase.host + "/c.png\">"
            received: new Date(0)
            unread: true
            flagged: false
            attachments: false
            loaded: true
            damaged: false
            width: 400
            height: 64
        }
    }

    function init(): void {
        verify(port !== "", "zganda-test-qml was given ZGANDA_TEST_PORT");
    }

    function test_an_image_item_is_refused(): void {
        const image = createTemporaryObject(imageComponent, testCase) as Image;
        verify(image !== null, "the image item was created");
        // On Linux the engine's refusing factory answers with an error. On macOS and Windows Qt
        // is built without QML networking: the request is never started, and the item stays
        // loading.
        if (Qt.platform.os === "linux") {
            tryCompare(image, "status", Image.Error, 2000);
        } else {
            wait(500);
            compare(image.status, Image.Loading);
        }
    }

    function test_rich_text_with_an_image_is_rendered(): void {
        const text = createTemporaryObject(richTextComponent, testCase) as Text;
        verify(text !== null, "the text item was created");
        verify(waitForRendering(text, 2000), "the rich text was rendered");
    }

    function test_a_message_row_shows_an_html_subject_as_characters(): void {
        const row = createTemporaryObject(messageComponent, testCase) as MessageDelegate;
        verify(row !== null, "the row was created");
        const subject = findChild(row, "subjectLabel") as Text;
        verify(subject !== null, "the subject's label was found");
        compare(subject.textFormat, Text.PlainText);
        compare(subject.text, row.subject);
        verify(waitForRendering(row, 2000), "the row was rendered");
    }
}
