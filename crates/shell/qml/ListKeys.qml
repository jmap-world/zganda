// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The keys a list view lacks: Home, End, Page Up and Page Down move the current row, and on a tree
// Left and Right collapse and expand it or move to its parent and first child, and Enter, Return
// and Space activate it. ListView gives Up and Down; neither Qt Quick, Kirigami nor the desktop
// style gives these. The view calls `handle` from `Keys.onPressed` and accepts the event when it
// returns true, so that every other key goes on to the view. A delegate that has the focus may
// take Space, or on some platforms Enter and Return, before the view does, and then clicks itself.
//
// A tree's rows are its delegates, read through `itemAtIndex`: each says how deep it sits, whether
// it has rows under it and whether they are shown. A tree's model has `expand(row)` and
// `collapse(row)`.

import QtQuick
import org.zganda.shell

QtObject {
    id: keys

    required property ListView view
    // Whether the view is a tree, whose delegates are `MailboxDelegate`s.
    property bool tree: false

    // The user chose the current row of a tree. Moving the current row alone chooses nothing.
    signal activated(row: int)

    // Makes `row` current and scrolls the view only as far as it needs to show it.
    function moveTo(row: int): void {
        const last = keys.view.count - 1;
        const target = Math.max(0, Math.min(row, last));
        keys.view.currentIndex = target;
        keys.view.positionViewAtIndex(target, ListView.Contain);
    }

    // How many rows fit in the view, at least one: Page Up and Page Down move by this many.
    function rowsThatFit(): int {
        const current = keys.view.currentItem;
        if (current === null || current.height <= 0)
            return 1;
        return Math.max(1, Math.floor(keys.view.height / current.height));
    }

    // The tree row at `row`, created if the view has not created it: a parent may be far above
    // the rows on show.
    function treeRow(row: int): MailboxDelegate {
        if (keys.view.itemAtIndex(row) === null)
            keys.view.positionViewAtIndex(row, ListView.Beginning);
        return keys.view.itemAtIndex(row) as MailboxDelegate;
    }

    // The row of the nearest row above `row` that is less deep, which is its parent; -1 for a
    // row at the top level.
    function parentRow(row: int): int {
        const depth = keys.treeRow(row).depth;
        for (let above = row - 1; above >= 0; --above) {
            if (keys.treeRow(above).depth < depth)
                return above;
        }
        return -1;
    }

    // Collapses the current row if it is expanded, else moves to its parent.
    function towardsRoot(): void {
        const row = keys.view.currentIndex;
        const current = keys.treeRow(row);
        if (current.hasChildren && current.expanded) {
            (keys.view.model as MailboxTreeModel).collapse(row);
            keys.moveTo(row);
            return;
        }
        const parent = keys.parentRow(row);
        keys.moveTo(parent < 0 ? row : parent);
    }

    // Expands the current row if it is collapsed, else moves to its first child.
    function awayFromRoot(): void {
        const row = keys.view.currentIndex;
        const current = keys.treeRow(row);
        if (!current.hasChildren) {
            keys.moveTo(row);
            return;
        }
        if (!current.expanded) {
            (keys.view.model as MailboxTreeModel).expand(row);
            keys.moveTo(row);
            return;
        }
        keys.moveTo(row + 1);
    }

    // Acts on `event` and returns whether it did; an empty list takes no key.
    function handle(event: KeyEvent): bool {
        if (keys.view.count === 0)
            return false;
        const from = Math.max(keys.view.currentIndex, 0);
        // On a mirrored view the tree opens towards the left, so the two keys trade places.
        const mirrored = keys.view.effectiveLayoutDirection === Qt.RightToLeft;
        const collapseKey = mirrored ? Qt.Key_Right : Qt.Key_Left;
        const expandKey = mirrored ? Qt.Key_Left : Qt.Key_Right;
        if (event.key === Qt.Key_Home) {
            keys.moveTo(0);
            return true;
        }
        if (event.key === Qt.Key_End) {
            keys.moveTo(keys.view.count - 1);
            return true;
        }
        if (event.key === Qt.Key_PageUp) {
            keys.moveTo(from - keys.rowsThatFit());
            return true;
        }
        if (event.key === Qt.Key_PageDown) {
            keys.moveTo(from + keys.rowsThatFit());
            return true;
        }
        if (!keys.tree || keys.view.currentIndex < 0)
            return false;
        if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space) {
            keys.activated(keys.view.currentIndex);
            return true;
        }
        if (event.key === collapseKey) {
            keys.towardsRoot();
            return true;
        }
        if (event.key === expandKey) {
            keys.awayFromRoot();
            return true;
        }
        return false;
    }
}
