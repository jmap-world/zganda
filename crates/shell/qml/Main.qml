// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The program: one window for each row of the model of windows, and a window that says where
// start-up is while there is none to show.
//
// `pragma ComponentBehavior: Bound` is left out on purpose. Under it, a window the Instantiator
// makes loses only its outermost QML context when its row goes, before the window itself does. On
// macOS the native menu bar then gives its height back, a margin that Kirigami binds to that height
// is computed once more with nothing to read from, and each close prints "header is not defined".
// The delegate uses no id of this file, so the pragma would add nothing here.
//
// The Instantiator creates each window asynchronously, over several turns of the event loop, so a
// row of the model can be there before its window is.

import QtQml
import org.zganda.shell

QtObject {
    id: program

    readonly property ZgandaRoot root: ZgandaRoot {}

    readonly property Instantiator windows: Instantiator {
        model: program.root.windows
        asynchronous: true
        delegate: ClientWindow {}
        // The folder never changes, so a window is given it once.
        onObjectAdded: (index, window) => (window as ClientWindow).logFolder = program.root.logFolder
    }

    readonly property StartWindow startWindow: StartWindow {
        starting: program.root.phase === ZgandaRoot.Starting
        noAccount: program.root.phase === ZgandaRoot.NoAccount
        code: program.root.failureCode
        codeName: program.root.failureName
        hasLogFolder: program.root.logFolder !== ""
        logFolder: program.root.logFolder
        logFolderRefused: program.root.logFolderRefused
        visible: program.root.phase !== ZgandaRoot.Ready
        onOpenLogFolderRequested: program.root.openLogFolder()
        onRefusalDismissed: program.root.dismissLogFolderRefusal()
        onQuitRequested: Qt.quit()
    }
}
