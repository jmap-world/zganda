// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The words of each failure, by the name of its code. A failure is shown as its heading and then one
// phrase with what the user can do, if anything, and the name in brackets. A notice, which a banner
// shows, is its heading and the name in one phrase.

pragma Singleton

import QtQml
import org.kde.ki18n
import org.zganda.shell

QtObject {
    id: failures

    // What went wrong.
    function heading(name: string): string {
        switch (name) {
        case "DataUnreadable":
            return KI18n.i18nc("@info", "zganda could not read its data.");
        case "AlreadyRunning":
            return KI18n.i18nc("@info", "zganda is already running.");
        case "DataTooNew":
            return KI18n.i18nc("@info", "This data was written by a newer version of zganda.");
        case "DataNotUsable":
            return KI18n.i18nc("@info", "zganda cannot use the data it found.");
        case "NoDataDirectory":
            return KI18n.i18nc("@info", "zganda found no place to keep its data.");
        case "NoThread":
            return KI18n.i18nc("@info", "zganda could not start.");
        case "ListUnreadable":
            return KI18n.i18nc("@info", "This list could not be read.");
        case "TooManyViews":
        case "TooManyHeld":
            return KI18n.i18nc("@info", "Too many lists are open.");
        case "TooManyRows":
            return KI18n.i18nc("@info", "This list is too long to show.");
        case "Closing":
            return KI18n.i18nc("@info", "zganda is closing.");
        case "OpenRefused":
            return KI18n.i18nc("@info", "The log folder could not be opened.");
        default:
            return "";
        }
    }

    // What the user can do, empty when the buttons beside the failure say all there is.
    function hint(name: string): string {
        switch (name) {
        case "AlreadyRunning":
            return KI18n.i18nc("@info", "Switch to the window that is open.");
        case "DataTooNew":
            return KI18n.i18nc("@info", "Install that version.");
        case "TooManyViews":
        case "TooManyHeld":
            return KI18n.i18nc("@info", "Close a window, then reconnect.");
        case "TooManyRows":
            return KI18n.i18nc("@info", "Open another mailbox.");
        default:
            return "";
        }
    }

    // The phrase under the heading.
    function shown(name: string): string {
        const words = failures.hint(name);
        if (words === "")
            return KI18n.i18nc("@info an error code", "[%1]", name);
        return KI18n.i18nc("@info a hint, then an error code", "%1 [%2]", words, name);
    }

    // The words of a notice.
    function notice(name: string): string {
        return KI18n.i18nc("@info a sentence, then an error code", "%1 [%2]", failures.heading(name), name);
    }

    // The name of the code of a notice, which is one of ZgandaWindow's.
    function noticeName(notice: int): string {
        switch (notice) {
        case ZgandaWindow.LogFolderNotOpened:
            return "OpenRefused";
        default:
            return "";
        }
    }
}
