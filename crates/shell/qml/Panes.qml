// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The panes of a window: the mailbox tree, the message list, the reading pane beside the list or
// below it, and the details panel. The core says which of them show and how wide the user made the
// tree and the list; this file shows as much of that as fits.
//
// As the window narrows, the details panel is no longer a column, then the reading pane leaves, then
// the tree. The tree and the details panel are then drawers that open on request, and a drawer being
// open is known here alone: the core keeps what the user chose, and a wider window shows it again.
// There is one tree, which moves between its column and its drawer and so keeps its rows, its current
// row and its scroll position.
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
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

RowLayout {
    id: panes

    required property ZgandaWindow windowObject
    // The window's width, in the unit the window takes from its font.
    required property real widthUnits

    // The row above the panes, which is a region of the window as each pane is.
    required property NoticeRow notices

    // Below these widths, in units, the pane is no longer a column of the window.
    readonly property int detailsLeavesBelow: 66
    readonly property int readingLeavesBelow: 50
    readonly property int treeLeavesBelow: 26
    // The width from which the details panel, if the user has not chosen, has room beside panes of
    // their first widths.
    readonly property int detailsFrom: 77

    readonly property bool treeColumn: panes.widthUnits >= panes.treeLeavesBelow
    readonly property bool detailsColumn: panes.widthUnits >= panes.detailsLeavesBelow
    readonly property bool below: panes.windowObject.readingPane === ZgandaWindow.Below
    // Whether the reading pane is below the list and the two smallest heights, with the line between
    // them, do not fit. The height is 0 until the window has laid the panes out.
    readonly property bool tooLow: panes.below && panes.height > 0 && panes.height < FontUnit.fromTenths(panes.heightSmallest) * 2 + 1
    readonly property bool reading: panes.windowObject.readingPane !== ZgandaWindow.Hidden && panes.widthUnits >= panes.readingLeavesBelow && !panes.tooLow
    // The least width of the list, which has none when it is the only pane.
    readonly property int listFloor: panes.reading || (panes.treeColumn && panes.windowObject.treeShown) ? FontUnit.fromTenths(panes.listSmallest) : 0

    // Whether the pane is shown now, as a column or as a drawer.
    readonly property bool treeOnScreen: panes.treeColumn ? panes.windowObject.treeShown : panes.treeDrawer !== null && panes.treeDrawer.visible
    readonly property bool detailsOnScreen: panes.detailsColumn ? detailsPanel.visible : panes.detailsDrawer !== null && panes.detailsDrawer.visible

    // The open mailbox's name, empty when none is open.
    readonly property string mailbox: panes.windowObject.mailboxes.selectedName
    // Whether a mailbox is open and its messages are there. This is false for a moment at each switch.
    readonly property bool opened: panes.mailbox !== "" && !panes.windowObject.messages.loading && !messagePane.failed
    readonly property string mailboxesCode: panes.windowObject.mailboxesCode
    readonly property string messagesCode: panes.windowObject.messagesCode

    // How many regions the window has, shown or not.
    readonly property int regionCount: 5
    // The pane the focus was last in, which a closed banner gives it back to.
    property Item lastRegion: null
    readonly property Item focused: panes.Window.activeFocusItem

    // Each is made when it is first opened.
    property Kirigami.OverlayDrawer treeDrawer: null
    property Kirigami.OverlayDrawer detailsDrawer: null

    // The bounds of the sizes, in tenths of a unit.
    readonly property int treeSmallest: 100
    readonly property int treeLargest: 250
    readonly property int listSmallest: 160
    readonly property int readingSmallest: 240
    readonly property int heightSmallest: 80
    // The window ends before either does.
    readonly property int listLargest: 2000
    readonly property int detailsWidth: 160

    readonly property PaneDivider.Size treeSize: PaneDivider.Size {
        kept: panes.windowObject.treeWidth
        smallest: panes.treeSmallest
        largest: panes.treeLargest
        extent: treeSlot.width
        room: inner.width - inner.smallest
        onSettled: tenths => panes.settle(ZgandaWindow.TreeDivider, tenths)
    }
    readonly property PaneDivider.Size listSize: PaneDivider.Size {
        kept: panes.windowObject.listWidth
        smallest: panes.listSmallest
        largest: panes.listLargest
        extent: messagePane.width
        room: readingPane.width - FontUnit.fromTenths(panes.readingSmallest)
        onSettled: tenths => panes.settle(ZgandaWindow.ListDivider, tenths)
    }
    readonly property PaneDivider.Size heightSize: PaneDivider.Size {
        kept: panes.windowObject.listHeight
        smallest: panes.heightSmallest
        largest: panes.listLargest
        extent: messagePane.height
        room: readingPane.height - FontUnit.fromTenths(panes.heightSmallest)
        onSettled: tenths => panes.settle(ZgandaWindow.ListBelowDivider, tenths)
    }

    // Something is to be announced, as a failure when `assertive`.
    signal announcementRequested(text: string, assertive: bool)

    onFocusedChanged: {
        const region = panes.regionOf(panes.focused);
        if (region !== null && region !== panes.notices)
            panes.lastRegion = region;
    }
    onOpenedChanged: {
        if (panes.opened)
            panes.announcementRequested(KI18n.i18ncp("@info:accessible a mailbox was opened: its name, then how many messages it holds", "%2, %1 message", "%2, %1 messages", panes.windowObject.messages.rowCount(), Bidi.isolate(panes.mailbox)), false);
    }
    onMailboxesCodeChanged: panes.announceFailure(panes.mailboxesCode)
    onMessagesCodeChanged: panes.announceFailure(panes.messagesCode)

    // Announces the failure of a pane whose code is named `code`, if it has failed.
    function announceFailure(code: string): void {
        if (code !== "")
            panes.announcementRequested(Failures.heading(code), true);
    }

    // Tells the core the size that a move of `divider` ended with, and announces it: a divider has no
    // value that assistive technology could ask for.
    function settle(divider: int, tenths: int): void {
        panes.windowObject.moveDivider(divider, tenths);
        panes.announcementRequested(KI18n.i18ncp("@info:accessible the size of a pane", "%1 grid unit", "%1 grid units", Math.round(tenths / 10)), false);
    }

    // The regions of the window in reading order.
    function regionAt(index: int): Item {
        switch (index) {
        case 0:
            return panes.notices;
        case 1:
            return mailboxPane;
        case 2:
            return messagePane;
        case 3:
            return readingPane;
        default:
            return detailsPanel;
        }
    }

    // The region that holds `item`, or null when none does.
    function regionOf(item: Item): Item {
        for (let at = item; at !== null; at = at.parent) {
            for (let i = 0; i < panes.regionCount; ++i) {
                if (at === panes.regionAt(i))
                    return at;
            }
        }
        return null;
    }

    // The region the user is in. A divider or a button of the window is in none, and the region is
    // then the pane that had the focus last, or the list.
    function currentRegion(): Item {
        const region = panes.regionOf(panes.focused) ?? panes.lastRegion;
        return region !== null && region.visible ? region : messagePane;
    }

    // Moves the focus to the next region on screen, or to the previous one when `step` is -1, and
    // from the last to the first. An open drawer is modal: what is behind it cannot take the focus,
    // which stays where it is.
    function moveRegion(step: int): void {
        if (panes.treeDrawer?.visible || panes.detailsDrawer?.visible)
            return;
        const current = panes.currentRegion();
        let at = 0;
        while (panes.regionAt(at) !== current)
            ++at;
        do {
            at = (at + step + panes.regionCount) % panes.regionCount;
        } while (!panes.regionAt(at).visible)
        panes.regionAt(at).forceActiveFocus(step > 0 ? Qt.TabFocusReason : Qt.BacktabFocusReason);
    }

    function regionName(): string {
        if (panes.detailsDrawer?.visible)
            return detailsPanel.region;
        switch (panes.currentRegion()) {
        case panes.notices:
            return panes.notices.region;
        case mailboxPane:
            return mailboxPane.region;
        case readingPane:
            return readingPane.region;
        case detailsPanel:
            return detailsPanel.region;
        default:
            return messagePane.region;
        }
    }

    // Where the user is: the region, the open mailbox, and the current row among the rows, or how many
    // rows there are when none is current.
    function place(): string {
        const region = panes.regionName();
        if (panes.mailbox === "")
            return region;
        const mailbox = Bidi.isolate(panes.mailbox);
        if (!panes.opened)
            return KI18n.i18nc("@info:accessible where the user is: a part of the window, then a mailbox", "%1, %2", region, mailbox);
        if (messagePane.currentRow < 0)
            return KI18n.i18ncp("@info:accessible where the user is: a part of the window, a mailbox, then how many messages it holds", "%2, %3, %1 message", "%2, %3, %1 messages", messagePane.count, region, mailbox);
        return KI18n.i18nc("@info:accessible where the user is: a part of the window, a mailbox, then a message's place in the list", "%1, %2, message %3 of %4", region, mailbox, messagePane.currentRow + 1, messagePane.count);
    }

    // Gives the focus back to the pane that had it, or to the list when that pane has gone.
    function returnFocus(): void {
        const region = panes.lastRegion;
        if (region !== null && region.visible)
            region.forceActiveFocus();
        else
            messagePane.forceActiveFocus();
    }

    // Puts `first` at the start of `view`, or at its end when the panes are reversed. The view holds
    // two.
    function arrange(view: Controls.SplitView, first: Item, reversed: bool): void {
        if (view.count === 2 && (view.itemAt(0) === first) === reversed)
            view.moveItem(0, 1);
    }

    // Where the tree is a column, asks the core to show or hide it; where it can only be a drawer,
    // opens or closes that.
    function toggleTree(): void {
        if (panes.treeColumn) {
            panes.windowObject.showTree(!panes.windowObject.treeShown);
            return;
        }
        if (panes.treeDrawer === null)
            panes.treeDrawer = treeDrawerComponent.createObject(panes, {
                "parent": panes.Controls.Overlay.overlay
            }) as Kirigami.OverlayDrawer;
        if (panes.treeDrawer.visible) {
            panes.treeDrawer.close();
            return;
        }
        panes.placeTree();
        panes.treeDrawer.open();
        mailboxPane.forceActiveFocus();
        // Both are modal: one would stay over the window while the other has the focus. It closes
        // after the new one has the focus, so that it does not hand the focus on.
        panes.detailsDrawer?.close();
    }

    // The same for the details panel.
    function toggleDetails(): void {
        if (panes.detailsColumn) {
            panes.windowObject.setDetails(panes.detailsOnScreen ? ZgandaWindow.Closed : ZgandaWindow.Open);
            return;
        }
        if (panes.detailsDrawer === null)
            panes.detailsDrawer = detailsDrawerComponent.createObject(panes, {
                "parent": panes.Controls.Overlay.overlay
            }) as Kirigami.OverlayDrawer;
        if (panes.detailsDrawer.visible) {
            panes.detailsDrawer.close();
            return;
        }
        panes.detailsDrawer.open();
        panes.treeDrawer?.close();
    }

    // Puts the tree in its column, or in its drawer once there is one.
    function placeTree(): void {
        const drawer = panes.treeDrawer;
        const focused = mailboxPane.activeFocus;
        mailboxPane.parent = panes.treeColumn || drawer === null ? treeSlot : drawer.contentItem;
        // A pane taken out of the column loses the focus without giving it to anything.
        if (focused && !panes.treeColumn)
            messagePane.forceActiveFocus();
    }

    // The width of a drawer whose pane is `tenths` wide: never all of the window, so that a press
    // outside the drawer can close it.
    function drawerWidth(tenths: int): int {
        return Math.min(FontUnit.fromTenths(tenths), Math.floor(panes.width * 0.8));
    }

    // A drawer gives the focus back to what had it, which may have left the window since.
    function keepFocusShown(): void {
        const focused = panes.Window.activeFocusItem;
        if (focused === null || !focused.visible)
            messagePane.forceActiveFocus();
    }

    onTreeColumnChanged: {
        if (panes.treeColumn)
            panes.treeDrawer?.close();
        panes.placeTree();
    }
    onDetailsColumnChanged: {
        if (panes.detailsColumn)
            panes.detailsDrawer?.close();
    }

    spacing: 0

    Controls.SplitView {
        id: outer

        readonly property bool reversed: outer.mirrored

        Layout.fillWidth: true
        Layout.fillHeight: true
        onReversedChanged: panes.arrange(outer, treeSlot, outer.reversed)
        Component.onCompleted: panes.arrange(outer, treeSlot, outer.reversed)

        handle: PaneDivider {
            objectName: "treeDivider"
            size: panes.treeSize
            vertical: false
            reversed: outer.reversed
            name: KI18n.i18nc("@info:accessible a divider between two panes", "Mailboxes width")
            onFocusLost: messagePane.forceActiveFocus()
        }

        // The column of the tree.
        Item {
            id: treeSlot

            visible: panes.treeColumn && panes.windowObject.treeShown
            Controls.SplitView.minimumWidth: FontUnit.fromTenths(panes.treeSmallest)
            Controls.SplitView.maximumWidth: FontUnit.fromTenths(panes.treeLargest)
            // During a drag the view sets the width, and this follows it. When the drag ends the
            // size has its say again, also after a drag that changed nothing.
            Controls.SplitView.preferredWidth: panes.treeSize.dragged ? treeSlot.width : FontUnit.fromTenths(panes.treeSize.tenths)

            MailboxPane {
                id: mailboxPane

                objectName: "mailboxPane"
                anchors.fill: parent
                windowObject: panes.windowObject
                // The list takes the focus of a pane that is hidden.
                onVisibleChanged: {
                    if (!mailboxPane.visible && mailboxPane.activeFocus)
                        messagePane.forceActiveFocus();
                }
                onChosen: panes.treeDrawer?.close()
            }
        }

        Controls.SplitView {
            id: inner

            readonly property bool reversed: inner.mirrored && !panes.below
            // The least width that holds the smallest of each pane shown in it, and the line.
            readonly property int smallest: !panes.reading ? panes.listFloor : panes.below ? FontUnit.fromTenths(panes.readingSmallest) : FontUnit.fromTenths(panes.listSmallest) + FontUnit.fromTenths(panes.readingSmallest) + 1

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
                Controls.SplitView.minimumWidth: panes.listFloor
                Controls.SplitView.minimumHeight: panes.reading ? FontUnit.fromTenths(panes.heightSmallest) : 0
                Controls.SplitView.preferredWidth: panes.listSize.dragged ? messagePane.width : FontUnit.fromTenths(panes.listSize.tenths)
                Controls.SplitView.preferredHeight: panes.heightSize.dragged ? messagePane.height : panes.heightSize.tenths === 0 ? messagePane.firstHeight : FontUnit.fromTenths(panes.heightSize.tenths)
            }

            EmptyPane {
                id: readingPane

                objectName: "readingPane"
                region: KI18n.i18nc("@info:accessible", "Message")
                visible: panes.reading
                onVisibleChanged: {
                    if (!readingPane.visible && readingPane.activeFocus)
                        messagePane.forceActiveFocus();
                }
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
        region: KI18n.i18nc("@info:accessible", "Details")
        onVisibleChanged: {
            if (!detailsPanel.visible && detailsPanel.activeFocus)
                messagePane.forceActiveFocus();
        }
        visible: {
            if (!panes.detailsColumn)
                return false;
            switch (panes.windowObject.details) {
            case ZgandaWindow.Open:
                return true;
            case ZgandaWindow.Automatic:
                return panes.widthUnits >= panes.detailsFrom;
            default:
                return false;
            }
        }
        Layout.fillHeight: true
        Layout.preferredWidth: FontUnit.fromTenths(panes.detailsWidth)
        Layout.minimumWidth: FontUnit.fromTenths(panes.detailsWidth)
        Layout.maximumWidth: FontUnit.fromTenths(panes.detailsWidth)
    }

    // Neither drawer has a handle or is dragged open from the window's edge: both open on request
    // alone.
    //
    // One drawer may still be closing when the other has opened. At the end of its exit Qt gives the
    // focus to the window's content, as the open drawer has it already, and that is behind the drawer.
    // So a drawer that has closed gives the focus to the other, if that one is there.
    //
    // Each is made with the window's overlay as its parent. Kirigami makes the handle of a drawer,
    // even a hidden one, together with the drawer, and the handle of a drawer at the right reads the
    // overlay's parent at once: without a parent from the start, it warns.
    //
    // Each names the popup's own item, the parent of its content, after its region: Qt refuses
    // `Accessible` on a drawer itself. Their transitions are ours so that they take no time when less
    // motion is asked for. A transition that is switched off would leave a drawer closed.
    Component {
        id: treeDrawerComponent

        Kirigami.OverlayDrawer {
            // The leading side of the window.
            edge: Application.layoutDirection === Qt.RightToLeft ? Qt.RightEdge : Qt.LeftEdge
            width: panes.drawerWidth(panes.treeSize.tenths)
            padding: 0
            focus: true
            handleVisible: false
            dragMargin: 0
            contentItem: Item {}
            Component.onCompleted: contentItem.parent.Accessible.name = mailboxPane.region
            enter: Transition {
                NumberAnimation {
                    easing.type: Easing.OutQuad
                    duration: Motion.duration(Kirigami.Units.longDuration)
                }
            }
            exit: Transition {
                NumberAnimation {
                    easing.type: Easing.InQuad
                    duration: Motion.duration(Kirigami.Units.longDuration)
                }
            }
            onClosed: {
                if (panes.detailsDrawer?.visible)
                    panes.detailsDrawer.forceActiveFocus();
                else
                    messagePane.forceActiveFocus();
            }
        }
    }

    Component {
        id: detailsDrawerComponent

        Kirigami.OverlayDrawer {
            edge: Application.layoutDirection === Qt.RightToLeft ? Qt.LeftEdge : Qt.RightEdge
            width: panes.drawerWidth(panes.detailsWidth)
            focus: true
            handleVisible: false
            dragMargin: 0
            contentItem: EmptyPane {
                objectName: "detailsDrawerPanel"
            }
            Component.onCompleted: contentItem.parent.Accessible.name = detailsPanel.region
            enter: Transition {
                NumberAnimation {
                    easing.type: Easing.OutQuad
                    duration: Motion.duration(Kirigami.Units.longDuration)
                }
            }
            exit: Transition {
                NumberAnimation {
                    easing.type: Easing.InQuad
                    duration: Motion.duration(Kirigami.Units.longDuration)
                }
            }
            onClosed: {
                if (panes.treeDrawer?.visible)
                    mailboxPane.forceActiveFocus();
                else
                    panes.keepFocusShown();
            }
        }
    }
}
