// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The window shown while there is no mail to show: it says that the program starts, that there is no
// account, or why the program could not start.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.ki18n
import org.zganda.shell

Kirigami.ApplicationWindow {
    id: window

    property bool starting: false
    property bool noAccount: false
    // One of ZgandaRoot's reasons for a start-up that failed, and the name of its code.
    property int code: ZgandaRoot.NoFailure
    property string codeName: ""
    // Whether there is a folder of log files to open.
    property bool hasLogFolder: false
    // That folder, and whether it was not opened when it was last asked for.
    property string logFolder: ""
    property bool logFolderRefused: false

    // What was announced last.
    readonly property alias lastAnnouncement: announcer.last

    // The user closed the banner that says the folder was not opened.
    signal refusalDismissed
    signal openLogFolderRequested
    signal quitRequested

    title: KI18n.i18n("zganda")
    width: Kirigami.Units.gridUnit * 30
    height: Kirigami.Units.gridUnit * 20

    Controls.Action {
        id: openLogFolderAction

        text: KI18n.i18nc("@action", "Open Log Folder")
        icon.name: "document-open-folder"
        onTriggered: window.openLogFolderRequested()
    }

    Controls.Action {
        id: quitAction

        text: KI18n.i18nc("@action", "Quit")
        icon.name: "application-exit"
        onTriggered: window.quitRequested()
    }

    menuBar: Controls.MenuBar {
        id: bar

        objectName: "startMenuBar"
        // A menu with nothing in it is not shown.
        Component.onCompleted: {
            if (!window.hasLogFolder)
                bar.removeMenu(help);
        }

        Controls.Menu {
            title: KI18n.i18nc("@title:menu", "File")

            Controls.MenuItem {
                action: quitAction
            }
        }

        Controls.Menu {
            id: help

            title: KI18n.i18nc("@title:menu", "Help")

            Controls.MenuItem {
                action: openLogFolderAction
            }
        }
    }

    // The window has no toolbar, and its title says all that one would.
    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.None
    pageStack.initialPage: Kirigami.Page {
        Announcer {
            id: announcer
        }

        StartState {
            anchors.fill: parent
            starting: window.starting
            noAccount: window.noAccount
            code: window.code
            codeName: window.codeName
            hasLogFolder: window.hasLogFolder
            logFolder: window.logFolder
            logFolderRefused: window.logFolderRefused
            onRefusalDismissed: window.refusalDismissed()
            onAnnouncementRequested: (text, assertive) => announcer.announce(text, assertive)
            openLogFolder: openLogFolderAction
            quit: quitAction
        }
    }

    // The QML compiler does not know the type of an ApplicationWindow, and so compiles no binding
    // that goes through the window. What is worth compiling sits in an Item of its own.
    component StartState: ColumnLayout {
        id: start

        required property bool starting
        required property bool noAccount
        required property int code
        required property string codeName
        required property bool hasLogFolder
        required property string logFolder
        required property bool logFolderRefused
        required property Controls.Action openLogFolder
        required property Controls.Action quit

        readonly property real messageWidth: start.width - Kirigami.Units.largeSpacing * 4
        // Where the focus was last outside the banners, which a closed banner gives it back to.
        property Item lastFocused: null
        readonly property Item focused: start.Window.activeFocusItem

        // Whether there is a failure that the user can be told of. A screen reader follows the window
        // that is active, and the failure is there before this one is.
        readonly property bool telling: start.code !== ZgandaRoot.NoFailure && start.Window.active
        property bool told: false

        signal refusalDismissed
        // Something is to be announced, as a failure when `assertive`.
        signal announcementRequested(text: string, assertive: bool)

        spacing: 0
        onTellingChanged: {
            if (!start.telling || start.told)
                return;
            start.told = true;
            start.announcementRequested(Failures.heading(start.codeName), true);
        }
        onFocusedChanged: {
            for (let item = start.focused; item !== null; item = item.parent) {
                if (item === content) {
                    start.lastFocused = start.focused;
                    return;
                }
            }
        }

        NoticeRow {
            objectName: "noticeRow"
            Layout.fillWidth: true
            notices: start.logFolderRefused ? [ZgandaWindow.LogFolderNotOpened] : []
            logFolder: start.logFolder
            onDismissed: start.refusalDismissed()
            onAnnouncementRequested: (text, assertive) => start.announcementRequested(text, assertive)
            onFocusReturnRequested: start.lastFocused?.forceActiveFocus(Qt.TabFocusReason)
        }

        Item {
            id: content

            Layout.fillWidth: true
            Layout.fillHeight: true

            Kirigami.LoadingPlaceholder {
                id: progress

                objectName: "starting"
                anchors.centerIn: parent
                width: start.messageWidth
                visible: start.starting
                text: KI18n.i18nc("@info", "Starting")
                progressBar.Accessible.name: progress.text
            }

            Kirigami.PlaceholderMessage {
                objectName: "phaseMessage"
                anchors.centerIn: parent
                width: start.messageWidth
                visible: start.noAccount
                text: KI18n.i18nc("@info", "No account")
                explanation: KI18n.i18nc("@info", "zganda has no account yet.")
            }

            // Created when start-up fails, so that its first button can then take the focus.
            Loader {
                anchors.centerIn: parent
                width: start.messageWidth
                active: start.code !== ZgandaRoot.NoFailure

                sourceComponent: StartFault {
                    codeName: start.codeName
                    offersLog: start.hasLogFolder && (start.code === ZgandaRoot.Data || start.code === ZgandaRoot.NotUsable || start.code === ZgandaRoot.Thread)
                    openLogFolder: start.openLogFolder
                    quit: start.quit
                }
                onLoaded: (item as FailureMessage).worded = true
            }
        }
    }

    component StartFault: FailureMessage {
        id: failure

        required property bool offersLog
        required property Controls.Action openLogFolder
        required property Controls.Action quit

        objectName: "startFailure"
        type: Kirigami.PlaceholderMessage.Actionable
        Component.onCompleted: (failure.offersLog ? openLogFolderButton : quitButton).forceActiveFocus(Qt.TabFocusReason)

        // The buttons stand side by side, or one under the other where that is too wide.
        GridLayout {
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: Kirigami.Units.gridUnit
            columns: openLogFolderButton.implicitWidth + columnSpacing + quitButton.implicitWidth > failure.width ? 1 : 2

            Controls.Button {
                id: openLogFolderButton

                objectName: "openLogFolderButton"
                Layout.fillWidth: true
                visible: failure.offersLog
                action: failure.openLogFolder
            }

            Controls.Button {
                id: quitButton

                objectName: "quitButton"
                Layout.fillWidth: true
                action: failure.quit
            }
        }
    }
}
