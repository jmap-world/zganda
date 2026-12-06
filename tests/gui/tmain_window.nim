discard """
  joinable: false
"""
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

## The main window, headless: presses the button from code and checks the
## label, then closes the window and expects the event loop to exit 0.
## Not joinable: two QApplications must never share a process.

import std/os
import seaqt/[qapplication, qtimer]
import zganda/main_window

putEnv("QT_QPA_PLATFORM", "offscreen")
let app {.used.} = QApplication.create()

let w = newMainWindow()
doAssert w.windowTitle == "zganda"
doAssert w.buttonText == "Press me"
doAssert w.pressCount == 0
w.press()
doAssert w.buttonText == "Pressed 1 time"
w.press()
w.press()
doAssert w.buttonText == "Pressed 3 times"
doAssert w.pressCount == 3

w.show()
let closer = QTimer.create()
closer.setSingleShot(true)
closer.onTimeout(
  proc() =
    w.close()
)
closer.start(0)
doAssert QApplication.exec() == 0
