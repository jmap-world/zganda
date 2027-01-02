// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// One row of the mailbox tree: indented by its depth, a button that shows or hides the mailboxes
// under it, and its name. The tree is a flat list, so the row tells assistive technology itself
// whether it can be expanded and whether it is.
//
// The button takes no keyboard focus and is hidden from assistive technology: on the tree, Left
// and Right expand and collapse the current row, and the row itself says whether it is expanded,
// so a screen reader reading the button on every move would only repeat it.
//
// The desktop style's Label sets its alignment to the left; the name resets it, so that Qt aligns
// a name to the direction of its own first strong character.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Controls.ItemDelegate {
    id: row

    required property int index
    required property string name
    required property string role
    required property int depth
    required property bool expanded
    required property bool hasChildren
    required property bool selected
    required property bool damaged

    // A mailbox that could not be read says so where its name would be.
    readonly property string shownName: row.damaged ? KI18n.i18nc("@info", "This row could not be read") : Bidi.oneLine(row.name)

    // The icon of what the mailbox is for: its own where the theme has one, a mail folder for the
    // other roles, and a plain folder for none.
    readonly property string roleIcon: {
        switch (row.role) {
        case "inbox":
            return "mail-folder-inbox";
        case "sent":
            return "mail-folder-sent";
        case "trash":
            return "user-trash";
        case "":
            return "folder";
        default:
            return "folder-mail";
        }
    }

    // The button was pressed: the row asks to be expanded or collapsed.
    signal toggleRequested
    // The row was clicked: it asks for its mailbox to be selected.
    signal selectRequested

    // The desktop style draws a highlighted row on Kirigami.Theme.highlightColor: the selected
    // mailbox. The current row, which may be another, has the style's focus frame.
    highlighted: row.selected
    onClicked: {
        row.ListView.view.currentIndex = row.index;
        row.ListView.view.forceActiveFocus(Qt.MouseFocusReason);
        row.selectRequested();
    }

    Accessible.role: Accessible.ListItem
    Accessible.name: row.damaged ? row.shownName : Bidi.isolateName(row.name)
    Accessible.expandable: row.hasChildren
    Accessible.expanded: row.hasChildren && row.expanded
    Accessible.selected: row.selected

    contentItem: RowLayout {
        spacing: Kirigami.Units.smallSpacing

        Item {
            Layout.preferredWidth: row.depth * Kirigami.Units.gridUnit
        }

        // A row without mailboxes under it keeps the button's place, unseen, so that names of one
        // depth line up.
        Controls.ToolButton {
            opacity: row.hasChildren ? 1 : 0
            enabled: row.hasChildren
            Accessible.ignored: true
            focusPolicy: Qt.NoFocus
            display: Controls.AbstractButton.IconOnly
            text: row.expanded ? KI18n.i18nc("@action:button", "Collapse") : KI18n.i18nc("@action:button", "Expand")
            icon.name: row.expanded ? "go-down-symbolic" : (row.mirrored ? "go-previous-symbolic" : "go-next-symbolic")
            Controls.ToolTip.text: text
            Controls.ToolTip.visible: hovered
            Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
            onClicked: row.toggleRequested()
        }

        Kirigami.Icon {
            objectName: "roleIcon"
            selected: row.highlighted || row.down
            source: row.roleIcon
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
        }

        Controls.Label {
            objectName: "nameLabel"
            horizontalAlignment: undefined
            text: row.shownName
            textFormat: Text.PlainText
            color: row.highlighted || row.down ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
    }
}
