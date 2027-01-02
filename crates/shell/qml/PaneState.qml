// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What a pane with a list or a tree shows in place of its rows: that the list is loading, that it is
// empty, or why it failed. The pane gives it the focus when the list fails while the pane has it, so
// this item takes the focus itself, draws it, and is followed by its button in the order of Tab.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Item {
    id: pane

    // The name of the region that the pane is. This item stands for the region while it has failed.
    required property string region
    // The name of the failure's code, empty when the list has not failed.
    required property string codeName
    // Whether asking for the list again can mend the failure.
    required property bool mendable
    // What the pane says of a list that holds nothing, and of one still being read.
    required property string emptyText
    required property string loadingText
    // Whether the list is still being read and holds nothing to show.
    property bool loading: false
    // How long, in milliseconds, that lasts before the pane says so. An indicator is for what takes
    // longer than a second, by KDE's guidelines: most lists are read sooner, and a placeholder that
    // came and went would flash, and be read out each time.
    property int loadingDelay: 1000
    // Whether it has lasted that long.
    property bool loadingShown: false
    // Whether the list has been read and holds nothing.
    property bool empty: false

    readonly property bool failed: pane.codeName !== ""

    // The user asked for the failed list again.
    signal reconnectRequested

    // The list was attached to a view: a wait that runs or has ended was for another. A timer that
    // has ended no longer runs, whatever its binding says, so the same condition is asked again.
    function restartWait(): void {
        pane.loadingShown = false;
        if (pane.loading && !pane.failed)
            delay.restart();
    }

    onLoadingChanged: pane.loadingShown = false
    onFailedChanged: pane.loadingShown = false
    objectName: "paneState"
    visible: pane.failed || pane.loadingShown || pane.empty
    // Qt moves the focus on Tab only from an item that is a stop itself. This is one while it has
    // the focus and no longer: Tab into the pane reaches the button.
    activeFocusOnTab: pane.activeFocus
    Accessible.role: Accessible.Pane
    Accessible.name: pane.failed ? pane.region : ""
    Accessible.ignored: !pane.failed

    FocusFrame {
        anchors.fill: parent
        shown: pane.activeFocus
    }

    // Each attachment to a view has a wait of its own, and `loading` does not change between two
    // when the first has not answered: the pane says so, by `restartWait`. Behind a failure there
    // is nothing to wait for.
    Timer {
        id: delay

        interval: pane.loadingDelay
        running: pane.loading && !pane.failed
        onTriggered: pane.loadingShown = true
    }

    Controls.Action {
        id: reconnectAction

        text: KI18n.i18nc("@action:button", "Reconnect")
        icon.name: "view-refresh"
        // The message shows a button only for an action that is enabled.
        enabled: pane.failed && pane.mendable
        onTriggered: pane.reconnectRequested()
    }

    // Made again each time the pane comes into view, as the message would be read out then.
    Loader {
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.largeSpacing * 4
        active: pane.failed && pane.visible
        sourceComponent: FailureMessage {
            objectName: "paneFault"
            codeName: pane.codeName
            helpfulAction: reconnectAction
        }
        onLoaded: (item as FailureMessage).worded = true
    }

    Kirigami.PlaceholderMessage {
        objectName: "paneMessage"
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.largeSpacing * 4
        visible: !pane.failed && pane.empty && !pane.loading
        icon.name: "mail-folder-inbox"
        text: pane.emptyText
    }

    Kirigami.LoadingPlaceholder {
        id: progress

        objectName: "paneLoading"
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.largeSpacing * 4
        visible: !pane.failed && pane.loadingShown
        text: pane.loadingText
        progressBar.Accessible.name: progress.text
    }
}
