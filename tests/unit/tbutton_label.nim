# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

## The button label rule, without Qt.

import zganda/button_label

doAssert buttonLabel(0) == "Press me"
doAssert buttonLabel(1) == "Pressed 1 time"
doAssert buttonLabel(2) == "Pressed 2 times"
doAssert buttonLabel(3) == "Pressed 3 times"
