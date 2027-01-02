// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The handle of a SplitView that has two panes: the line between them, which the user moves by
// pointer and by keyboard to size one of the two. SplitView moves the line by pointer. The keys are
// ours: the arrows of the divider's direction move it by one unit, and Home and End to the smallest
// and the largest size of the pane.
//
// A move is a drag, or a key held down. The pane follows it at once, and the core is told the size
// when the move ends.
//
// A component declared under `pragma ComponentBehavior: Bound` cannot be made in another file, as
// the two below are, so the pragma is left out.

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import org.zganda.shell

Item {
    id: divider

    // The size of a pane, in tenths of a unit. It is the core's, but for a move: from its first step
    // until the core answers, it is what the user has made it.
    component Size: QtObject {
        id: size

        // What the core has; 0 is no size of its own.
        required property int kept
        // What the user has made it; 0 for nothing that the core does not know.
        property int moved: 0
        // Whether the pointer, or a key, is moving the divider now.
        property bool dragged: false
        property bool keyed: false

        readonly property int tenths: size.moved > 0 ? size.moved : size.kept

        // A size that arrives during a move is dropped: the move ends with a size of its own.
        onKeptChanged: {
            if (!size.dragged && !size.keyed)
                size.moved = 0;
        }
    }

    component Line: Rectangle {
        implicitWidth: 1
        implicitHeight: 1
        color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, Kirigami.Theme.frameContrast)
    }

    // The pane that the divider sizes, and its size.
    required property Item pane
    required property Size size
    // The bounds of the size, in tenths of a unit.
    required property int smallest
    required property int largest
    // How many pixels the other side can give up.
    required property real room
    // Whether the panes are one above the other.
    required property bool vertical
    // Whether the sized pane is the one on the right.
    required property bool reversed
    required property string name

    // A move ended with the pane at `tenths`.
    signal settled(tenths: int)

    readonly property bool pressed: Controls.SplitHandle.pressed
    readonly property real extent: divider.vertical ? divider.pane.height : divider.pane.width
    // One unit.
    readonly property int step: 10

    // The key that moves the divider, and the size of the pane before the move, in tenths.
    property int key: 0
    property int before: 0

    // The size a key moves the pane from. A pane has the size it was given while the other side has
    // room left, and it may not be laid out at it yet. Otherwise it has given way, and the key moves
    // it from what is seen.
    function current(): int {
        const given = divider.size.keyed || divider.room > 0;
        return given && divider.size.tenths > 0 ? divider.size.tenths : FontUnit.toTenths(divider.extent);
    }

    // Ends a move that left the pane at `tenths`. One that changed nothing is not told to the core,
    // whose size the pane then has again.
    function settle(tenths: int): void {
        const same = tenths === divider.before;
        divider.size.moved = same ? 0 : tenths;
        divider.size.dragged = false;
        divider.size.keyed = false;
        if (!same)
            divider.settled(tenths);
    }

    // `tenths` within the bounds and within what the other side can give.
    function held(tenths: int): int {
        const most = Math.floor((divider.extent + divider.room) * 10 / FontUnit.pixels);
        return Math.max(divider.smallest, Math.min(tenths, divider.largest, most));
    }

    // Where `key` takes the pane from `from`, or -1 when the key is not the divider's.
    function target(key: int, from: int): int {
        const grow = divider.vertical ? Qt.Key_Down : divider.reversed ? Qt.Key_Left : Qt.Key_Right;
        const shrink = divider.vertical ? Qt.Key_Up : divider.reversed ? Qt.Key_Right : Qt.Key_Left;
        switch (key) {
        case grow:
            return divider.held(from + divider.step);
        case shrink:
            return divider.held(from - divider.step);
        case Qt.Key_Home:
            return divider.smallest;
        case Qt.Key_End:
            return divider.held(divider.largest);
        default:
            return -1;
        }
    }

    // Acts on a key that was pressed, or is held down, and returns whether it is the divider's.
    function press(event: KeyEvent): bool {
        // The arrows come as keys of the keypad on some platforms.
        if ((event.modifiers & ~Qt.KeypadModifier) !== Qt.NoModifier)
            return false;
        const from = divider.current();
        const to = divider.target(event.key, from);
        if (to < 0)
            return false;
        if (divider.size.dragged)
            return true;
        if (!divider.size.keyed)
            divider.before = from;
        divider.key = event.key;
        divider.size.keyed = true;
        divider.size.moved = to;
        return true;
    }

    implicitWidth: line.implicitWidth
    implicitHeight: line.implicitHeight
    // Above the panes, whose edges the mark covers.
    z: 1

    activeFocusOnTab: true
    Accessible.role: Accessible.Separator
    Accessible.name: divider.name
    Accessible.focusable: true

    onPressedChanged: {
        if (divider.pressed) {
            divider.before = FontUnit.toTenths(divider.extent);
            divider.size.dragged = true;
        } else {
            divider.settle(Math.max(divider.smallest, Math.min(FontUnit.toTenths(divider.extent), divider.largest)));
        }
    }

    Keys.onPressed: event => {
        event.accepted = divider.press(event);
    }
    Keys.onReleased: event => {
        // Some platforms send a release before each repeat of a key held down.
        const ends = divider.size.keyed && event.key === divider.key;
        if (ends && !event.isAutoRepeat)
            divider.settle(divider.size.tenths);
        event.accepted = ends;
    }
    // The release of a key goes to whatever has the focus by then.
    onActiveFocusChanged: {
        if (!divider.activeFocus && divider.size.keyed)
            divider.settle(divider.size.tenths);
    }

    // What the pointer can press, wider than the line and wider still once the pointer is there, as
    // the desktop style has it: a list's scroll bar is beside the line.
    containmentMask: Item {
        readonly property real margin: (divider.Controls.SplitHandle.hovered ? Kirigami.Units.largeSpacing : Kirigami.Units.smallSpacing) * 1.5

        x: divider.vertical ? 0 : -margin
        y: divider.vertical ? -margin : 0
        width: divider.width + (divider.vertical ? 0 : margin * 2)
        height: divider.height + (divider.vertical ? margin * 2 : 0)
    }

    Line {
        id: line

        anchors.fill: parent
    }

    // Shows that the divider has the focus, or can be dragged: a bar wider than the line.
    Rectangle {
        objectName: "mark"
        anchors.centerIn: parent
        width: divider.vertical ? parent.width : Kirigami.Units.smallSpacing
        height: divider.vertical ? Kirigami.Units.smallSpacing : parent.height
        color: Kirigami.Theme.highlightColor
        opacity: divider.activeFocus || divider.pressed || divider.Controls.SplitHandle.hovered ? 1 : 0
        visible: opacity > 0

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.duration(Kirigami.Units.shortDuration)
            }
        }
    }
}
