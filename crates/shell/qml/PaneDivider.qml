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

    // The size of a pane in tenths of a unit, and the move that changes it. It is what the core has,
    // but during a move by key, and from the end of a move until the core has answered.
    component Size: QtObject {
        id: size

        // What the core has; 0 is no size of its own.
        required property int kept
        // The bounds of the size.
        required property int smallest
        required property int largest
        // How many pixels the pane has now, and how many more the other side can give up.
        required property real extent
        required property real room

        // Whether the pointer, or a key, is moving the divider now.
        property bool dragged: false
        property bool keyed: false
        // What the key has made the size, and what the size was before the move.
        property int moved: 0
        property int before: 0
        // What the last move made the size, until the core has it, or 0; and how many answers the
        // core still owes.
        property int posted: 0
        property int awaited: 0

        readonly property int tenths: size.keyed ? size.moved : size.posted > 0 ? size.posted : size.kept

        // A move ended with the pane at `tenths`.
        signal settled(tenths: int)

        // The size a key moves the pane from. A pane has the size it was given while the other side
        // has room left, and it may not be laid out at it yet. Otherwise it has given way, and the
        // key moves it from what is seen.
        function current(): int {
            const given = size.keyed || size.room > 0;
            return given && size.tenths > 0 ? size.tenths : FontUnit.toTenths(size.extent);
        }

        // `from` made larger, up to `to` but within the bound and what the other side can give. It is
        // never made smaller: `from` may be rounded up from what the pane has.
        function grown(from: int, to: int): int {
            const most = Math.floor((size.extent + size.room) * 10 / FontUnit.pixels);
            return Math.max(from, Math.min(to, size.largest, most));
        }

        // Moves the pane to `tenths` by key.
        function move(tenths: int): void {
            if (!size.keyed)
                size.before = size.current();
            size.moved = tenths;
            size.keyed = true;
        }

        // Starts a drag, in which the pane has the size the view gives it.
        function drag(): void {
            size.before = FontUnit.toTenths(size.extent);
            size.dragged = true;
        }

        // Ends the move. One that changed nothing is not told to the core, whose size the pane then
        // has again.
        function end(): void {
            const last = size.keyed ? size.moved : Math.max(size.smallest, Math.min(FontUnit.toTenths(size.extent), size.largest));
            const changed = last !== size.before && (size.awaited > 0 || last !== size.kept);
            if (changed) {
                size.posted = last;
                size.awaited += 1;
            }
            size.keyed = false;
            size.dragged = false;
            if (changed)
                size.settled(last);
        }

        // The answer to an earlier move comes while that to the last one is still owed, and changes
        // nothing. One change may answer several moves.
        onKeptChanged: {
            size.awaited = size.kept === size.posted ? 0 : Math.max(0, size.awaited - 1);
            if (size.awaited === 0)
                size.posted = 0;
        }
    }

    component Line: Rectangle {
        implicitWidth: 1
        implicitHeight: 1
        color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, Kirigami.Theme.frameContrast)
    }

    // The size that the divider moves. It is another one when the panes change their direction.
    required property Size size
    // Whether the panes are one above the other.
    required property bool vertical
    // Whether the sized pane is the one on the right.
    required property bool reversed
    required property string name

    // The divider had the focus when it was hidden.
    signal focusLost

    readonly property bool pressed: Controls.SplitHandle.pressed
    // One unit.
    readonly property int step: 10

    // The size that a move is changing, if there is a move, and the key that moves it.
    property Size moving: null
    property int key: 0

    // Ends the move on the size it began with.
    function finish(): void {
        const ended = divider.moving;
        divider.moving = null;
        ended?.end();
    }

    // Where `key` takes the pane from `from`, or -1 when the key is not the divider's.
    function target(key: int, from: int): int {
        const grow = divider.vertical ? Qt.Key_Down : divider.reversed ? Qt.Key_Left : Qt.Key_Right;
        const shrink = divider.vertical ? Qt.Key_Up : divider.reversed ? Qt.Key_Right : Qt.Key_Left;
        switch (key) {
        case grow:
            return divider.size.grown(from, from + divider.step);
        case shrink:
            return Math.max(divider.size.smallest, from - divider.step);
        case Qt.Key_Home:
            return divider.size.smallest;
        case Qt.Key_End:
            return divider.size.grown(from, divider.size.largest);
        default:
            return -1;
        }
    }

    // Acts on a key that was pressed, or is held down, and returns whether it is the divider's.
    function press(event: KeyEvent): bool {
        // The arrows come as keys of the keypad on some platforms.
        if ((event.modifiers & ~Qt.KeypadModifier) !== Qt.NoModifier)
            return false;
        const to = divider.target(event.key, divider.size.current());
        if (to < 0)
            return false;
        // The pointer has the divider.
        if (divider.pressed)
            return true;
        divider.key = event.key;
        divider.moving = divider.size;
        divider.size.move(to);
        return true;
    }

    implicitWidth: line.implicitWidth
    implicitHeight: line.implicitHeight
    // Above the panes, whose edges the mark covers.
    z: 1

    // A hidden item keeps the focus and acts on keys; a disabled one does not.
    enabled: divider.visible
    activeFocusOnTab: true
    Accessible.role: Accessible.Separator
    Accessible.name: divider.name
    Accessible.focusable: true

    onSizeChanged: divider.finish()
    onVisibleChanged: {
        if (!divider.visible)
            divider.finish();
    }

    onPressedChanged: {
        // A drag ends the move of a key that is still down. The view goes on with a drag whose move
        // has ended, as when the panes change their direction; an empty move at its end gives the
        // pane its size again.
        if (divider.pressed)
            divider.finish();
        if (divider.moving === null) {
            divider.moving = divider.size;
            divider.size.drag();
        }
        if (!divider.pressed)
            divider.finish();
    }

    Keys.onPressed: event => {
        event.accepted = divider.press(event);
    }
    Keys.onReleased: event => {
        // Some platforms send a release before each repeat of a key held down.
        const ends = divider.size.keyed && event.key === divider.key;
        if (ends && !event.isAutoRepeat)
            divider.finish();
        event.accepted = ends;
    }
    onActiveFocusChanged: {
        if (divider.activeFocus)
            return;
        // The release of a key goes to whatever has the focus by then.
        if (divider.size.keyed)
            divider.finish();
        if (!divider.visible)
            divider.focusLost();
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
