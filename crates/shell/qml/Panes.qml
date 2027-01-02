// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The panes of a window: the mailbox tree, the message list, the reading pane beside the list or
// below it, and the details panel. The core says which of them show and how wide the user made the
// tree and the list; this file shows as much of that as fits.
//
// The list and the reading pane are in a SplitView of their own, inside that of the tree. Its
// direction is all that changes when the reading pane goes below, so the list keeps its place, its
// current row and the focus. It also decides who gives way in a window too narrow for every width:
// first the reading pane, down to its smallest, then the list, and the tree last, in both
// directions of writing. One SplitView would take from its rightmost pane first. The details panel
// has one width, and so needs no divider.
//
// A SplitView does not mirror, so each puts its panes in reverse order from right to left.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.ki18n
import org.zganda.shell

RowLayout {
    id: panes

    required property ZgandaWindow windowObject

    readonly property bool below: panes.windowObject.readingPane === ZgandaWindow.Below
    readonly property bool reading: panes.windowObject.readingPane !== ZgandaWindow.Hidden

    // The bounds of the sizes, in tenths of a unit.
    readonly property int treeSmallest: 100
    readonly property int treeLargest: 250
    readonly property int listSmallest: 160
    readonly property int readingSmallest: 240
    readonly property int heightSmallest: 80
    // The window ends before either does.
    readonly property int listLargest: 2000
    readonly property int detailsWidth: 160
    // The width from which the details panel has room beside panes of their first widths.
    readonly property int detailsFrom: 770

    readonly property PaneDivider.Size treeSize: PaneDivider.Size {
        kept: panes.windowObject.treeWidth
        smallest: panes.treeSmallest
        largest: panes.treeLargest
        extent: mailboxPane.width
        room: inner.width - inner.smallest
        onSettled: tenths => panes.windowObject.moveDivider(ZgandaWindow.TreeDivider, tenths)
    }
    readonly property PaneDivider.Size listSize: PaneDivider.Size {
        kept: panes.windowObject.listWidth
        smallest: panes.listSmallest
        largest: panes.listLargest
        extent: messagePane.width
        room: readingPane.width - FontUnit.fromTenths(panes.readingSmallest)
        onSettled: tenths => panes.windowObject.moveDivider(ZgandaWindow.ListDivider, tenths)
    }
    readonly property PaneDivider.Size heightSize: PaneDivider.Size {
        kept: panes.windowObject.listHeight
        smallest: panes.heightSmallest
        largest: panes.listLargest
        extent: messagePane.height
        room: readingPane.height - FontUnit.fromTenths(panes.heightSmallest)
        onSettled: tenths => panes.windowObject.moveDivider(ZgandaWindow.ListBelowDivider, tenths)
    }

    // Puts `first` at the start of `view`, or at its end when the panes are reversed. The view holds
    // two.
    function arrange(view: Controls.SplitView, first: Item, reversed: bool): void {
        if (view.count === 2 && (view.itemAt(0) === first) === reversed)
            view.moveItem(0, 1);
    }

    spacing: 0

    Controls.SplitView {
        id: outer

        readonly property bool reversed: outer.mirrored

        Layout.fillWidth: true
        Layout.fillHeight: true
        onReversedChanged: panes.arrange(outer, mailboxPane, outer.reversed)
        Component.onCompleted: panes.arrange(outer, mailboxPane, outer.reversed)

        handle: PaneDivider {
            objectName: "treeDivider"
            size: panes.treeSize
            vertical: false
            reversed: outer.reversed
            name: KI18n.i18nc("@info:accessible a divider between two panes", "Mailboxes width")
            onFocusLost: messagePane.forceActiveFocus()
        }

        MailboxPane {
            id: mailboxPane

            objectName: "mailboxPane"
            windowObject: panes.windowObject
            visible: panes.windowObject.treeShown
            // The list takes the focus of a pane that is hidden.
            onVisibleChanged: {
                if (!mailboxPane.visible && mailboxPane.activeFocus)
                    messagePane.forceActiveFocus();
            }
            Controls.SplitView.minimumWidth: FontUnit.fromTenths(panes.treeSmallest)
            Controls.SplitView.maximumWidth: FontUnit.fromTenths(panes.treeLargest)
            // During a drag the view sets the width, and this follows it. When the drag ends the
            // size has its say again, also after a drag that changed nothing.
            Controls.SplitView.preferredWidth: panes.treeSize.dragged ? mailboxPane.width : FontUnit.fromTenths(panes.treeSize.tenths)
        }

        Controls.SplitView {
            id: inner

            readonly property bool reversed: inner.mirrored && !panes.below
            // The least width that holds the smallest of each pane shown in it, and the line.
            readonly property int smallest: !panes.reading ? FontUnit.fromTenths(panes.listSmallest) : panes.below ? FontUnit.fromTenths(panes.readingSmallest) : FontUnit.fromTenths(panes.listSmallest) + FontUnit.fromTenths(panes.readingSmallest) + 1

            orientation: panes.below ? Qt.Vertical : Qt.Horizontal
            Controls.SplitView.fillWidth: true
            Controls.SplitView.minimumWidth: inner.smallest
            onReversedChanged: panes.arrange(inner, messagePane, inner.reversed)
            Component.onCompleted: panes.arrange(inner, messagePane, inner.reversed)

            handle: PaneDivider {
                objectName: "listDivider"
                size: panes.below ? panes.heightSize : panes.listSize
                vertical: panes.below
                reversed: inner.reversed
                name: panes.below ? KI18n.i18nc("@info:accessible a divider between two panes", "Messages height") : KI18n.i18nc("@info:accessible a divider between two panes", "Messages width")
                onFocusLost: messagePane.forceActiveFocus()
            }

            MessagePane {
                id: messagePane

                // Half of what is there, until the user gives the list a height.
                readonly property int firstHeight: Math.round((inner.height - 1) / 2)

                objectName: "messagePane"
                windowObject: panes.windowObject
                focus: true
                Controls.SplitView.minimumWidth: FontUnit.fromTenths(panes.listSmallest)
                Controls.SplitView.minimumHeight: FontUnit.fromTenths(panes.heightSmallest)
                Controls.SplitView.preferredWidth: panes.listSize.dragged ? messagePane.width : FontUnit.fromTenths(panes.listSize.tenths)
                Controls.SplitView.preferredHeight: panes.heightSize.dragged ? messagePane.height : panes.heightSize.tenths === 0 ? messagePane.firstHeight : FontUnit.fromTenths(panes.heightSize.tenths)
            }

            EmptyPane {
                id: readingPane

                objectName: "readingPane"
                visible: panes.reading
                Controls.SplitView.fillWidth: true
                Controls.SplitView.fillHeight: true
                Controls.SplitView.minimumWidth: FontUnit.fromTenths(panes.readingSmallest)
                Controls.SplitView.minimumHeight: FontUnit.fromTenths(panes.heightSmallest)
            }
        }
    }

    PaneDivider.Line {
        visible: detailsPanel.visible
        Layout.fillHeight: true
    }

    EmptyPane {
        id: detailsPanel

        objectName: "detailsPanel"
        visible: {
            switch (panes.windowObject.details) {
            case ZgandaWindow.Open:
                return true;
            case ZgandaWindow.Automatic:
                return panes.width >= FontUnit.fromTenths(panes.detailsFrom);
            default:
                return false;
            }
        }
        Layout.fillHeight: true
        Layout.preferredWidth: FontUnit.fromTenths(panes.detailsWidth)
        Layout.minimumWidth: FontUnit.fromTenths(panes.detailsWidth)
        Layout.maximumWidth: FontUnit.fromTenths(panes.detailsWidth)
    }
}
