# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

## zganda: entry point. Shows the main window and runs the Qt event loop.

{.push raises: [].}

import seaqt/qapplication
import zganda/main_window

let app {.used.} = QApplication.create()
newMainWindow().show()
quit QApplication.exec().int
