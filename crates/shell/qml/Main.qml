// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The program: one window for each row of the model of windows, and a window that says where
// start-up is while there is none to show.

pragma ComponentBehavior: Bound

import QtQml
import org.zganda.shell

QtObject {
    id: program

    readonly property ZgandaRoot root: ZgandaRoot {}

    readonly property Instantiator windows: Instantiator {
        model: program.root.windows
        delegate: ClientWindow {}
    }

    readonly property StartWindow startWindow: StartWindow {
        phase: program.root.phase
        visible: program.root.phase !== ZgandaRoot.Ready
    }
}
