// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The program when it could not start: one window that says why. There is no core behind it, so it has
// no root object and no window of mail.

import QtQml
import org.zganda.shell

QtObject {
    id: program

    readonly property ZgandaStartFailure failure: ZgandaStartFailure {}

    readonly property StartWindow window: StartWindow {
        code: program.failure.code
        codeName: program.failure.codeName
        hasLogFolder: program.failure.logFolder !== ""
        logFolder: program.failure.logFolder
        logFolderRefused: program.failure.logFolderRefused
        visible: true
        onOpenLogFolderRequested: program.failure.openLogFolder()
        onRefusalDismissed: program.failure.dismissLogFolderRefusal()
        onQuitRequested: Qt.quit()
    }
}
